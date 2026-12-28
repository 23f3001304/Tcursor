use super::*;
use crate::shoot::eyes::Blind;

#[test]
fn rests_make_up_the_difference_to_the_wished_length() {
    assert_eq!(calm(0.0, 12.0, 5.0), 1.0);
    assert_eq!(calm(12.0, 12.0, 5.0), 1.0);
    assert_eq!(calm(17.0, 12.0, 5.0), 2.0);
    assert_eq!(calm(3.0, 12.0, 5.0), 0.6, "never a rush");
    assert_eq!(calm(100.0, 12.0, 5.0), 3.0, "never a drag");
}

// A tool, not a check: films the list in shot.json of the folder it is given, in a browser nobody sees.
#[test]
#[ignore]
fn film_the_given_list() {
    let folder =
        std::path::PathBuf::from(std::env::var("TCURSOR_SHOOT").expect("set TCURSOR_SHOOT"));
    let list = std::fs::read(folder.join("shot.json")).expect("shot.json");
    let shot: Shot = serde_json::from_slice(&list).expect("a list of steps");
    let site = Site::of(&shot.at).expect("an address");
    assert!(
        ["127.0.0.1", "localhost"].contains(&site.host.as_str()),
        "only pages of this computer"
    );
    let paths = ProjectPaths::new(&folder, "take");
    let _ = std::fs::remove_dir_all(&paths.folder);
    let watch = Watch::new(
        |n| eprintln!("{:3.0} % {}", n.part * 100.0, n.line),
        Default::default(),
    );
    let t = std::time::Instant::now();
    let web = Browser::start(false).expect("a browser");
    match shoot(&shot, &paths, web, &mut Blind, &watch) {
        Ok(d) => eprintln!(
            "{:.1} s of film in {:.1} s\n{:#?}",
            d.secs,
            t.elapsed().as_secs_f32(),
            d
        ),
        Err(e) => panic!("{e:?}"),
    }
}
