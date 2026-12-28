use super::*;
use wgpu::naga;

const NAMES: [&str; 3] = ["x", "t", "i"];

fn at(text: &str, names: [f32; 3]) -> f32 {
    Formula::read(text, &NAMES)
        .unwrap_or_else(|e| panic!("{text}: {e}"))
        .eval(&names)
}

fn no(text: &str) -> String {
    Formula::read(text, &NAMES).expect_err(text)
}

#[test]
fn sums_are_worked_out_as_people_write_them() {
    let v = |t: &str| at(t, [2.0, 3.0, 4.0]);
    assert_eq!(v("x + t * i"), 14.0);
    assert_eq!(v("(x + t) * i"), 20.0);
    assert_eq!(v("10 - 4 - 3"), 3.0);
    assert_eq!(v("24 / 4 / 2"), 3.0);
    assert_eq!(v("-x ^ 2"), -4.0);
    assert_eq!(v("2 ^ 3"), 8.0);
    assert_eq!(v("t % x"), 1.0);
    assert_eq!(v("-1 % 4"), 3.0);
    assert_eq!(v("if(x > t, 10, 20)"), 20.0);
    assert_eq!(v("(x < t) * 5"), 5.0);
    assert_eq!(v("clamp(i) + clamp(9, 1, 2)"), 3.0);
    assert_eq!(v("mix(10, 20, 0.5) + step(3, t)"), 16.0);
    assert!((v("sin(pi / x)") - 1.0).abs() < 1e-6);
}

#[test]
fn a_list_begins_again_and_a_chance_order_has_every_place_once() {
    let one = |i: f32| at("one_of(x, 5, 7, 9)", [i, 0.0, 0.0]);
    assert_eq!(
        [0.0, 1.0, 2.0, 3.0, -1.0].map(one),
        [5.0, 7.0, 9.0, 5.0, 9.0]
    );
    for n in [1, 2, 3, 12, 40, 144, 1000] {
        let place = |i: i32| at("shuffled(x, t)", [i as f32, n as f32, 0.0]);
        let last = (n - 1).max(1) as f32;
        let mut all: Vec<i32> = (0..n).map(|i| (place(i) * last).round() as i32).collect();
        let along = all.windows(2).filter(|w| w[1] == w[0] + 1).count();
        assert!(n < 12 || along * 4 < all.len(), "{n}: {along} in a row");
        all.sort();
        assert_eq!(all, (0..n).collect::<Vec<_>>());
        assert_eq!(place(n), place(0));
    }
}

#[test]
fn a_step_has_a_name_and_can_be_used_after_it() {
    assert_eq!(at("a = x * 2; b = a + 1; a * b", [3.0, 0.0, 0.0]), 42.0);
    assert_eq!(at("a = 5; a;", [0.0; 3]), 5.0);
    assert!(no("b * 2; b = 3").contains("not known"));
    assert!(no("x = 3; x").contains("already means"));
    assert!(no("sin = 3; x").contains("already means"));
    assert!(no("a = 3 x").contains("a ; is missing"));
    assert!(no("x + 1 = 3").contains("name = value;"));
    let many: String = (0..13).map(|i| format!("a{i} = 1; ")).collect();
    assert!(no(&format!("{many} 1")).contains("more than 12"));
    let f = Formula::read("a = t; a * 2", &NAMES).unwrap();
    assert!(f.uses(1) && !f.uses(0));
}

#[test]
fn nothing_breaks_it() {
    for t in [
        "1 / 0",
        "sqrt(-4)",
        "log(-1)",
        "0 ^ -5",
        "exp(900) * exp(900)",
        "tan(pi / 2)",
        "x % 0",
    ] {
        assert!(at(t, [0.0; 3]).is_finite(), "{t}");
    }
    assert_eq!(at("10 ^ 90", [0.0; 3]), 1e6, "as a shader has it");
    let f = Formula::read("x", &NAMES).unwrap();
    assert_eq!((f.eval(&[f32::NAN]), f.eval(&[])), (0.0, 0.0));
}

#[test]
fn what_is_wrong_with_it_is_said() {
    assert!(no("sin(x").contains("not closed"));
    assert!(no("2 x").contains("missing before \"x\""));
    assert!(no("wobble(x)").contains("no function \"wobble\""));
    assert!(no("speed * 2").contains("There are x, t, i"));
    assert!(no("mix(1, 2)").contains("takes 3 values, not 2"));
    assert!(no("clamp(x, 1)").contains("1 or 3"));
    assert!(no("x +").contains("stops"));
    assert!(no("x $ 2").contains("\"$\""));
    assert!(no(&"x + ".repeat(400)).contains("longer"));
    assert!(no(&format!("{}x{}", "(".repeat(60), ")".repeat(60))).contains("brackets"));
    assert!(no(&"-".repeat(90)).contains("signs in a row"));
    assert!(no(&vec!["fbm(x)"; 30].join("+")).contains("too many parts"));
}

#[test]
fn it_knows_what_it_depends_on_and_is_read_once() {
    let f = Formula::read("sin(t) + 1", &NAMES).unwrap();
    assert!(f.uses(1) && !f.uses(0));
    let (a, b) = (known("x * 7", &["x"]), known("x * 7", &["x"]));
    assert!(Arc::ptr_eq(&a.unwrap(), &b.unwrap()));
    assert!(known("  ", &["x"]).is_none() && known("x *", &["x"]).is_none());
}

// One call of every function there is, and of every sign.
pub fn all_functions() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (name, _, least, most) in FUNS {
        for many in (least..=most).filter(|n| name != "clamp" || *n != 2) {
            let values = [
                "x * 0.7",
                "t",
                "i * 0.3 + 0.1",
                "0.31",
                "0.07",
                "t * 0.3",
                "2",
                "x",
                "i",
            ];
            out.push(format!("{name}({})", values[..many].join(", ")));
        }
    }
    let signs = [
        "x + t", "x - t", "x * t", "x / t", "-x", "x < t", "x > t", "x % t", "x ^ 1.5",
    ];
    out.extend(signs.map(String::from));
    out
}

#[test]
fn every_function_becomes_a_sound_shader() {
    let mut code = help();
    let all = all_functions();
    for (i, text) in all.iter().enumerate() {
        code += &Formula::read(text, &NAMES)
            .unwrap()
            .wgsl(&format!("one_{i}"), &NAMES);
    }
    let long = format!("{}x{}", "sin(".repeat(38), ")".repeat(38));
    let wide = vec!["x * 1.5"; 60].join(" + ");
    for (i, text) in [
        long,
        wide,
        "3".into(),
        "x".into(),
        "a = sin(x); b = a * t; a + b * a".into(),
    ]
    .iter()
    .enumerate()
    {
        code += &Formula::read(text, &NAMES)
            .unwrap()
            .wgsl(&format!("two_{i}"), &NAMES);
    }
    let module = naga::front::wgsl::parse_str(&code)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&code)));
    let (flags, caps) = (
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    let sound = naga::valid::Validator::new(flags, caps).validate(&module);
    sound.unwrap_or_else(|e| panic!("{}", e.emit_to_string(&code)));
}
