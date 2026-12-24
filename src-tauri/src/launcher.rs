//! Everything that depends on how Sikarugir's launcher and Wine behave.

use crate::app_library::App;
use crate::bottles::Bottle;
use std::fs::{self, File};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const START_TIMEOUT: Duration = Duration::from_secs(10);
pub const STOP_TIMEOUT: Duration = Duration::from_secs(10);
/// A slow Mac can need this long before the app's own process appears.
pub const APPEAR_TIMEOUT: Duration = Duration::from_secs(60);
/// An app that closes within this time after it appeared has probably crashed.
pub const OPENING_PERIOD: Duration = Duration::from_secs(30);
const POLL_INTERVAL: Duration = Duration::from_millis(250);

const START_ERROR_MARKER: &str = "WineAppInitializationError";
const STOP_COMMAND: &str = "WSS-wineserverkill";
const MAX_LOG_NAME_CHARS: usize = 40;

/// The log of the app's latest run.
pub fn log_file(log_folder: &Path, bottle: &Bottle, app: &App) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    (&bottle.path, &app.path).hash(&mut hasher);
    let name: String = app.name().chars().take(MAX_LOG_NAME_CHARS).collect();
    log_folder.join(format!("{name}-{:016x}.log", hasher.finish()))
}

/// Starts the app and returns once it is running, has failed, or `timeout` has passed.
/// The app keeps running when this program quits.
pub fn run(bottle: &Bottle, app: &App, log: &Path, timeout: Duration) -> Result<(), String> {
    let file = bottle.c_drive().join(&app.path);
    if !file.is_file() {
        return Err(format!(
            "{} is missing from the C: drive. Put the file back, or remove it from the list.",
            app.name()
        ));
    }
    let mut command = Command::new(bottle.launcher());
    // Without a file, Sikarugir runs the main program with its saved settings.
    if !app.is_main_program {
        command.arg(file);
    }
    let bottle_was_running = is_running(bottle)?;
    let mut launcher = start_with_log(command, log)
        .map_err(|error| format!("{} could not be started: {error}", app.name()))?;

    let result = wait_for_start(&mut launcher, bottle, bottle_was_running, log, timeout);
    // Collects the launcher when it exits, so it does not stay in the process list.
    thread::spawn(move || launcher.wait());
    result.map_err(|problem| format!("{} could not be opened. {problem}", app.name()))
}

/// Reports an app that closes by itself soon after it appeared.
/// Says nothing when the app never appears, because then its state is unknown.
pub fn watch_opening(
    app: &App,
    appear_timeout: Duration,
    opening_period: Duration,
    was_stopped_by_user: impl Fn() -> bool,
) -> Result<(), String> {
    let mut deadline = Instant::now() + appear_timeout;
    let mut has_appeared = false;
    while Instant::now() < deadline {
        let is_open = has_app_process(&running_processes()?, app);
        if has_appeared && !is_open {
            if was_stopped_by_user() {
                return Ok(());
            }
            return Err(format!(
                "{} closed soon after it opened. If you did not close it, open the log to see why.",
                app.name()
            ));
        }
        if is_open && !has_appeared {
            has_appeared = true;
            deadline = Instant::now() + opening_period;
        }
        thread::sleep(POLL_INTERVAL);
    }
    Ok(())
}

fn start_with_log(mut command: Command, log: &Path) -> io::Result<Child> {
    if let Some(folder) = log.parent() {
        fs::create_dir_all(folder)?;
    }
    // Removed, not truncated: a copy that is still running keeps writing to its own old log.
    if let Err(error) = fs::remove_file(log)
        && error.kind() != io::ErrorKind::NotFound
    {
        return Err(error);
    }
    let output = File::create(log)?;
    command
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(output)
        .process_group(0)
        .spawn()
}

