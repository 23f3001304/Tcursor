use super::eval::From;
use super::fun::{Fun, DRAWING, PICTURE, TABLE};
use super::{Formula, Node, FUNS, MAX_DEEP, MAX_LONG, MAX_OWN, MAX_PARTS};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f32),
    Word(String),
    Sign(char),
    // `<=` and `>=` are the same as `<` and `>` here.
    End,
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let all: Vec<char> = text.chars().collect();
    let (mut i, mut out) = (0, Vec::new());
    let run = |from: usize, on: &dyn Fn(char) -> bool| {
        let more = all[from..].iter().take_while(|c| on(**c)).count();
        (
            all[from..from + more].iter().collect::<String>(),
            from + more,
        )
    };
    while i < all.len() {
        let c = all[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let (word, to) = run(i, &|c| c.is_ascii_digit() || c == '.');
            let v: f32 = word
                .parse()
                .map_err(|_| format!("\"{word}\" is not a number"))?;
            out.push(Token::Num(v));
            i = to;
        } else if c.is_ascii_alphabetic() || c == '_' {
            let (word, to) = run(i, &|c| c.is_ascii_alphanumeric() || c == '_');
            out.push(Token::Word(word));
            i = to;
        } else if "+-*/%^(),<>=;".contains(c) {
            out.push(Token::Sign(c));
            let or_same = "<>".contains(c) && all.get(i + 1) == Some(&'=');
            i += 1 + or_same as usize;
        } else {
            return Err(format!("the sign \"{c}\" has no meaning here"));
        }
    }
    out.push(Token::End);
    Ok(out)
}

// What a formula can ask for besides its names.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Knows {
    Sums,
    // What a picture shows, or what stands in the table of a drawing.
    Picture,
    Table,
}

struct Reader {
    all: Vec<Token>,
    at: usize,
    names: Vec<String>,
    parts: usize,
    knows: Knows,
}

type Made = Result<Node, String>;

impl Reader {
    fn take(&mut self, c: char) -> bool {
        let there = self.all[self.at] == Token::Sign(c);
        self.at += there as usize;
        there
    }

    fn call(&mut self, f: Fun, all: Vec<Node>) -> Made {
        // Chance that is smooth takes far more work than a sum.
        self.parts += match f {
            Fun::Fbm | Fun::InkEdge | Fun::InkSoft | Fun::InkMost | Fun::InkMean => 12,
            Fun::Cells | Fun::Cell => 9,
            Fun::Noise => 3,
            _ => 1,
        };
        if self.parts > MAX_PARTS {
            return Err("it has too many parts".into());
        }
        let n = Node::Call(f, all);
        // What never changes is worked out now.
        let Node::Call(_, all) = &n else { return Ok(n) };
        let fixed = all.iter().all(|n| matches!(n, Node::Num(_))) && !f.looks();
        Ok(if fixed {
            Node::Num(n.eval(&From::names(&[])))
        } else {
            n
        })
    }

    fn compare(&mut self, deep: usize) -> Made {
        if deep > MAX_DEEP {
            return Err("it has too many brackets in each other".into());
        }
        let a = self.sum(deep)?;
        for (c, f) in [('<', Fun::Less), ('>', Fun::More)] {
            if self.take(c) {
                let b = self.sum(deep)?;
                return self.call(f, vec![a, b]);
            }
        }
        Ok(a)
    }

    fn sum(&mut self, deep: usize) -> Made {
        let mut a = self.product(deep)?;
        loop {
            let f = if self.take('+') {
                Fun::Add
            } else if self.take('-') {
                Fun::Sub
            } else {
                return Ok(a);
            };
            let b = self.product(deep)?;
            a = self.call(f, vec![a, b])?;
        }
    }

    fn product(&mut self, deep: usize) -> Made {
        let mut a = self.signed(deep)?;
        loop {
            let f = if self.take('*') {
                Fun::Mul
            } else if self.take('/') {
                Fun::Div
            } else if self.take('%') {
                Fun::Mod
            } else {
                return Ok(a);
            };
            let b = self.signed(deep)?;
            a = self.call(f, vec![a, b])?;
        }
    }

    fn signed(&mut self, deep: usize) -> Made {
        if deep > MAX_DEEP {
            return Err("it has too many signs in a row".into());
        }
        if self.take('-') {
            let a = self.signed(deep + 1)?;
            return self.call(Fun::Neg, vec![a]);
        }
        if self.take('+') {
            return self.signed(deep + 1);
        }
        let a = self.one(deep)?;
        if self.take('^') {
            let b = self.signed(deep + 1)?;
            return self.call(Fun::Pow, vec![a, b]);
        }
        Ok(a)
    }

