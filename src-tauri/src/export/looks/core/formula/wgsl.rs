use super::fun::{Fun, MOST};
use super::{Formula, Node};

pub const HELP: &str = include_str!("help.wgsl");

fn number(v: f32) -> String {
    let v = if v.is_finite() {
        v.clamp(-1e6, 1e6)
    } else {
        0.0
    };
    format!("({v:?})")
}

fn around(values: usize) -> &'static str {
    if values > 2 {
        ")"
    } else {
        ", 0.0)"
    }
}

// The same with the one value that is wanted of three.
fn after(values: usize, one: &'static str) -> &'static str {
    match (values > 2, one) {
        (true, ".r") => ").r",
        (true, ".g") => ").g",
        (true, ".b") => ").b",
        (true, _) => "))",
        (false, ".r") => ", 0.0).r",
        (false, ".g") => ", 0.0).g",
        (false, ".b") => ", 0.0).b",
        (false, _) => ", 0.0))",
    }
}

// Every call becomes a line of its own, so that long formulas do not nest deeply. Gives back the name of the
// result.
fn write(n: &Node, names: &[String], lines: &mut Vec<String>) -> String {
    let (f, all) = match n {
        Node::Num(v) => return number(*v),
        Node::Name(i) => return names[*i].clone(),
        Node::Call(f, all) => (*f, all),
    };
    let parts: Vec<String> = all.iter().map(|n| write(n, names, lines)).collect();
    // The pieces around and between the values.
    let (open, mid, close) = match (f, all.len()) {
        (Fun::Add, _) => ("(", " + ", ")"),
        (Fun::Sub, _) => ("(", " - ", ")"),
        (Fun::Mul, _) => ("(", " * ", ")"),
        (Fun::Div, _) => ("(", " / f_nz(", "))"),
        (Fun::Neg, _) => ("(-", "", ")"),
        (Fun::Less, _) => ("f_yes(", " < ", ")"),
        (Fun::More, _) => ("f_yes(", " > ", ")"),
        (Fun::If, _) => {
            let [a, b, c] = [0, 1, 2].map(|i| parts[i].as_str());
            lines.push(format!("select({c}, {b}, {a} > 0.5)"));
            return format!("a{}", lines.len());
        }
        (Fun::Sin, _) => ("f_sin(", "", ")"),
        (Fun::Cos, _) => ("f_cos(", "", ")"),
        (Fun::Tan, _) => ("clamp(tan(", "", "), -1e6, 1e6)"),
        (Fun::Atan, 1) => ("atan(", "", ")"),
        (Fun::Atan, _) => ("f_atan(", ", ", ")"),
        (Fun::Abs, _) => ("abs(", "", ")"),
        (Fun::Sign, _) => ("sign(", "", ")"),
        (Fun::Floor, _) => ("floor(", "", ")"),
        (Fun::Ceil, _) => ("ceil(", "", ")"),
        (Fun::Round, _) => ("floor(0.5 + ", "", ")"),
        (Fun::Fract, _) => ("fract(", "", ")"),
        (Fun::Sqrt, _) => ("sqrt(max(0.0, ", "", "))"),
        (Fun::Exp, _) => ("exp(min(14.0, ", "", "))"),
        (Fun::Log, _) => ("log(max(1e-6, ", "", "))"),
        (Fun::Pow, _) => ("clamp(pow(max(1e-6, abs(", ")), ", "), 0.0, 1e6)"),
        (Fun::Mod, _) => ("f_mod(", ", ", ")"),
        (Fun::Min, _) => ("min(", ", ", ")"),
        (Fun::Max, _) => ("max(", ", ", ")"),
        (Fun::Clamp, 3) => ("f_between(", ", ", ")"),
        (Fun::Clamp, _) => ("clamp(", "", ", 0.0, 1.0)"),
        (Fun::Mix, _) => ("mix(", ", ", ")"),
        (Fun::Step, _) => ("step(", ", ", ")"),
        (Fun::Smoothstep, _) => ("f_soft(", ", ", ")"),
        (Fun::Length, _) => ("length(vec2f(", ", ", "))"),
        (Fun::Rand, 1) => ("f_rand(", "", ", 0.0)"),
        (Fun::Rand, _) => ("f_rand(", ", ", ")"),
        (Fun::Noise, 1) => ("f_noise(", "", ", 0.0)"),
        (Fun::Noise, _) => ("f_noise(", ", ", ")"),
        (Fun::Fbm, 1) => ("f_fbm(", "", ", 0.0)"),
        (Fun::Fbm, _) => ("f_fbm(", ", ", ")"),
        (Fun::Ease, _) => ("f_ease(", "", ")"),
        (Fun::Spring, _) => ("f_spring(", "", ")"),
        (Fun::Bounce, _) => ("f_bounce(", "", ")"),
        (Fun::Pulse, _) => ("f_pulse(", ", ", ")"),
        (Fun::Out, _) => ("f_out(", "", ")"),
        (Fun::Into, _) => ("(1.0 - f_out(1.0 - ", "", "))"),
        (Fun::Snap, _) => ("f_snap(", "", ")"),
        (Fun::RotX, _) => {
            let [a, b, c] = [0, 1, 2].map(|i| parts[i].as_str());
            lines.push(format!("({a} * cos({c}) - {b} * sin({c}))"));
            return format!("a{}", lines.len());
        }
        (Fun::RotY, _) => {
            let [a, b, c] = [0, 1, 2].map(|i| parts[i].as_str());
            lines.push(format!("({a} * sin({c}) + {b} * cos({c}))"));
            return format!("a{}", lines.len());
        }
        (Fun::OneOf, n) => {
            let none = ", 0.0".repeat(MOST - n);
            let list = format!("array<f32, {}>({}{none})", MOST - 1, parts[1..].join(", "));
            lines.push(format!("f_one_of({}, {}.0, {list})", parts[0], n - 1));
            return format!("a{}", lines.len());
        }
        (Fun::Shuffled, _) => ("f_shuffled(", ", ", ")"),
        (Fun::Box, 5) => ("f_box(", ", ", ")"),
        (Fun::Box, _) => ("f_box(", ", ", ", 0.0)"),
        (Fun::Seg, _) => ("f_seg(", ", ", ")"),
        (Fun::Fill, 2) => ("f_fill(", ", ", ")"),
        (Fun::Fill, _) => ("f_fill(", "", ", 0.0)"),
        (Fun::Dither, _) => ("f_dither(", ", ", ")"),
        (Fun::Cells, _) => ("f_near(", ", ", ").x"),
        (Fun::Cell, _) => ("f_near(", ", ", ").y"),
        (Fun::Glyph, _) => ("f_glyph(", ", ", ")"),
        (Fun::CharAt, _) => ("f_char(", ", ", ")"),
        (Fun::Red, n) => ("p_red(", ", ", around(n)),
        (Fun::Green, n) => ("p_green(", ", ", around(n)),
        (Fun::Blue, n) => ("p_blue(", ", ", around(n)),
        (Fun::Lum, n) => ("p_lum(", ", ", around(n)),
        (Fun::Word, n) => ("p_word(", ", ", around(n)),
        (Fun::Next, n) => ("p_next(", ", ", around(n)),
        (Fun::InkEdge, _) => ("p_ink_edge(", ", ", ")"),
        (Fun::InkSoft, _) => ("p_ink_soft(", ", ", ")"),
        (Fun::InkMost, _) => ("p_ink_way(", ", ", ").x"),
        (Fun::InkMean, _) => ("p_ink_way(", ", ", ").y"),
        (Fun::LetterAt, _) => ("p_letter_at(", ", ", ")"),
        (Fun::WordHole, _) => ("p_word_hole(", ", ", ")"),
        (Fun::BlueNoise, _) => ("p_blue_noise(", ", ", ")"),
        (Fun::NearestTone, 4) => ("p_nearest(", ", ", ")"),
        (Fun::NearestTone, _) => ("p_nearest(", ", ", ", -1.0)"),
        (Fun::EdgeWay, _) => ("p_edges(", ", ", ").x"),
        (Fun::EdgeMuch, _) => ("p_edge(", ", ", ")"),
        (Fun::SortRun, _) => ("p_sort(", ", ", ")"),
        (Fun::PastRed, _) => ("p_past(", ", ", ").r"),
        (Fun::PastGreen, _) => ("p_past(", ", ", ").g"),
        (Fun::PastBlue, _) => ("p_past(", ", ", ").b"),
        (Fun::PastLum, _) => ("lum(p_past(", ", ", "))"),
        (Fun::ToneRed, _) => ("p_tone(", ", ", ").r"),
        (Fun::ToneGreen, _) => ("p_tone(", ", ", ").g"),
        (Fun::ToneBlue, _) => ("p_tone(", ", ", ").b"),
        (Fun::WasRed, n) => ("p_was(", ", ", after(n, ".r")),
        (Fun::WasGreen, n) => ("p_was(", ", ", after(n, ".g")),
        (Fun::WasBlue, n) => ("p_was(", ", ", after(n, ".b")),
        (Fun::WasLum, n) => ("lum(p_was(", ", ", after(n, ")")),
        // INVARIANT: only a formula of a drawing is read with these, and that never becomes a shader.
        (
            Fun::Val
            | Fun::Flow
            | Fun::Upto
            | Fun::Rank
            | Fun::Ahead
            | Fun::RowAt
            | Fun::Top
            | Fun::Low,
            _,
        )
        | (Fun::Rows | Fun::Cols | Fun::Highest | Fun::Lowest | Fun::Wide | Fun::High, _)
        | (Fun::Late | Fun::Land, _) => return number(0.0),
    };
    lines.push(format!("{open}{}{close}", parts.join(mid)));
    format!("a{}", lines.len())
}

impl Formula {
    // The same calculation as a function for a shader, which takes the names in their order.
    pub fn wgsl(&self, called: &str, names: &[&str]) -> String {
        let takes: Vec<String> = names.iter().map(|n| format!("v_{n}: f32")).collect();
        let names = names.iter().map(|n| format!("v_{n}")).collect();
        self.function(&format!("{called}({})", takes.join(", ")), names)
    }

    // The same for a function that takes everything at once, as a `Here` with a field `n_...` for each name.
    pub fn wgsl_of_here(&self, called: &str, names: &[&str]) -> String {
        let names = names.iter().map(|n| format!("h.n_{n}")).collect();
        self.function(&format!("{called}(h: Here)"), names)
    }

    fn function(&self, head: &str, names: Vec<String>) -> String {
        let mut out = format!("fn {head} -> f32 {{\n");
        let own = self.steps.iter().map(|s| format!("v_{}", s.0));
        let all: Vec<String> = names.into_iter().chain(own).collect();
        let mut lines = Vec::new();
        for (name, step) in &self.steps {
            let from = lines.len();
            let end = write(step, &all, &mut lines);
            out += &listed(&lines, from);
            out += &format!("  let v_{name} = clamp({end}, -1e6, 1e6);\n");
        }
        let from = lines.len();
        let end = write(&self.top, &all, &mut lines);
        out += &listed(&lines, from);
        out + &format!("  return clamp({end}, -1e6, 1e6);\n}}\n")
    }
}

fn listed(lines: &[String], from: usize) -> String {
    let own = lines.iter().enumerate().skip(from);
    own.map(|(i, line)| format!("  let a{} = {line};\n", i + 1))
        .collect()
}

pub fn help() -> String {
    HELP.to_string()
}