fn wait_for_start(
    launcher: &mut Child,
    bottle: &Bottle,
    bottle_was_running: bool,
    log: &Path,
    timeout: Duration,
) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        let exit_status = launcher.try_wait().map_err(|error| error.to_string())?;
        // Sikarugir exits with code 0 even when it fails, so the log decides.
        let log_text = fs::read(log).unwrap_or_default();
        let has_failed = String::from_utf8_lossy(&log_text).contains(START_ERROR_MARKER)
            || exit_status.is_some_and(|status| !status.success());
        if has_failed {
            return Err("Open the log to see why.".into());
        }
        let has_started = !bottle_was_running && is_running(bottle)?;
        if has_started || exit_status.is_some() || Instant::now() >= deadline {
            return Ok(());
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// Closes every Windows app in the bottle.
pub fn stop(bottle: &Bottle, timeout: Duration) -> Result<(), String> {
    // A launcher that is still starting an app would open it after Wine has stopped.
    end_launchers(bottle)?;
    let mut stop_command = Command::new(bottle.wineskin_launcher())
        .arg(STOP_COMMAND)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("{} could not be stopped: {error}", bottle.name))?;

    let result = wait_for_stop(bottle, timeout);
    // The command can keep running long after Wine has stopped.
    let _ = stop_command.kill();
    let _ = stop_command.wait();
    result
}

fn end_launchers(bottle: &Bottle) -> Result<(), String> {
    let processes = running_processes()?;
    end_processes(&processes_inside(&processes, &bottle.programs_folder()))
}

fn wait_for_stop(bottle: &Bottle, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        let processes = running_processes()?;
        let wine_processes = processes_inside(&processes, &bottle.support_folder());
        if wine_processes.is_empty() {
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err(format!("{} is still running. Try Stop again.", bottle.name));
        }
        // An app that was still starting waits forever for a wineserver that is gone.
        if !wine_processes.iter().any(|process| process.is_wineserver()) {
            end_processes(&wine_processes)?;
        }
        thread::sleep(POLL_INTERVAL);
    }
}

fn end_processes(processes: &[&Process]) -> Result<(), String> {
    if processes.is_empty() {
        return Ok(());
    }
    // Its exit code is not useful: a process may already have ended by itself.
    Command::new("/bin/kill")
        .args(processes.iter().map(|process| &process.id))
        .output()
        .map(|_| ())
        .map_err(|error| format!("Some apps could not be closed: {error}"))
}

fn processes_inside<'a>(processes: &'a [Process], folder: &Path) -> Vec<&'a Process> {
    processes
        .iter()
        .filter(|process| process.is_inside(folder))
        .collect()
}

pub fn is_running(bottle: &Bottle) -> Result<bool, String> {
    Ok(has_wine_process(&running_processes()?, bottle))
}

#[derive(Debug)]
pub struct Process {
    id: String,
    command: String,
}

impl Process {
    fn is_inside(&self, folder: &Path) -> bool {
        self.command.starts_with(&format!("{}/", folder.display()))
    }

    fn is_wineserver(&self) -> bool {
        self.command.contains("bin/wineserver")
    }
}

