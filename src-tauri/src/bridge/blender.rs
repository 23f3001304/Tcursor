use super::Bridge;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Blender;

// Materials, shapes, light, a camera and a render that keeps to its time. A script takes it with `from tc import *`.
const KIT: [(&str, &[u8]); 7] = [
    ("tc.py", include_bytes!("kit/tc.py")),
    ("tc_matter.py", include_bytes!("kit/tc_matter.py")),
    ("tc_shape.py", include_bytes!("kit/tc_shape.py")),
    ("tc_soft.py", include_bytes!("kit/tc_soft.py")),
    ("tc_light.py", include_bytes!("kit/tc_light.py")),
    ("tc_shot.py", include_bytes!("kit/tc_shot.py")),
    (
        "tcursor.ttf",
        include_bytes!("../../assets/fonts/GoogleSansFlex-Bold.ttf"),
    ),
];

// The newest of the folders "Blender 4.5", "Blender 5.0".
fn newest(home: &Path) -> Option<PathBuf> {
    let number = |p: &PathBuf| {
        let name = p
            .file_name()?
            .to_str()?
            .strip_prefix("Blender ")?
            .to_string();
        let (a, b) = name.split_once('.').unwrap_or((&name, "0"));
        Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?))
    };
    let all = std::fs::read_dir(home).ok()?.flatten().map(|f| f.path());
    let mut all: Vec<_> = all
        .filter_map(|p| Some((number(&p)?, p.join("blender.exe"))))
        .collect();
    all.retain(|(_, p)| p.is_file());
    all.sort();
    all.pop().map(|(_, p)| p)
}

impl Bridge for Blender {
    fn key(&self) -> &'static str {
        "blender"
    }

    fn name(&self) -> &'static str {
        "Blender"
    }

    fn find(&self) -> Option<PathBuf> {
        let place = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let own = place("ProgramFiles").and_then(|p| newest(&p.join("Blender Foundation")));
        // From the shop of Windows only this one can be started by others. It waits for Blender to end.
        let shop =
            || place("LOCALAPPDATA").map(|p| p.join("Microsoft/WindowsApps/blender-launcher.exe"));
        own.or_else(|| shop().filter(|p| std::fs::symlink_metadata(p).is_ok()))
    }

    fn ending(&self) -> &'static str {
        "py"
    }

    fn frame(&self) -> &'static str {
        include_str!("frame.py")
    }

    fn kit(&self) -> &'static [(&'static str, &'static [u8])] {
        &KIT
    }

    fn refused(&self) -> &'static str {
        "subprocess, os.system, os.popen, startfile, import socket, from socket, urllib, \
         http.client, requests, ctypes, winreg, webbrowser, importlib, __import__, exec, eval, \
         compile, getattr, __builtins__, __subclasses__, globals, addaudithook, environ, \
         expanduser, online_access, url_open, userpref, preferences, bpy.ops.extensions, \
         bpy.ops.script, open_mainfile, libraries.load, wm.append, wm.link, run_script, \
         path.home"
    }

    fn orders(&self, program: &Path, folder: &Path) -> Vec<Command> {
        let mut c = Command::new(program);
        c.args([
            "--background",
            "--factory-startup",
            "--offline-mode",
            "--disable-autoexec",
        ])
        .arg("--python")
        .arg(folder.join("frame.py"));
        vec![c]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_newest_blender_is_taken() {
        let home = std::env::temp_dir().join(format!("tcursor-blender-{}", std::process::id()));
        assert_eq!(newest(&home), None);
        for v in [
            "Blender 4.10",
            "Blender 4.9",
            "Blender 5.0",
            "Blender 9.9 half",
            "Other",
        ] {
            std::fs::create_dir_all(home.join(v)).unwrap();
            std::fs::write(home.join(v).join("blender.exe"), "").unwrap();
        }
        std::fs::remove_file(home.join("Blender 5.0/blender.exe")).unwrap();
        assert_eq!(
            newest(&home).unwrap(),
            home.join("Blender 4.10").join("blender.exe")
        );
        std::fs::remove_dir_all(home).unwrap();
    }
}
