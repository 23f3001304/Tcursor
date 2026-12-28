use super::*;
use crate::platform::mock;
use std::sync::mpsc;
use windows::core::w;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

const FAR: i32 = -20_000;

// A window of our own that nobody can see: far outside of every screen, never in front, without the keys.
fn unseen() -> HWND {
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        let own = GetModuleHandleW(None).unwrap();
        let make = |kind, name, style, [x, y, w, h]: [i32; 4], parent| {
            let quiet = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            CreateWindowExW(
                quiet, kind, name, style, x, y, w, h, parent, None, own, None,
            )
            .unwrap()
        };
        let none = HWND::default();
        let top = make(
            w!("STATIC"),
            w!("Test"),
            WS_POPUP,
            [FAR, FAR, 640, 400],
            none,
        );
        let inside = WS_CHILD | WS_VISIBLE;
        make(
            w!("BUTTON"),
            w!("Start a plan"),
            inside,
            [20, 20, 160, 40],
            top,
        );
        make(w!("EDIT"), w!("Spring"), inside, [20, 80, 300, 30], top);
        let secret = inside | WINDOW_STYLE(ES_PASSWORD as u32);
        make(
            w!("EDIT"),
            w!("hidden words"),
            secret,
            [20, 130, 300, 30],
            top,
        );
        let _ = ShowWindow(top, SW_SHOWNOACTIVATE);
        tell.send(top.0 as usize).unwrap();
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    });
    HWND(told.recv().unwrap() as *mut _)
}

// Needs a desktop, so it is run by hand: `--ignored shoot::desktop`.
#[test]
#[ignore]
fn windows_tells_names_kinds_places_and_secrets() {
    let w = unseen();
    let platform = Arc::new(mock::platform().0);
    let mut t = Tree::read(w, std::process::id(), platform.clone()).unwrap();
    let all = t.parts().unwrap();
    let start = all
        .iter()
        .find(|t| t.name == "Start a plan")
        .expect("the button");
    assert_eq!(start.sort, Sort::Button);
    assert_eq!(
        start.at,
        [FAR as f32 + 20.0, FAR as f32 + 20.0, 160.0, 40.0]
    );
    let fields: Vec<&Field> = all.iter().filter_map(|t| t.field.as_ref()).collect();
    assert_eq!(
        (fields[0].sort.as_str(), fields[0].holds.as_str()),
        ("text", "Spring")
    );
    assert_eq!(
        (fields[1].sort.as_str(), fields[1].holds.as_str()),
        ("password", "")
    );
    assert!(all
        .iter()
        .all(|t| t.form.as_ref().is_some_and(|f| f.secret)));
    assert_eq!(
        t.again(start.id).unwrap().unwrap().id,
        start.id,
        "the same number again"
    );
    assert_eq!(t.title(), "Test");
    assert!(t.program().ends_with(".exe"), "{}", t.program());
    let own = Tree::of(TargetId::Window(w.0 as u64), platform);
    assert!(own.err().unwrap().contains("TCursor itself"));
}
