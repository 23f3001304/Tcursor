//! The whole flow, for real, on a stand-in product. `setup/trial/run.ps1` makes its installers,
//! builds this program with its name and starts these tests. In a normal build they refuse to run.

use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Security::Credentials::*;
use windows::Win32::UI::Shell::*;

use crate::found::{self, local, roaming, State};
use crate::install::install;
use crate::job::Stop;
use crate::product::*;
use crate::programs::{self, Patience};
use crate::progress::{Phase, Step};
use crate::registry::{self, Hive};
use crate::remove::remove;

const OURS: &str = env!("CARGO_PKG_VERSION");
const QUICK: Patience = Patience {
    busy: Duration::from_secs(4),
    hung: Duration::from_secs(2),
    windowless: Duration::from_secs(1),
};

fn made(name: &str) -> PathBuf {
    PathBuf::from(std::env::var("TCURSOR_TRIAL_DIR").expect("run setup/trial/run.ps1")).join(name)
}

fn dir() -> PathBuf {
    local().join(PRODUCT)
}

fn state() -> State {
    found::look().state(OURS)
}

fn silently(installer: &str) {
    let done = Command::new(made(installer)).arg("/S").status().unwrap();
    assert!(done.success(), "{installer}: {done}");
}

/// Installs over whatever is there, and gives back what the window would have shown.
fn put() -> (Result<(), Stop>, Vec<Step>) {
    let steps = Mutex::new(Vec::new());
    let ended = install(&found::look(), &QUICK, &|s| steps.lock().unwrap().push(s));
    (ended, steps.into_inner().unwrap())
}

fn take_away(settings: bool) -> Result<(), Stop> {
    remove(&found::look(), settings, &QUICK, &|_| ())
}

fn start(how: &str) -> Child {
    let child = Command::new(dir().join(MAIN_BINARY)).arg(how).spawn().unwrap();
    std::thread::sleep(Duration::from_millis(1200));
    child
}

fn desktop() -> PathBuf {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";
    PathBuf::from(registry::text(Hive::User, key, "Desktop").unwrap()).join(format!("{PRODUCT}.lnk"))
}

fn start_menu() -> PathBuf {
    roaming().join(r"Microsoft\Windows\Start Menu\Programs").join(format!("{PRODUCT}.lnk"))
}

fn uninstall_value(name: &str) -> Option<String> {
    let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{PRODUCT}");
    registry::text(Hive::User, &key, name)
}

/// The file that holds the icon Windows shows for a project.
fn project_icon() -> PathBuf {
    let ext = HSTRING::from(".tcursortrial");
    let mut wide = [0u16; 600];
    let mut len = wide.len() as u32;
    let into = Some(PWSTR(wide.as_mut_ptr()));
    let asked = unsafe { AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_DEFAULTICON, &ext, None, into, &mut len) };
    asked.ok().expect("the file type has no icon");
    let told = String::from_utf16_lossy(&wide[..len as usize - 1]);
    PathBuf::from(told.strip_suffix(",0").expect("not the first icon of the file"))
}

fn icons() -> Vec<PathBuf> {
    let all = std::fs::read_dir(dir()).unwrap().flatten().map(|e| e.path());
    all.filter(|p| p.extension().is_some_and(|e| e == "ico")).collect()
}

fn save_key(target: &str) {
    let mut name: Vec<u16> = target.encode_utf16().chain([0]).collect();
    let c = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(name.as_mut_ptr()),
        Persist: CRED_PERSIST_SESSION,
        ..Default::default()
    };
    unsafe { CredWriteW(&c, 0) }.unwrap();
}

fn has_key(target: &str) -> bool {
    let mut found = std::ptr::null_mut();
    let there = unsafe { CredReadW(&HSTRING::from(target), CRED_TYPE_GENERIC, None, &mut found) }.is_ok();
    if there {
        unsafe { CredFree(found as *const _) };
    }
    there
}

fn drop_key(target: &str) {
    let _ = unsafe { CredDeleteW(&HSTRING::from(target), CRED_TYPE_GENERIC, None) };
}

fn write(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"mine").unwrap();
}

/// The TCursor that is really installed on this computer, if there is one.
fn the_real_one() -> (Option<String>, Option<String>, u64) {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\TCursor";
    let says = |name| registry::text(Hive::User, key, name);
    let bytes = crate::progress::dir_bytes(&local().join("TCursor"));
    (says("DisplayVersion"), says("UninstallString"), bytes)
}