pub fn running_processes() -> Result<Vec<Process>, String> {
    let output = Command::new("/bin/ps")
        .args(["-axww", "-o", "pid=,args="])
        // Apps opened from Finder have no language set, and ps then garbles accented names.
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .map_err(|error| format!("Running apps could not be checked: {error}"))?;
    Ok(parse_processes(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_processes(ps_output: &str) -> Vec<Process> {
    ps_output
        .lines()
        .filter_map(|line| line.trim_start().split_once(' '))
        .map(|(id, command)| Process {
            id: id.into(),
            command: command.trim_start().into(),
        })
        .collect()
}

/// Wine and its apps are listed under the bottle's resolved path.
pub fn has_wine_process(processes: &[Process], bottle: &Bottle) -> bool {
    !processes_inside(processes, &bottle.support_folder()).is_empty()
}

/// Wine lists an app by its Mac path, its Windows path or only its file name.
// shortcut: an app with the same file name in another bottle also counts, compare bottles if that misleads people
fn has_app_process(processes: &[Process], app: &App) -> bool {
    let file_name = app.path.rsplit('/').next().unwrap_or(&app.path);
    let file_name = file_name.to_lowercase();
    processes.iter().any(|process| {
        let command = process.command.to_lowercase();
        let is_launcher = command.contains("/contents/macos/");
        !is_launcher
            && (command.starts_with(&file_name)
                || command.contains(&format!("/{file_name}"))
                || command.contains(&format!("\\{file_name}")))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake_bottle::FakeBottle;

    const TEST_TIMEOUT: Duration = Duration::from_secs(5);

    fn added_app(fake: &FakeBottle, path: &str) -> App {
        fake.add_file(path);
        App {
            path: path.into(),
            is_main_program: false,
        }
    }

    #[test]
    fn runs_an_added_app_and_stops_the_bottle() {
        let fake = FakeBottle::create("My Bottle");
        let app = added_app(&fake, "My App/app.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);

        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();
        assert!(is_running(&fake.bottle).unwrap());
        let log_text = fs::read_to_string(&log).unwrap();
        assert!(log_text.contains("drive_c/My App/app.exe"), "{log_text}");

        stop(&fake.bottle, TEST_TIMEOUT).unwrap();
        assert!(!is_running(&fake.bottle).unwrap());
    }

    #[test]
    fn runs_the_main_program_without_a_file_and_replaces_the_log() {
        let fake = FakeBottle::create("Main");
        let app = App {
            is_main_program: true,
            ..added_app(&fake, "main.exe")
        };
        let log = fake.folder().join("logs/main.log");
        fs::create_dir_all(fake.folder().join("logs")).unwrap();
        fs::write(&log, "old log").unwrap();

        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();
        assert_eq!(fs::read_to_string(&log).unwrap(), "file: none\n");
    }

    #[test]
    fn apps_run_in_their_own_process_group() {
        let fake = FakeBottle::create("Group");
        let mut command = Command::new("/bin/sh");
        command.args(["-c", "ps -o pgid= -p $$; echo $$"]);
        let log = fake.folder().join("group.log");
        start_with_log(command, &log).unwrap().wait().unwrap();

        let text = fs::read_to_string(log).unwrap();
        let ids: Vec<_> = text.split_whitespace().collect();
        assert_eq!(ids.len(), 2);
        assert_eq!(ids[0], ids[1]);
    }

    #[test]
    fn reports_a_start_error_although_the_exit_code_is_zero() {
        let fake = FakeBottle::create("Failing");
        fake.fail_to_start();
        let app = added_app(&fake, "app.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);

        let error = run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap_err();
        assert_eq!(error, "app could not be opened. Open the log to see why.");
        assert!(log.is_file());
    }

    #[test]
    fn reports_a_missing_file() {
        let fake = FakeBottle::create("Missing");
        let app = App {
            path: "gone.exe".into(),
            is_main_program: false,
        };
        let log = log_file(fake.folder(), &fake.bottle, &app);
        let error = run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap_err();
        assert!(error.starts_with("gone is missing"), "{error}");
        assert!(!log.exists());
    }

    #[test]
    fn ends_an_app_that_stays_after_wine_has_stopped() {
        let fake = FakeBottle::create("Left Behind");
        fake.leave_app_behind();
        let app = added_app(&fake, "app.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();

        stop(&fake.bottle, TEST_TIMEOUT).unwrap();
        assert!(!is_running(&fake.bottle).unwrap());
    }

    fn watch_crashing_app(name: &str, was_stopped_by_user: bool) -> Result<(), String> {
        let fake = FakeBottle::create("Crashing");
        fake.close_app_after_one_second();
        let app = added_app(&fake, &format!("{name}.exe"));
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();
        watch_opening(&app, TEST_TIMEOUT, TEST_TIMEOUT, || was_stopped_by_user)
    }

    #[test]
    fn reports_an_app_that_closes_soon_after_it_opened() {
        let error = watch_crashing_app("Crasher", false).unwrap_err();
        assert!(error.starts_with("Crasher closed soon"), "{error}");
    }

    #[test]
    fn says_nothing_when_the_user_stopped_the_bottle() {
        assert_eq!(watch_crashing_app("Stopped", true), Ok(()));
    }

    #[test]
    fn says_nothing_when_the_app_stays_open_or_never_appears() {
        let app = App {
            path: "Tools/never-started.exe".into(),
            is_main_program: false,
        };
        let short = Duration::from_millis(300);
        assert_eq!(watch_opening(&app, short, short, || false), Ok(()));

        let fake = FakeBottle::create("Steady");
        fake.close_app_after_one_second();
        let app = added_app(&fake, "Steady.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();
        assert_eq!(watch_opening(&app, TEST_TIMEOUT, short, || false), Ok(()));
    }

    #[test]
    fn recognizes_an_app_in_every_form_that_wine_lists() {
        let app = App {
            path: "Work/My App.exe".into(),
            is_main_program: false,
        };
        let is_listed = |command: &str| has_app_process(&parse_processes(command), &app);
        assert!(is_listed(
            "7 /B.app/Contents/SharedSupport/prefix/drive_c/Work/My App.exe "
        ));
        assert!(is_listed("7 C:\\Work\\my app.exe "));
        assert!(is_listed("7 My App.exe "));
        assert!(!is_listed(
            "7 /B.app/Contents/MacOS/Sikarugir /B.app/drive_c/Work/My App.exe"
        ));
        assert!(!is_listed("7 C:\\Work\\Not My App.exe "));
    }

    #[test]
    fn finds_a_running_bottle_with_an_accented_name() {
        let fake = FakeBottle::create("Bình Dược");
        let app = added_app(&fake, "Tên.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();
        assert!(is_running(&fake.bottle).unwrap());
    }

    #[test]
    fn reports_a_bottle_that_does_not_stop() {
        let fake = FakeBottle::create("Stubborn");
        fake.ignore_stop();
        let app = added_app(&fake, "app.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();

        let error = stop(&fake.bottle, Duration::from_millis(600)).unwrap_err();
        assert_eq!(error, "Stubborn is still running. Try Stop again.");
    }

    #[test]
    fn tells_bottles_with_similar_names_apart() {
        let bottle = |name: &str| Bottle {
            path: format!("/Applications/{name}.app").into(),
            name: name.into(),
        };
        let processes = parse_processes(
            "    1 /sbin/launchd\n\
            20301 /Applications/My Work.app/Contents/SharedSupport/wine/lib/wine/../../bin/wineserver\n\
            20302 /Applications/Idle.app/Contents/MacOS/Sikarugir\n\
            20303 grep /Applications/Work.app/Contents/SharedSupport/wine/bin/wineserver\n",
        );
        assert!(has_wine_process(&processes, &bottle("My Work")));
        for name in ["My", "Work", "My Work 2", "Idle"] {
            assert!(!has_wine_process(&processes, &bottle(name)), "{name}");
        }
    }

    #[test]
    fn an_app_that_is_still_starting_does_not_open_after_stop() {
        let fake = FakeBottle::create("Two Steps");
        fake.start_wine_in_two_steps();
        let app = added_app(&fake, "app.exe");
        let log = log_file(fake.folder(), &fake.bottle, &app);
        run(&fake.bottle, &app, &log, TEST_TIMEOUT).unwrap();

        stop(&fake.bottle, TEST_TIMEOUT).unwrap();
        thread::sleep(Duration::from_secs(1));
        assert!(!is_running(&fake.bottle).unwrap());
    }

    #[test]
    fn each_app_has_its_own_log() {
        let first = FakeBottle::create("One");
        let second = FakeBottle::create("Two");
        let app = |path: &str| App {
            path: path.into(),
            is_main_program: false,
        };
        let folder = Path::new("/logs");
        let logs = [
            log_file(folder, &first.bottle, &app("a/app.exe")),
            log_file(folder, &first.bottle, &app("b/app.exe")),
            log_file(folder, &second.bottle, &app("a/app.exe")),
        ];
        assert_ne!(logs[0], logs[1]);
        assert_ne!(logs[0], logs[2]);
    }

    /// Opt-in: SIKARUGIR_TEST_BOTTLE=/path/to/Test.app cargo test -- --ignored
    /// Closes every app in that bottle, so use one made for testing.
    #[test]
    #[ignore = "needs a real Sikarugir bottle made for testing"]
    fn runs_and_stops_notepad_in_a_real_bottle() {
        let path = std::env::var("SIKARUGIR_TEST_BOTTLE").unwrap();
        let bottle = Bottle::open(Path::new(&path)).unwrap();
        let logs = tempfile::tempdir().unwrap();
        let app = App {
            path: "windows/system32/notepad.exe".into(),
            is_main_program: false,
        };
        let log = log_file(logs.path(), &bottle, &app);

        run(&bottle, &app, &log, START_TIMEOUT).unwrap();
        assert!(is_running(&bottle).unwrap());
        stop(&bottle, STOP_TIMEOUT).unwrap();
        thread::sleep(Duration::from_secs(5));
        assert!(!is_running(&bottle).unwrap());
    }
}
