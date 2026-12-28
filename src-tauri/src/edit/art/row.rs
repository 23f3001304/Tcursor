use super::usual;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_ROWS: usize = 400;
pub const MAX_MORE: usize = 60;
pub const MAX_NAME: usize = 160;

// One line of a table: a name, its number, and `more` numbers when there are several columns.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(from = "Raw")]
pub struct Row {
    #[serde(skip_serializing_if = "usual")]
    pub name: String,
    pub value: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<f32>,
    // A colour, an icon and some words of its own.
    #[serde(skip_serializing_if = "usual")]
    pub tone: String,
    #[serde(skip_serializing_if = "usual")]
    pub icon: String,
    #[serde(skip_serializing_if = "usual")]
    pub note: String,
    // A picture of its own, for a part whose asset is "row".
    #[serde(skip_serializing_if = "usual")]
    pub asset: String,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Whole {
    name: String,
    value: f32,
    more: Vec<f32>,
    tone: String,
    icon: String,
    note: String,
    asset: String,
}

// A row can also be written as a list, `["May", 12, 14]`, or as a name or a number alone.
#[derive(Deserialize)]
#[serde(untagged)]
enum Raw {
    Number(f32),
    Name(String),
    List(Vec<Value>),
    Whole(Whole),
}

impl From<Raw> for Row {
    fn from(raw: Raw) -> Row {
        match raw {
            Raw::Number(value) => Row {
                value,
                ..Row::default()
            },
            Raw::Name(name) => Row {
                name,
                ..Row::default()
            },
            Raw::List(all) => {
                let name = all.iter().find_map(Value::as_str).unwrap_or_default();
                let mut numbers = all.iter().filter_map(Value::as_f64).map(|v| v as f32);
                Row {
                    name: name.into(),
                    value: numbers.next().unwrap_or(0.0),
                    more: numbers.collect(),
                    ..Row::default()
                }
            }
            Raw::Whole(w) => Row {
                name: w.name,
                value: w.value,
                more: w.more,
                tone: w.tone,
                icon: w.icon,
                note: w.note,
                asset: w.asset,
            },
        }
    }
}

impl Row {
    // Its number in this column, the first one being 0.
    pub fn at(&self, column: usize) -> f32 {
        match column {
            0 => self.value,
            n => self.more.get(n - 1).copied().unwrap_or(0.0),
        }
    }

    pub fn columns(&self) -> usize {
        1 + self.more.len()
    }

    pub fn tidy(&mut self) {
        let real = |v: f32| if v.is_finite() { v } else { 0.0 };
        self.value = real(self.value);
        self.more.truncate(MAX_MORE);
        self.more.iter_mut().for_each(|v| *v = real(*v));
        for s in [&mut self.name, &mut self.note] {
            if s.chars().count() > MAX_NAME {
                *s = s.chars().take(MAX_NAME).collect();
            }
        }
    }
}
