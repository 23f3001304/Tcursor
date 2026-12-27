//! The names TCursor is known by on this computer. A build can carry other ones, which is how the
//! whole flow is tried out on a stand-in product next to the real one.

macro_rules! named {
    ($var:literal, $usual:literal) => {
        match option_env!($var) {
            Some(name) => name,
            None => $usual,
        }
    };
}

pub const MAKER: &str = "Coehe";
/// The key in "Installed apps", the install folder and the settings folder all have this name.
pub const PRODUCT: &str = named!("TCURSOR_SETUP_PRODUCT", "TCursor");
/// `MAINBINARYNAME` in the generated `installer.nsi`.
pub const MAIN_BINARY: &str = named!("TCURSOR_SETUP_BINARY", "tcursor-scaffold.exe");
pub const BUNDLE_ID: &str = named!("TCURSOR_SETUP_BUNDLE_ID", "com.coehe.tcursor");
/// The uninstaller NSIS writes. It does the deleting; ours asks the question.
pub const CLEANER: &str = "uninstall.exe";
/// This program without its payload, as `src-tauri/installer/hooks.nsh` names it.
pub const REMOVER: &str = "TCursorUninstall.exe";
pub const THUMBS: &str = "bg_thumbs.json";
