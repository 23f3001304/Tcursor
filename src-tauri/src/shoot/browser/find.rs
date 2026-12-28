use std::path::PathBuf;

const PLACES: [&str; 3] = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"];
const PROGRAMS: [&str; 2] = [
    "Microsoft/Edge/Application/msedge.exe",
    "Google/Chrome/Application/chrome.exe",
];
const NONE: &str = "TCursor needs Microsoft Edge or Google Chrome for this, and found neither.";

pub fn find() -> Result<PathBuf, String> {
    find_in(|name| std::env::var_os(name).map(PathBuf::from))
}

fn find_in(place: impl Fn(&str) -> Option<PathBuf>) -> Result<PathBuf, String> {
    let places: Vec<PathBuf> = PLACES.iter().filter_map(|d| place(d)).collect();
    let all = PROGRAMS
        .iter()
        .flat_map(|p| places.iter().map(move |d| d.join(p)));
    all.into_iter().find(|p| p.is_file()).ok_or(NONE.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_browser_of_windows_comes_first() {
        let dir = std::env::temp_dir().join(format!("tcursor-find-{}", std::process::id()));
        let place = |name: &str| (name == "ProgramFiles").then(|| dir.clone());
        assert!(find_in(place).unwrap_err().contains("Microsoft Edge"));
        for p in PROGRAMS.iter().rev() {
            let file = dir.join(p);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "").unwrap();
            assert_eq!(find_in(place).unwrap(), file);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
