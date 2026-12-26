use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Bool(bool),
    Num(u32),
    Str(String),
    List(Vec<Node>),
    Obj(Vec<(&'static str, Node)>),
}

impl From<&str> for Node {
    fn from(s: &str) -> Self {
        Node::Str(s.to_string())
    }
}

// INVARIANT: keys go out in the order they were written. The server turns the schema into a grammar
// that makes the model write its keys in that order, and `kind` must come before what depends on it.
impl Serialize for Node {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Node::Bool(b) => s.serialize_bool(*b),
            Node::Num(n) => s.serialize_u32(*n),
            Node::Str(t) => s.serialize_str(t),
            Node::List(v) => {
                let mut seq = s.serialize_seq(Some(v.len()))?;
                for x in v {
                    seq.serialize_element(x)?;
                }
                seq.end()
            }
            Node::Obj(v) => {
                let mut map = s.serialize_map(Some(v.len()))?;
                for (k, x) in v {
                    map.serialize_entry(k, x)?;
                }
                map.end()
            }
        }
    }
}

pub fn typed(name: &str) -> Node {
    Node::Obj(vec![("type", name.into())])
}

pub fn one_of<S: AsRef<str>>(names: &[S]) -> Node {
    let list = names.iter().map(|n| n.as_ref().into()).collect();
    Node::Obj(vec![("type", "string".into()), ("enum", Node::List(list))])
}

pub fn object(needs: Vec<(&'static str, Node)>, may: Vec<(&'static str, Node)>) -> Node {
    let required = needs.iter().map(|(k, _)| (*k).into()).collect();
    Node::Obj(vec![
        ("type", "object".into()),
        (
            "properties",
            Node::Obj(needs.into_iter().chain(may).collect()),
        ),
        ("required", Node::List(required)),
        ("additionalProperties", Node::Bool(false)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_stay_in_the_order_they_were_written() {
        let n = object(
            vec![
                ("kind", one_of(&["zoom"])),
                ("from", typed("number")),
                ("at", typed("number")),
            ],
            vec![("a", typed("string"))],
        );
        let s = serde_json::to_string(&n).unwrap();
        let at = |k: &str| s.find(&format!("\"{k}\":{{")).unwrap();
        assert!(at("kind") < at("from") && at("from") < at("at") && at("at") < at("a"));
        assert!(s.contains(r#""required":["kind","from","at"],"additionalProperties":false"#));
    }
}
