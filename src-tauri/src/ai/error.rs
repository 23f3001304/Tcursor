#[derive(serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiErrorKind {
    Offline,
    NoModel,
    Unreached,
    Key,
    Credit,
    Stopped,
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

    pub fn no_key() -> Self {
        Self::new(
            AiErrorKind::Key,
            "There is no key for Claude yet. Open Settings, AI, and paste one there.",
        )
    }

    pub fn wrong_key() -> Self {
        Self::new(
            AiErrorKind::Key,
            "Anthropic did not accept the key. Open Settings, AI, and paste it again, or make a new one at console.anthropic.com.",
        )
    }

    pub fn not_allowed() -> Self {
        Self::new(
            AiErrorKind::Key,
            "This key may not use that model. Pick another model in Settings, AI, or use another key.",
        )
    }

    pub fn no_credit() -> Self {
        Self::new(
            AiErrorKind::Credit,
            "Your Anthropic account has no credit left, or reached its spending limit. Open console.anthropic.com to add some, then try again.",
        )
    }

    pub fn no_answer() -> Self {
        Self::new(
            AiErrorKind::Unreached,
            "Claude could not be reached. Check your internet connection and try again.",
        )
    }

    pub fn busy() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "Claude is very busy at the moment. Try again in a few minutes.",
        )
    }

    pub fn declined() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "Claude did not want to work on this recording. Try again, or say it in other words.",
        )
    }

    // What the service said goes along: it names things no list here can foresee, such as an
    // account that needs a setting changed.
    pub fn turned_down(said: &str) -> Self {
        let said: String = said.chars().take(200).collect();
        Self::new(
            AiErrorKind::Failed,
            format!("Claude turned the request down: \"{said}\" Try again, or look at your account at console.anthropic.com."),
        )
    }

    pub fn stopped() -> Self {
        Self::new(AiErrorKind::Stopped, "Stopped. Ask again when you like.")
    }

    pub fn not_agreed() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "Pictures of the recording are only sent after you agree. Ask again and agree first.",
        )
    }

    pub fn no_claude_code() -> Self {
        Self::new(
            AiErrorKind::Failed,
            "Claude Code could not be started on this computer. Install it, sign in, and try again.",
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
            AiError::no_key(),
            AiError::wrong_key(),
            AiError::not_allowed(),
            AiError::no_credit(),
            AiError::no_answer(),
            AiError::busy(),
            AiError::declined(),
            AiError::turned_down("Your credit balance is too low."),
            AiError::stopped(),
            AiError::not_agreed(),
            AiError::no_claude_code(),
        ] {
            let m = e.message;
            assert!(
                ["ry again", "Pick", "pick", "Open", "retry", "Ask again"]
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
