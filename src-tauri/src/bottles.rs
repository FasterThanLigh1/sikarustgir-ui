//! Finds the Sikarugir bottles on this Mac and reads their main program.

use std::path::{Path, PathBuf};

const MAIN_PROGRAM_KEY: &str = "Program Name and Path";

/// A Sikarugir app bundle that has a launcher and a C: drive.
#[derive(Debug, Clone, PartialEq)]
pub struct Bottle {
    /// Fully resolved, because `ps` lists Wine under the resolved path.
    pub path: PathBuf,
    pub name: String,
}

impl Bottle {
    /// Returns `None` when the folder is not a usable Sikarugir bottle.
    pub fn open(bundle: &Path) -> Option<Self> {
        if bundle.extension()? != "app" {
            return None;
        }
        let bottle = Self {
            path: bundle.canonicalize().ok()?,
            name: bundle.file_stem()?.to_string_lossy().into_owned(),
        };
        (bottle.launcher().is_file() && bottle.c_drive().is_dir()).then_some(bottle)
    }

    pub fn id(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }

    pub fn launcher(&self) -> PathBuf {
        self.programs_folder().join("Sikarugir")
    }

    /// The same program under its Wineskin name, which accepts the `WSS-` commands.
    pub fn wineskin_launcher(&self) -> PathBuf {
        self.programs_folder().join("launcher")
    }

    pub fn c_drive(&self) -> PathBuf {
        self.support_folder().join("prefix/drive_c")
    }

    /// Holds the launchers.
    pub fn programs_folder(&self) -> PathBuf {
        self.path.join("Contents/MacOS")
    }

    /// Holds Wine and the C: drive.
    pub fn support_folder(&self) -> PathBuf {
        self.path.join("Contents/SharedSupport")
    }

    /// The file's path from the C: drive, or `None` when the file is somewhere else.
    pub fn path_on_c_drive(&self, file: &Path) -> Option<String> {
        let c_drive = self.c_drive().canonicalize().ok()?;
        let file = file.canonicalize().ok()?;
        Some(file.strip_prefix(c_drive).ok()?.to_str()?.to_owned())
    }

    /// The program set in Sikarugir, as a path from the C: drive.
    pub fn main_program(&self) -> Option<String> {
        let info = plist::Value::from_file(self.path.join("Contents/Info.plist")).ok()?;
        let program = info.as_dictionary()?.get(MAIN_PROGRAM_KEY)?.as_string()?;
        let file = self.c_drive().join(program.trim_start_matches('/'));
        if !file.is_file() {
            return None;
        }
        self.path_on_c_drive(&file)
    }
}

/// Lists the bottles directly inside the folders, sorted by name. Unreadable folders are skipped.
pub fn find_bottles(folders: &[PathBuf]) -> Vec<Bottle> {
    let mut bottles: Vec<Bottle> = folders
        .iter()
        .filter_map(|folder| folder.read_dir().ok())
        .flatten()
        .filter_map(|entry| Bottle::open(&entry.ok()?.path()))
        .collect();
    bottles.sort_by_cached_key(|bottle| (bottle.name.to_lowercase(), bottle.path.clone()));
    bottles.dedup_by(|a, b| a.path == b.path);
    bottles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_bottle::FakeBottle;
    use std::fs;

    #[test]
    fn lists_only_bottles_sorted_by_name() {
        let folder = tempfile::tempdir().unwrap();
        let _zebra = FakeBottle::create_in(folder.path(), "zebra");
        let _apple = FakeBottle::create_in(folder.path(), "Apple");
        fs::create_dir_all(folder.path().join("Other.app/Contents/MacOS")).unwrap();
        fs::write(folder.path().join("notes.txt"), "").unwrap();

        let names: Vec<_> = find_bottles(&[folder.path().into(), folder.path().join("missing")])
            .into_iter()
            .map(|bottle| bottle.name)
            .collect();
        assert_eq!(names, ["Apple", "zebra"]);
    }

    #[test]
    fn lists_a_linked_bottle_once() {
        let folder = tempfile::tempdir().unwrap();
        let links = tempfile::tempdir().unwrap();
        let fake = FakeBottle::create_in(folder.path(), "Linked");
        std::os::unix::fs::symlink(&fake.bottle.path, links.path().join("Linked.app")).unwrap();

        let found = find_bottles(&[folder.path().into(), links.path().into()]);
        assert_eq!(found, std::slice::from_ref(&fake.bottle));
    }

    #[test]
    fn a_bundle_without_a_c_drive_is_not_a_bottle() {
        let fake = FakeBottle::create("Broken");
        fs::remove_dir_all(fake.bottle.c_drive()).unwrap();
        assert_eq!(Bottle::open(&fake.bottle.path), None);
    }

    #[test]
    fn reads_the_main_program() {
        let fake = FakeBottle::create("Main");
        fake.add_file("Program Files/My App/app.exe");
        fake.set_main_program("/Program Files/My App/app.exe");
        assert_eq!(
            fake.bottle.main_program().as_deref(),
            Some("Program Files/My App/app.exe")
        );
    }

    #[test]
    fn has_no_main_program_when_unset_or_missing() {
        let fake = FakeBottle::create("NoMain");
        assert_eq!(fake.bottle.main_program(), None);
        fake.set_main_program("");
        assert_eq!(fake.bottle.main_program(), None);
        fake.set_main_program("/nothing.exe");
        assert_eq!(fake.bottle.main_program(), None);
    }
}
