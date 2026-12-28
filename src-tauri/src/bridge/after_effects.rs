use super::Bridge;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct AfterEffects;

const OPEN: &str = "After Effects is open, and a script would run in the project that is open there. Save your work, close After Effects and try again.";

fn newest(home: &Path) -> Option<PathBuf> {
    let all = std::fs::read_dir(home).ok()?.flatten().map(|f| f.path());
    let mut all: Vec<PathBuf> = all
        .filter(|p| p.to_string_lossy().contains("Adobe After Effects "))
        .map(|p| p.join("Support Files").join("AfterFX.exe"))
        .filter(|p| p.is_file())
        .collect();
    all.sort();
    all.pop()
}

fn running(name: &str) -> bool {
    let mut c = Command::new("tasklist");
    c.args(["/NH", "/FO", "CSV", "/FI", &format!("IMAGENAME eq {name}")]);
    super::run::quiet(&mut c);
    let said = c
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    said.is_ok_and(|s| s.contains(name))
}

impl Bridge for AfterEffects {
    fn key(&self) -> &'static str {
        "after_effects"
    }

    fn name(&self) -> &'static str {
        "After Effects"
    }

    fn find(&self) -> Option<PathBuf> {
        newest(&PathBuf::from(std::env::var_os("ProgramFiles")?).join("Adobe"))
    }

    // INVARIANT: never while the person works in it, since scripts go to the window that is open.
    fn busy(&self) -> Option<String> {
        running("AfterFX.exe").then(|| OPEN.to_string())
    }

    fn ending(&self) -> &'static str {
        "jsx"
    }

    fn frame(&self) -> &'static str {
        include_str!("frame.jsx")
    }

    fn refused(&self) -> &'static str {
        "system, callsystem, socket, evalfile, eval, file, folder, #include, #target, \
         bridgetalk, externalobject, app.quit, app.open, app.settings, preferences, \
         importfile, execute, getenv, new function, executecommand"
    }

    fn orders(&self, program: &Path, folder: &Path) -> Vec<Command> {
        let mut script = Command::new(program);
        script.args(["-noui", "-r"]).arg(folder.join("frame.jsx"));
        let mut film = Command::new(program.with_file_name("aerender.exe"));
        film.arg("-project").arg(folder.join("project.aep"));
        film.args(["-sound", "OFF"]);
        vec![script, film]
    }
}