#[test]
#[ignore = "installs a stand-in product; run setup/trial/run.ps1"]
fn the_life_of_an_installed_tcursor() {
    assert_ne!(PRODUCT, "TCursor");
    assert_ne!(MAIN_BINARY, "tcursor-scaffold.exe");
    let real = the_real_one();
    if state() != State::New {
        take_away(true).expect("an earlier trial cannot be cleaned up");
    }
    let old = dir().join("assets/cursorpacks/old/arrow.png");
    let new = dir().join("assets/cursorpacks/new/arrow.png");
    let settings = roaming().join(PRODUCT).join("config.json");
    let web = local().join(BUNDLE_ID).join("EBWebView/x");

    println!("a first install");
    let (ended, steps) = put();
    assert_eq!(ended, Ok(()));
    assert!(steps.windows(2).all(|s| s[0].percent <= s[1].percent), "{steps:?}");
    assert!(steps.iter().any(|s| s.phase == Phase::Installing), "nothing measured: {steps:?}");
    assert_eq!(steps.last().unwrap().percent, 100);
    assert_eq!((state(), new.exists()), (State::Same, true));
    assert!(desktop().exists() && start_menu().exists());
    assert_eq!(uninstall_value("UninstallString"), Some(format!("\"{}\"", dir().join(REMOVER).display())));
    let quiet = format!("\"{}\" /S", dir().join(CLEANER).display());
    assert_eq!(uninstall_value("QuietUninstallString"), Some(quiet));

    assert_eq!(icons(), [project_icon()], "a project does not show our icon");

    println!("uninstalling keeps the settings");
    write(&settings);
    write(&dir().join(THUMBS));
    assert_eq!(take_away(false), Ok(()));
    assert_eq!(state(), State::New);
    assert!(!dir().exists(), "the folder is still there");
    assert!(!desktop().exists() && !start_menu().exists());
    assert!(settings.exists());

    println!("an update from a version that knew nothing of all this");
    silently("trial-0.1.0-plain.exe");
    assert_eq!((state(), old.exists()), (State::Older, true));
    assert_eq!(project_icon(), dir().join(MAIN_BINARY));
    std::fs::remove_file(desktop()).unwrap();
    write(&dir().join(THUMBS));
    assert_eq!(put().0, Ok(()));
    assert_eq!((state(), new.exists()), (State::Same, true));
    assert!(!old.exists(), "a file of the old version stayed");
    assert!(!desktop().exists(), "a shortcut that was deleted came back");
    assert!(start_menu().exists() && settings.exists() && dir().join(THUMBS).exists());

    assert_eq!(icons(), [project_icon()]);

    println!("a repair");
    write(&dir().join("project-00000000.ico"));
    std::fs::remove_file(&new).unwrap();
    std::fs::remove_file(dir().join(MAIN_BINARY)).unwrap();
    assert_eq!(state(), State::Broken);
    assert_eq!(put().0, Ok(()));
    assert_eq!((state(), new.exists()), (State::Same, true));

    assert_eq!(icons(), [project_icon()], "an older icon stayed");

    println!("back from a newer version");
    silently("trial-0.3.0.exe");
    assert_eq!(state(), State::Newer);
    assert_eq!(put().0, Ok(()));
    assert_eq!(state(), State::Same);

    println!("an open app is asked, and gets the time to save");
    let saved = std::env::temp_dir().join("tcursor-trial-saved.txt");
    let _ = std::fs::remove_file(&saved);
    let mut app = start("busy");
    assert!(programs::is_open());
    let (ended, steps) = put();
    assert_eq!(ended, Ok(()));
    assert!(steps.iter().any(|s| s.status == "Waiting for TCursor to close"));
    assert_eq!(std::fs::read_to_string(&saved).ok().as_deref(), Some("busy"), "it was ended, not asked");
    app.wait().unwrap();

    println!("an app that stays open stops everything, and nothing is changed");
    let mut app = start("stays");
    let before = crate::progress::dir_bytes(&dir());
    assert_eq!(put().0, Err(Stop::StillOpen));
    assert_eq!(take_away(true), Err(Stop::StillOpen));
    assert!(app.try_wait().unwrap().is_none(), "it was ended");
    assert_eq!((state(), crate::progress::dir_bytes(&dir())), (State::Same, before));
    assert!(settings.exists());
    app.kill().unwrap();
    app.wait().unwrap();

    println!("a helper without a window does not hold anything up");
    let mut helper = start("helper");
    assert!(!programs::is_open());
    assert_eq!(put().0, Ok(()));
    assert!(helper.try_wait().unwrap().is_some());

    println!("the plain installer calls our uninstaller as if it were its own");
    let line = format!("/S /UPDATE _?={}", dir().display());
    assert_eq!(crate::child::run(&dir().join(REMOVER), &line, || ()), Ok(0));
    assert!(!dir().join(MAIN_BINARY).exists());
    assert!(start_menu().exists());
    silently("trial-0.2.0.exe");
    assert_eq!(state(), State::Same);

    println!("uninstalling with the settings");
    let (mine, other) = (format!("{PRODUCT}/a-key"), format!("{PRODUCT}Other/a-key"));
    save_key(&mine);
    save_key(&other);
    write(&web);
    assert_eq!(take_away(true), Ok(()));
    assert!(!dir().exists() && !settings.parent().unwrap().exists() && !web.exists());
    assert!(!has_key(&mine) && has_key(&other));
    drop_key(&other);
    assert_eq!(registry::text(Hive::User, &format!(r"Software\{MAKER}\{PRODUCT}"), ""), None);
    assert_eq!(state(), State::New);
    assert_eq!(uninstall_value("DisplayName"), None);
    let classes = registry::children(Hive::User, r"Software\Classes");
    assert!(!classes.iter().any(|c| c.to_lowercase().contains("tcursortrial")), "a file type stayed");

    let _ = std::fs::remove_file(saved);
    assert_eq!(the_real_one(), real, "the TCursor on this computer was touched");
}
