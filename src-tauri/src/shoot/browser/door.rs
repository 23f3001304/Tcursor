use crate::shoot::steps::Site;
use serde_json::{json, Value};
use std::collections::HashSet;

// Watches what the browser tells unasked. INVARIANT: no page but those of the one site is ever loaded, since
// the browser asks here first.
#[derive(Default)]
pub struct Door {
    // Without one the person is at the wheel, and may go where they like.
    pub site: Option<Site>,
    // The page itself, in contrast to pages that are set into it.
    pub main: String,
    // Where the page wanted to go and was not let.
    pub turned_away: Option<String>,
    pub loading: bool,
    on_the_way: HashSet<String>,
}

impl Door {
    // What to tell the browser in return.
    pub fn hear(&mut self, method: &str, p: &Value) -> Option<(&'static str, Value)> {
        let id = || p["requestId"].as_str().unwrap_or_default().to_string();
        match method {
            "Fetch.requestPaused" => return Some(self.asks(p)),
            "Page.javascriptDialogOpening" => {
                let yes = matches!(p["type"].as_str(), Some("alert" | "beforeunload"));
                return Some(("Page.handleJavaScriptDialog", json!({"accept": yes})));
            }
            "Target.targetCreated" => {
                let t = &p["targetInfo"];
                if t["type"] == "page" && t["openerId"].is_string() {
                    return Some(("Target.closeTarget", json!({"targetId": t["targetId"]})));
                }
            }
            "Page.frameStartedLoading" if p["frameId"] == self.main.as_str() => {
                self.loading = true;
                self.on_the_way.clear();
            }
            "Page.loadEventFired" => self.loading = false,
            "Page.frameStoppedLoading" if p["frameId"] == self.main.as_str() => {
                self.loading = false;
            }
            // These stay open for as long as the page does.
            "Network.requestWillBeSent" => {
                let kind = p["type"].as_str().unwrap_or_default();
                if !["EventSource", "Media", "Ping", "Prefetch"].contains(&kind) {
                    self.on_the_way.insert(id());
                }
            }
            "Network.loadingFinished" | "Network.loadingFailed" => {
                self.on_the_way.remove(&id());
            }
            _ => {}
        }
        None
    }

    fn asks(&mut self, p: &Value) -> (&'static str, Value) {
        let id = &p["requestId"];
        let to = p["request"]["url"].as_str().unwrap_or_default();
        let inside = p["frameId"] != self.main.as_str();
        if inside || self.site.as_ref().is_none_or(|s| s.holds(to)) {
            return ("Fetch.continueRequest", json!({"requestId": id}));
        }
        self.turned_away = Some(to.to_string());
        let why = json!({"requestId": id, "errorReason": "Aborted"});
        ("Fetch.failRequest", why)
    }

    // Nothing is being fetched.
    pub fn quiet(&self) -> bool {
        !self.loading && self.on_the_way.is_empty()
    }
}
