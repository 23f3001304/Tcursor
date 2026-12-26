use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

const VISION_FAMILIES: [&str; 7] = [
    "clip",
    "mllama",
    "llava",
    "qwen2vl",
    "qwen2_5vl",
    "gemma3",
    "siglip",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Abilities {
    pub vision: bool,
    pub thinks: bool,
}

fn cache() -> &'static Mutex<HashMap<String, Abilities>> {
    static KNOWN: OnceLock<Mutex<HashMap<String, Abilities>>> = OnceLock::new();
    KNOWN.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn has_vision(model: &str) -> bool {
    abilities(model).vision
}

pub fn abilities(model: &str) -> Abilities {
    if let Some(&hit) = cache()
        .lock()
        .ok()
        .and_then(|c| c.get(model).copied())
        .as_ref()
    {
        return hit;
    }
    let Some(found) = ask(model) else {
        return Abilities::default();
    };
    if let Ok(mut c) = cache().lock() {
        c.insert(model.to_string(), found);
    }
    found
}

fn ask(model: &str) -> Option<Abilities> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(2))
        .timeout_read(std::time::Duration::from_secs(10))
        .build();
    agent
        .post("http://localhost:11434/api/show")
        .send_json(serde_json::json!({ "model": model, "name": model }))
        .ok()
        .and_then(|r| r.into_string().ok())
        .map(|body| parse_show(&body))
}

pub(crate) fn parse_show(json: &str) -> Abilities {
    let v: serde_json::Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(_) => return Abilities::default(),
    };
    let can = |what: &str| {
        v["capabilities"]
            .as_array()
            .is_some_and(|c| c.iter().any(|s| s.as_str() == Some(what)))
    };
    let family = v["details"]["families"].as_array().is_some_and(|f| {
        f.iter()
            .filter_map(|s| s.as_str())
            .any(|s| VISION_FAMILIES.contains(&s.to_lowercase().as_str()))
    });
    let projector = v["projector_info"]
        .as_object()
        .is_some_and(|o| !o.is_empty());
    Abilities {
        vision: can("vision") || family || projector,
        thinks: can("thinking"),
    }
}

#[cfg(test)]
mod tests {
    use super::parse_show;

    fn sees(json: &str) -> bool {
        parse_show(json).vision
    }

    #[test]
    fn a_model_that_thinks_says_so_in_its_capabilities() {
        assert!(parse_show(r#"{"capabilities":["completion","thinking"]}"#).thinks);
        assert!(!parse_show(r#"{"capabilities":["completion"]}"#).thinks);
    }

    #[test]
    fn a_capabilities_array_naming_vision_is_the_primary_signal() {
        assert!(sees(r#"{"capabilities":["completion","vision"]}"#));
        assert!(!sees(r#"{"capabilities":["completion","tools"]}"#));
    }

    #[test]
    fn a_known_projector_family_still_counts_on_an_older_server() {
        assert!(sees(r#"{"details":{"families":["mllama","clip"]}}"#));
        assert!(sees(r#"{"details":{"families":["qwen2_5vl"]}}"#));
        assert!(!sees(r#"{"details":{"families":["llama"]}}"#));
    }

    #[test]
    fn a_non_empty_projector_block_counts_too() {
        assert!(sees(
            r#"{"projector_info":{"clip.has_vision_encoder":true}}"#
        ));
        assert!(!sees(r#"{"projector_info":{}}"#));
    }

    #[test]
    fn anything_unrecognised_is_text_only_and_never_an_error() {
        assert!(!sees("not json at all"));
        assert!(!sees("{}"));
        assert!(
            !sees(r#"{"capabilities":"vision"}"#),
            "a string where an array belongs is not a claim of vision"
        );
    }
}
