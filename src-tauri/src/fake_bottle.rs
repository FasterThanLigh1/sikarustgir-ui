//! A bottle in a temporary folder whose launcher is a shell script. For tests only.

use crate::bottles::Bottle;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

/// Copies what the tests in design.md showed: failures exit with 0, and the stop command hangs.
const FAKE_LAUNCHER: &str = r#"#!/bin/bash
contents="$(cd "$(dirname "$0")/.." && pwd -P)"
# Makes ps list the launcher by its path, like the real one, and not as bash.
[ -n "$RENAMED" ] || RENAMED=1 exec -a "$contents/MacOS/Sikarugir" /bin/bash "$0" "$@"
start_wine() {
  if [ -f "$contents/leave-app-behind" ]; then
    (exec -a "$contents/SharedSupport/wine/lib/wine" sleep 20) &
  fi
  if [ -f "$contents/close-app-soon" ]; then
    (exec -a "$app" sleep 1) &
  fi
  (exec -a "$contents/SharedSupport/wine/bin/wineserver" sleep 20) &
  echo $! > "$contents/wineserver.pid"
  wait
}
if [ "$1" = "WSS-wineserverkill" ]; then
  [ -f "$contents/ignore-stop" ] || kill "$(cat "$contents/wineserver.pid")"
  exec sleep 20
fi
app="$1"
echo "file: ${1:-none}"
if [ -f "$contents/fail-to-start" ]; then
  echo "ERROR: (SikarugirSdk.WineAppInitializationError error 0.)"
  exit 0
fi
start_wine
if [ -f "$contents/two-steps" ]; then start_wine; fi
"#;

pub struct FakeBottle {
    pub bottle: Bottle,
    own_folder: Option<TempDir>,
}

impl FakeBottle {
    pub fn create(name: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let mut fake = Self::create_in(folder.path(), name);
        fake.own_folder = Some(folder);
        fake
    }

    pub fn create_in(folder: &Path, name: &str) -> Self {
        let bundle = folder.join(format!("{name}.app"));
        let programs = bundle.join("Contents/MacOS");
        fs::create_dir_all(&programs).unwrap();
        fs::create_dir_all(bundle.join("Contents/SharedSupport/prefix/drive_c")).unwrap();
        let launcher = programs.join("Sikarugir");
        fs::write(&launcher, FAKE_LAUNCHER).unwrap();
        fs::set_permissions(&launcher, fs::Permissions::from_mode(0o755)).unwrap();
        symlink("Sikarugir", programs.join("launcher")).unwrap();
        Self {
            bottle: Bottle::open(&bundle).unwrap(),
            own_folder: None,
        }
    }

    pub fn folder(&self) -> &Path {
        self.own_folder.as_ref().unwrap().path()
    }

    pub fn add_file(&self, path: &str) -> PathBuf {
        let file = self.bottle.c_drive().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "").unwrap();
        file
    }

    pub fn set_main_program(&self, program: &str) {
        let mut info = plist::Dictionary::new();
        info.insert("Program Name and Path".into(), program.into());
        let file = self.contents().join("Info.plist");
        plist::Value::from(info).to_file_xml(file).unwrap();
    }

    pub fn fail_to_start(&self) {
        fs::write(self.contents().join("fail-to-start"), "").unwrap();
    }

    pub fn start_wine_in_two_steps(&self) {
        fs::write(self.contents().join("two-steps"), "").unwrap();
    }

    pub fn close_app_after_one_second(&self) {
        fs::write(self.contents().join("close-app-soon"), "").unwrap();
    }

    /// Wine stops, but one app process stays.
    pub fn leave_app_behind(&self) {
        fs::write(self.contents().join("leave-app-behind"), "").unwrap();
    }

    pub fn ignore_stop(&self) {
        fs::write(self.contents().join("ignore-stop"), "").unwrap();
    }

    fn contents(&self) -> PathBuf {
        self.bottle.path.join("Contents")
    }
}

impl Drop for FakeBottle {
    fn drop(&mut self) {
        if let Ok(process_id) = fs::read_to_string(self.contents().join("wineserver.pid")) {
            let _ = Command::new("/bin/kill").arg(process_id.trim()).output();
        }
    }
}
