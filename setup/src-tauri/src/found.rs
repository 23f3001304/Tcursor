//! What is on this computer already, and what that means for this setup.

use semver::Version;
use std::path::{Path, PathBuf};

use crate::product::{CLEANER, MAIN_BINARY, MAKER, PRODUCT};
use crate::registry::{self, Hive};

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// The copy the NSIS installer made, for this user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    pub version: String,
    pub dir: PathBuf,
}

impl Own {
    pub fn app(&self) -> PathBuf {
        self.dir.join(MAIN_BINARY)
    }

    pub fn cleaner(&self) -> PathBuf {
        self.dir.join(CLEANER)
    }
}

/// The copy the MSI made, for everyone on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shared {
    pub version: String,
    pub code: String,
    pub dir: Option<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    pub own: Option<Own>,
    pub shared: Option<Shared>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    New,
    Older,
    Same,
    Newer,
    /// Registered as installed, but the program itself is missing.
    Broken,
}

impl Found {
    pub fn version(&self) -> Option<&str> {
        let own = self.own.as_ref().map(|o| o.version.as_str());
        own.or(self.shared.as_ref().map(|s| s.version.as_str()))
    }

    pub fn app(&self) -> Option<PathBuf> {
        let shared = || self.shared.as_ref()?.dir.as_ref().map(|d| d.join(MAIN_BINARY));
        self.own.as_ref().map(Own::app).or_else(shared)
    }

    pub fn state(&self, ours: &str) -> State {
        let Some(theirs) = self.version() else { return State::New };
        if self.app().is_some_and(|app| !app.is_file()) {
            return State::Broken;
        }
        compare(theirs, ours)
    }
}

/// A version nobody can read is treated as an old one, so an update is what gets offered.
pub fn compare(theirs: &str, ours: &str) -> State {
    let (Ok(theirs), Ok(ours)) = (Version::parse(theirs.trim()), Version::parse(ours.trim())) else {
        return State::Older;
    };
    match theirs.cmp_precedence(&ours) {
        std::cmp::Ordering::Less => State::Older,
        std::cmp::Ordering::Equal => State::Same,
        std::cmp::Ordering::Greater => State::Newer,
    }
}

pub fn look() -> Found {
    Found { own: own(), shared: shared() }
}

fn own() -> Option<Own> {
    let key = format!(r"{UNINSTALL}\{PRODUCT}");
    let dir = unquoted(&registry::text(Hive::User, &key, "InstallLocation")?);
    let own = Own {
        version: registry::text(Hive::User, &key, "DisplayVersion").unwrap_or_default(),
        dir,
    };
    (own.app().is_file() || own.cleaner().is_file()).then_some(own)
}

fn shared() -> Option<Shared> {
    registry::children(Hive::Machine, UNINSTALL).into_iter().find_map(|code| {
        let key = format!(r"{UNINSTALL}\{code}");
        let says = |name: &str| registry::text(Hive::Machine, &key, name);
        let ours = says("DisplayName")? == PRODUCT
            && says("Publisher")? == MAKER
            && registry::number(Hive::Machine, &key, "WindowsInstaller") == Some(1);
        ours.then(|| Shared {
            version: says("DisplayVersion").unwrap_or_default(),
            dir: says("InstallLocation").map(|d| unquoted(&d)).filter(|d| d.is_dir()),
            code,
        })
    })
}

/// Where the next install lands. NSIS goes back to the folder of the last install, which it keeps
/// under the maker's key even after an uninstall, and else to `%LOCALAPPDATA%\TCursor`.
pub fn destination(found: &Found) -> PathBuf {
    let last = || registry::text(Hive::User, &format!(r"Software\{MAKER}\{PRODUCT}"), "");
    match &found.own {
        Some(own) => own.dir.clone(),
        None => last().map(|d| unquoted(&d)).unwrap_or_else(|| local().join(PRODUCT)),
    }
}

pub fn local() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default())
}

pub fn roaming() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
}

pub fn system() -> PathBuf {
    PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join("System32")
}

fn unquoted(path: &str) -> PathBuf {
    Path::new(path.trim().trim_matches('"').trim_end_matches('\\')).to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own(version: &str, dir: &Path) -> Found {
        let own = Own { version: version.into(), dir: dir.into() };
        Found { own: Some(own), shared: None }
    }

    #[test]
    fn versions_are_compared_by_their_numbers_not_their_letters() {
        assert_eq!(compare("0.1.0", "0.2.0"), State::Older);
        assert_eq!(compare("0.2.0", "0.2.0"), State::Same);
        assert_eq!(compare("0.10.0", "0.9.0"), State::Newer);
        assert_eq!(compare("1.0.0", "0.99.99"), State::Newer);
    }

    #[test]
    fn a_candidate_comes_before_its_release() {
        assert_eq!(compare("0.2.0-rc.1", "0.2.0"), State::Older);
        assert_eq!(compare("0.2.0-rc.2", "0.2.0-rc.10"), State::Older);
    }

    #[test]
    fn a_version_nobody_can_read_can_be_updated() {
        assert_eq!(compare("", "0.2.0"), State::Older);
        assert_eq!(compare("tomorrow", "0.2.0"), State::Older);
    }

    #[test]
    fn nothing_installed_is_new() {
        assert_eq!(Found::default().state("0.2.0"), State::New);
        assert_eq!(Found::default().version(), None);
    }

    #[test]
    fn an_installed_copy_without_its_program_is_broken() {
        let dir = std::env::temp_dir().join(format!("tcursor_setup_found_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(own("0.2.0", &dir).state("0.2.0"), State::Broken);
        std::fs::write(dir.join(MAIN_BINARY), b"x").unwrap();
        assert_eq!(own("0.2.0", &dir).state("0.2.0"), State::Same);
        assert_eq!(own("0.1.0", &dir).state("0.2.0"), State::Older);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_copy_of_this_user_comes_before_the_one_for_everyone() {
        let shared = Shared { version: "0.3.0".into(), code: "{A}".into(), dir: None };
        let both = Found { shared: Some(shared.clone()), ..own("0.1.0", Path::new(r"C:\a")) };
        assert_eq!(both.version(), Some("0.1.0"));
        assert_eq!(both.app(), Some(Path::new(r"C:\a").join(MAIN_BINARY)));
        let alone = Found { own: None, shared: Some(shared) };
        assert_eq!((alone.version(), alone.state("0.2.0")), (Some("0.3.0"), State::Newer));
    }

    #[test]
    fn a_registered_folder_loses_its_quotes() {
        assert_eq!(unquoted("\"C:\\My Apps\\TCursor\""), Path::new(r"C:\My Apps\TCursor"));
        assert_eq!(unquoted(r"C:\Apps\TCursor\"), Path::new(r"C:\Apps\TCursor"));
    }
}
