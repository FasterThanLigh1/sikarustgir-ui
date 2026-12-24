//! The list of apps the user added to each bottle.

use crate::bottles::Bottle;
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub const SUPPORTED_EXTENSIONS: [&str; 3] = ["exe", "bat", "msi"];

/// Paths from the C: drive, grouped by bottle.
type SavedApps = BTreeMap<String, Vec<String>>;

/// One app in a bottle, identified by its path from the C: drive.
#[derive(Debug, Clone, PartialEq)]
pub struct App {
    pub path: String,
    pub is_main_program: bool,
}

impl App {
    pub fn name(&self) -> String {
        let stem = Path::new(&self.path).file_stem().unwrap_or_default();
        stem.to_string_lossy().into_owned()
    }
}

pub struct AppLibrary {
    file: PathBuf,
    saved: SavedApps,
}

impl AppLibrary {
    /// Opens the saved list. A damaged list is set aside and returned as a warning.
    pub fn open(file: PathBuf) -> (Self, Option<String>) {
        let (saved, warning) = match read_saved_apps(&file) {
            Ok(saved) => (saved, None),
            Err(error) if error.kind() == ErrorKind::NotFound => (SavedApps::new(), None),
            Err(_) => (SavedApps::new(), Some(set_aside_damaged_list(&file))),
        };
        (Self { file, saved }, warning)
    }

    /// The bottle's main program first, then the added apps in the order they were added.
    pub fn apps(&self, bottle: &Bottle) -> Vec<App> {
        let main_program = bottle.main_program();
        let added = self.saved.get(&bottle.id()).into_iter().flatten();
        let added = added
            .filter(|path| Some(*path) != main_program.as_ref())
            .map(|path| App {
                path: path.clone(),
                is_main_program: false,
            });
        let main_app = main_program.iter().map(|path| App {
            path: path.clone(),
            is_main_program: true,
        });
        main_app.chain(added).collect()
    }

    /// Adds the file and returns its path from the C: drive, also when it was already listed.
    pub fn add(&mut self, bottle: &Bottle, file: &Path) -> Result<String, String> {
        if !has_supported_extension(file) {
            return Err("Choose an .exe, .bat or .msi file.".into());
        }
        let path = bottle.path_on_c_drive(file).ok_or_else(|| {
            format!(
                "Choose a file on the C: drive of {}. Other files cannot be added.",
                bottle.name
            )
        })?;
        if self.apps(bottle).iter().any(|app| app.path == path) {
            return Ok(path);
        }
        let mut saved = self.saved.clone();
        saved.entry(bottle.id()).or_default().push(path.clone());
        self.save(saved)?;
        Ok(path)
    }

    /// Removes the app from the list. The file itself is kept.
    pub fn remove(&mut self, bottle: &Bottle, path: &str) -> Result<(), String> {
        let mut saved = self.saved.clone();
        if let Some(apps) = saved.get_mut(&bottle.id()) {
            apps.retain(|saved_path| saved_path != path);
        }
        self.save(saved)
    }

    fn save(&mut self, saved: SavedApps) -> Result<(), String> {
        write_saved_apps(&self.file, &saved)
            .map_err(|error| format!("The app list could not be saved: {error}"))?;
        self.saved = saved;
        Ok(())
    }
}

fn has_supported_extension(file: &Path) -> bool {
    let extension = file.extension().unwrap_or_default();
    SUPPORTED_EXTENSIONS
        .iter()
        .any(|supported| extension.eq_ignore_ascii_case(supported))
}

fn read_saved_apps(file: &Path) -> io::Result<SavedApps> {
    Ok(serde_json::from_slice(&fs::read(file)?)?)
}

fn write_saved_apps(file: &Path, saved: &SavedApps) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary_file = file.with_extension("json.tmp");
    fs::write(&temporary_file, serde_json::to_vec_pretty(saved)?)?;
    fs::rename(temporary_file, file)
}

fn set_aside_damaged_list(file: &Path) -> String {
    let copy = file.with_extension("damaged.json");
    let problem = "Your saved app list could not be read, so added apps are missing.";
    match fs::rename(file, &copy) {
        Ok(()) => format!("{problem} The old list was kept at {}.", copy.display()),
        Err(error) => format!("{problem} The old list could not be moved: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_bottle::FakeBottle;

    fn empty_library(folder: &tempfile::TempDir) -> AppLibrary {
        AppLibrary::open(folder.path().join("data/apps.json")).0
    }

    #[test]
    fn a_missing_list_opens_empty_without_a_warning() {
        let folder = tempfile::tempdir().unwrap();
        let (library, warning) = AppLibrary::open(folder.path().join("apps.json"));
        assert!(library.saved.is_empty());
        assert_eq!(warning, None);
    }

    #[test]
    fn a_damaged_list_is_kept_and_reported() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("apps.json");
        fs::write(&file, "{ damaged").unwrap();

        let (library, warning) = AppLibrary::open(file);
        assert!(library.saved.is_empty());
        assert!(warning.unwrap().contains("could not be read"));
        let copy = fs::read_to_string(folder.path().join("apps.damaged.json")).unwrap();
        assert_eq!(copy, "{ damaged");
    }

    #[test]
    fn an_added_app_is_still_there_after_a_restart() {
        let folder = tempfile::tempdir().unwrap();
        let fake = FakeBottle::create("Office");
        let file = fake.add_file("Tools/Writer.EXE");

        empty_library(&folder).add(&fake.bottle, &file).unwrap();
        let apps = empty_library(&folder).apps(&fake.bottle);
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].path, "Tools/Writer.EXE");
        assert_eq!(apps[0].name(), "Writer");
        assert!(!apps[0].is_main_program);
    }

    #[test]
    fn the_same_app_is_added_once() {
        let folder = tempfile::tempdir().unwrap();
        let fake = FakeBottle::create("Office");
        let added = fake.add_file("added.exe");
        let main = fake.add_file("main.exe");
        fake.set_main_program("/main.exe");

        let mut library = empty_library(&folder);
        for file in [&added, &added, &main] {
            library.add(&fake.bottle, file).unwrap();
        }
        let paths: Vec<_> = library
            .apps(&fake.bottle)
            .into_iter()
            .map(|app| app.path)
            .collect();
        assert_eq!(paths, ["main.exe", "added.exe"]);
    }

    #[test]
    fn rejects_other_file_types_and_files_outside_the_c_drive() {
        let folder = tempfile::tempdir().unwrap();
        let fake = FakeBottle::create("Office");
        let outside = folder.path().join("outside.exe");
        fs::write(&outside, "").unwrap();
        let link = fake.bottle.c_drive().join("link.exe");
        std::os::unix::fs::symlink(&outside, &link).unwrap();
        let text_file = fake.add_file("notes.txt");

        let mut library = empty_library(&folder);
        for file in [&outside, &link, &text_file] {
            assert!(library.add(&fake.bottle, file).is_err(), "{file:?}");
        }
        assert!(library.apps(&fake.bottle).is_empty());
    }

    #[test]
    fn removing_an_app_keeps_its_file() {
        let folder = tempfile::tempdir().unwrap();
        let fake = FakeBottle::create("Office");
        let file = fake.add_file("writer.exe");

        let mut library = empty_library(&folder);
        let path = library.add(&fake.bottle, &file).unwrap();
        library.remove(&fake.bottle, &path).unwrap();
        assert!(library.apps(&fake.bottle).is_empty());
        assert!(file.is_file());
    }
}
