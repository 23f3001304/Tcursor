use serde_json::{json, Map, Value};

// What a field of an op may hold. The schema the model is given and the check its answer goes
// through are both made from this, so they cannot say different things.
#[derive(Clone, Copy, Debug)]
pub enum Kind {
    At,
    Num(f32, f32),
    Count(u32),
    Flag,
    Pick(&'static [&'static str]),
    Words(usize),
    // So many texts of so many letters.
    Texts(usize, usize),
    Spot,
    Spots(usize),
    Shift,
    Area,
    Areas(usize),
    Moments(usize),
    Id,
    Ids,
    Settings,
    // A colour as `#rrggbb`.
    Tone,
    // An object with fields of its own, all of them optional.
    Part(&'static [Field]),
    Ops(usize),
    // Steps of a demo.
    Steps(usize),
    // Main frames of a sketch.
    Frames(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub kind: Kind,
    pub must: bool,
    pub say: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct OpSpec {
    pub name: &'static str,
    pub say: &'static str,
    pub fields: &'static [Field],
}

pub const fn must(key: &'static str, kind: Kind, say: &'static str) -> Field {
    Field {
        key,
        kind,
        must: true,
        say,
    }
}

pub const fn may(key: &'static str, kind: Kind, say: &'static str) -> Field {
    Field {
        key,
        kind,
        must: false,
        say,
    }
}

fn list(of: Value, least: usize, most: usize) -> Value {
    json!({"type": "array", "items": of, "minItems": least, "maxItems": most})
}

impl Kind {
    fn schema(&self) -> Value {
        let part = json!({"type": "number", "minimum": 0, "maximum": 1});
        match *self {
            Kind::At => json!({"type": "number", "minimum": 0}),
            Kind::Num(lo, hi) => {
                json!({"type": "number", "minimum": round(lo), "maximum": round(hi)})
            }
            Kind::Count(most) => json!({"type": "integer", "minimum": 0, "maximum": most}),
            Kind::Flag => json!({"type": "boolean"}),
            Kind::Pick(of) => json!({"type": "string", "enum": of}),
            Kind::Words(most) => json!({"type": "string", "maxLength": most}),
            Kind::Texts(most, long) => list(json!({"type": "string", "maxLength": long}), 1, most),
            Kind::Spot => list(part, 2, 2),
            Kind::Spots(most) => list(list(part, 2, 2), 1, most),
            Kind::Shift => list(
                json!({"type": "number", "minimum": -0.5, "maximum": 0.5}),
                2,
                2,
            ),
            Kind::Area => list(part, 4, 4),
            Kind::Areas(most) => list(list(part, 4, 4), 1, most),
            Kind::Moments(most) => list(json!({"type": "number", "minimum": 0}), 1, most),
            Kind::Id => json!({"type": "string"}),
            Kind::Ids => list(json!({"type": "string"}), 1, 50),
            Kind::Settings => json!({"type": "object"}),
            Kind::Tone => json!({"type": "string", "pattern": "^#[0-9a-fA-F]{6}$"}),
            Kind::Part(of) => object(of),
            Kind::Steps(most) => list(crate::shoot::steps::schema(), 1, most),
            Kind::Frames(most) => list(crate::ai::director::board::schema(), 1, most),
            Kind::Ops(most) => {
                let all: Vec<Value> = super::table::OPS.iter().map(OpSpec::schema).collect();
                list(json!({"anyOf": all}), 1, most)
            }
        }
    }
}

pub fn round(v: f32) -> f64 {
    (v as f64 * 1000.0).round() / 1000.0
}

// The schema of an object with these fields and no others.
pub fn object(fields: &[Field]) -> Value {
    let props: Map<String, Value> = fields
        .iter()
        .map(|f| {
            let mut s = f.kind.schema();
            if !f.say.is_empty() {
                s["description"] = f.say.into();
            }
            (f.key.to_string(), s)
        })
        .collect();
    let needed: Vec<&str> = fields.iter().filter(|f| f.must).map(|f| f.key).collect();
    json!({
        "type": "object",
        "properties": props,
        "required": needed,
        "additionalProperties": false,
    })
}

impl OpSpec {
    fn schema(&self) -> Value {
        let mut s = object(self.fields);
        s["properties"]["do"] =
            json!({"type": "string", "const": self.name, "description": self.say});
        if let Some(needed) = s["required"].as_array_mut() {
            needed.insert(0, "do".into());
        }
        if self.name == super::table::CHANGE {
            s["additionalProperties"] = true.into();
        }
        s
    }
}