    fn one(&mut self, deep: usize) -> Made {
        let token = self.all[self.at].clone();
        self.at += (token != Token::End) as usize;
        match token {
            Token::Num(v) => Ok(Node::Num(v)),
            Token::Sign('(') => {
                let a = self.compare(deep + 1)?;
                self.close(a)
            }
            Token::Word(w) => self.word(&w, deep),
            Token::Sign(c) => Err(format!("a value is missing before \"{c}\"")),
            Token::End => Err("it stops where a value should follow".into()),
        }
    }

    fn close(&mut self, a: Node) -> Made {
        if self.take(')') {
            Ok(a)
        } else {
            Err("a bracket is not closed".into())
        }
    }

    fn word(&mut self, w: &str, deep: usize) -> Made {
        if !self.take('(') {
            let fixed = [("pi", PI), ("tau", TAU)];
            if let Some((_, v)) = fixed.iter().find(|(n, _)| *n == w) {
                return Ok(Node::Num(*v));
            }
            if let Some(at) = self.names.iter().position(|n| n == w) {
                return Ok(Node::Name(at));
            }
            let table = TABLE.iter().filter(|_| self.knows == Knows::Table);
            if let Some((_, f)) = table.clone().find(|(n, _)| *n == w) {
                return self.call(*f, Vec::new());
            }
            let more: String = table.map(|(n, _)| format!(", {n}")).collect();
            let names = self.names.join(", ");
            return Err(format!(
                "\"{w}\" is not known here. There are {names}{more}, pi"
            ));
        }
        let own: &[(&str, Fun, usize, usize)] = match self.knows {
            Knows::Sums => &[],
            Knows::Picture => &PICTURE,
            Knows::Table => &DRAWING,
        };
        let seen = own.iter();
        let Some((_, f, least, most)) = FUNS.iter().chain(seen.clone()).find(|f| f.0 == w) else {
            let all: Vec<&str> = FUNS.iter().chain(seen).map(|f| f.0).collect();
            return Err(format!(
                "there is no function \"{w}\". There are {}",
                all.join(", ")
            ));
        };
        let mut all = vec![self.compare(deep + 1)?];
        while self.take(',') {
            all.push(self.compare(deep + 1)?);
        }
        if !self.take(')') {
            return Err(format!("the bracket of \"{w}\" is not closed"));
        }
        if !(*least..=*most).contains(&all.len()) {
            return Err(format!("\"{w}\" takes {most} values, not {}", all.len()));
        }
        if *f == Fun::Clamp && all.len() == 2 {
            return Err("\"clamp\" takes 1 or 3 values, not 2".into());
        }
        self.call(*f, all)
    }
}

fn free(name: &str, names: &[String]) -> Result<(), String> {
    let taken = names.iter().any(|n| n == name) || ["pi", "tau"].contains(&name);
    match taken || FUNS.iter().any(|f| f.0 == name) {
        true => Err(format!("\"{name}\" already means something else")),
        false => Ok(()),
    }
}

pub fn read(text: &str, names: &[&str], knows: Knows) -> Result<Formula, String> {
    if text.len() > MAX_LONG {
        return Err(format!("it is longer than {MAX_LONG} signs"));
    }
    let mut r = Reader {
        all: tokens(text)?,
        at: 0,
        names: names.iter().map(|n| n.to_string()).collect(),
        parts: 0,
        knows,
    };
    let mut steps = Vec::new();
    while let [Token::Word(name), Token::Sign('=')] = &r.all[r.at..(r.at + 2).min(r.all.len())] {
        let name = name.clone();
        free(&name, &r.names)?;
        if steps.len() == MAX_OWN {
            return Err(format!("it has more than {MAX_OWN} steps"));
        }
        r.at += 2;
        let made = r.compare(0)?;
        if !r.take(';') {
            return Err(format!("a ; is missing after the step \"{name}\""));
        }
        r.names.push(name.clone());
        steps.push((name, made));
    }
    let top = r.compare(0)?;
    r.take(';');
    match &r.all[r.at] {
        Token::End => Ok(Formula { steps, top }),
        Token::Sign('=') => Err("a step is written as name = value;".into()),
        Token::Sign(c) => Err(format!("\"{c}\" is one too many")),
        Token::Num(v) => Err(format!("a sign such as * is missing before {v}")),
        Token::Word(w) => Err(format!("a sign such as * is missing before \"{w}\"")),
    }
}
