// Lets a model give back more than its file says: what it works out on the way.
// INVARIANT: the file is one protobuf message. Two of them, one behind the other, are read as one message with the
// lists of both, so the nodes and outputs written here join those of the file.

// Fields of the messages `ModelProto`, `GraphProto`, `NodeProto`, `AttributeProto`, `ValueInfoProto` and `TypeProto`
// in `onnx.proto`.
const GRAPH: u8 = 7;
const NODE: u8 = 1;
const OUTPUT: u8 = 12;
const TAKES: u8 = 1;
const GIVES: u8 = 2;
const DOES: u8 = 4;
const WITH: u8 = 5;
const NAME: u8 = 1;
const VALUE: u8 = 3;
const TYPE_OF_VALUE: u8 = 20;
const WHOLE_NUMBER: u8 = 2;
const TYPE: u8 = 2;
const TENSOR: u8 = 1;
const ELEMENT: u8 = 1;
const FLOAT: u8 = 1;

pub struct Node<'a> {
    pub does: &'a str,
    pub takes: &'a [&'a str],
    pub gives: &'a str,
    // A setting that is a small whole number.
    pub with: Option<(&'a str, u8)>,
}

// A small number. Bits 0 to 2 of the key say that it is one.
fn number(field: u8, v: u8) -> Vec<u8> {
    let key = (field as u16) << 3;
    match key < 128 {
        true => vec![key as u8, v],
        false => vec![key as u8 | 128, (key >> 7) as u8, v],
    }
}

fn part(field: u8, bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![(field << 3) | 2];
    let mut long = bytes.len();
    while long > 127 {
        out.push(long as u8 | 128);
        long >>= 7;
    }
    out.push(long as u8);
    out.extend_from_slice(bytes);
    out
}

impl Node<'_> {
    fn bytes(&self) -> Vec<u8> {
        let takes = self.takes.iter().flat_map(|t| part(TAKES, t.as_bytes()));
        let mut out: Vec<u8> = takes.collect();
        out.extend(part(GIVES, self.gives.as_bytes()));
        out.extend(part(DOES, self.does.as_bytes()));
        if let Some((name, v)) = self.with {
            let mut own = part(NAME, name.as_bytes());
            own.extend(number(VALUE, v));
            own.extend(number(TYPE_OF_VALUE, WHOLE_NUMBER));
            out.extend(part(WITH, &own));
        }
        out
    }
}

// What has to stand behind the file. All of `gives` are numbers of 32 bits.
pub fn more(nodes: &[Node], gives: &[&str]) -> Vec<u8> {
    let mut graph: Vec<u8> = nodes.iter().flat_map(|n| part(NODE, &n.bytes())).collect();
    for name in gives {
        let mut own = part(NAME, name.as_bytes());
        own.extend(part(TYPE, &part(TENSOR, &number(ELEMENT, FLOAT))));
        graph.extend(part(OUTPUT, &own));
    }
    part(GRAPH, &graph)
}

#[cfg(test)]
#[path = "more_tests.rs"]
mod tests;
