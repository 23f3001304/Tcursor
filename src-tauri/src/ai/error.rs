#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiErrorKind {
    Offline,
    NoModel,
    Failed,
}

#[derive(serde::Serialize, Clone, Debug, PartialEq, Eq)]
pub struct AiError {
    pub kind: AiErrorKind,
    pub message: String,
}

impl AiError {
    fn new(kind: AiErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn offline() -> Self {
        Self::new(
            AiErrorKind::Offline,
            "The AI is not running. Open the Ollama app and try again. If you do not have it yet, you can get it for free at ollama.com.",
        )
    }

    pub fn no_model() -> Self {
        Self::new(
            AiErrorKind::NoModel,
            "Ollama is running, but it has no AI model yet. Open the Ollama app, download a model, then try again.",
        )
    }

    pub fn model_missing(model: &str) -> Self {
        Self::new(
            AiErrorKind::NoModel,
            format!("The AI model \"{model}\" is not on this computer any more. Pick another model, or download this one again in the Ollama app."),
        )
    }

    pub fn timed_out() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "The AI took too long to answer. Ask for one thing at a time, or pick a smaller model.",
        )
    }

    pub fn out_of_memory() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "This computer does not have enough free memory for that AI model. Close some apps, or pick a smaller model.",
        )
    }

    pub fn unreadable() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "The AI gave an answer that could not be used. Try again, or say it in other words.",
        )
    }

    pub fn refused(code: u16) -> Self {
        Self::new(
            AiErrorKind::Failed,
            format!("The AI could not answer (error {code}). Restart the Ollama app and try again, or pick another model."),
        )
    }

    pub fn recording() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "The clicks and keys of this recording could not be read, so the AI has nothing to go on. Close the project, open it again and retry.",
        )
    }

    pub fn crashed() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "Something went wrong while asking the AI. Try again.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ui_can_tell_no_ai_from_it_failed() {
        let wire = |e: AiError| serde_json::to_value(e).unwrap();
        assert_eq!(wire(AiError::offline())["kind"], "offline");
        assert_eq!(wire(AiError::no_model())["kind"], "no_model");
        assert_eq!(wire(AiError::model_missing("m"))["kind"], "no_model");
        assert_eq!(wire(AiError::timed_out())["kind"], "failed");
        assert!(wire(AiError::unreadable())["message"].is_string());
    }

    #[test]
    fn every_message_says_what_to_do_in_plain_words() {
        for e in [
            AiError::offline(),
            AiError::no_model(),
            AiError::model_missing("m"),
            AiError::timed_out(),
            AiError::out_of_memory(),
            AiError::unreadable(),
            AiError::refused(500),
            AiError::recording(),
            AiError::crashed(),
        ] {
            let m = e.message;
            assert!(
                ["ry again", "Pick", "pick", "Open", "retry"]
                    .iter()
                    .any(|w| m.contains(w)),
                "says nothing to do: {m}"
            );
            for jargon in ["HTTP", "localhost", "JSON", "serve", "pull", "\u{2014}"] {
                assert!(!m.contains(jargon), "{jargon} in: {m}");
            }
        }
    }
}
