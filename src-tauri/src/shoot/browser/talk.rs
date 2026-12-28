use super::door::Door;
use super::wire::Wire;
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(30);

// Questions and answers with one page of the browser.
pub struct Talk {
    wire: Wire,
    last: u64,
    pub door: Door,
}

impl Talk {
    pub fn new(wire: Wire) -> Self {
        Self {
            wire,
            last: 0,
            door: Door::default(),
        }
    }

    fn send(&mut self, method: &str, params: Value) -> Result<u64, String> {
        self.last += 1;
        let ask = json!({"id": self.last, "method": method, "params": params});
        self.wire.say(&ask.to_string())?;
        Ok(self.last)
    }

    // One message. What was told unasked goes to the door, an answer comes back.
    fn hear(&mut self, wait: Duration) -> Result<Option<Value>, String> {
        let Some(text) = self.wire.hear(wait)? else {
            return Ok(None);
        };
        let said: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let Some(method) = said["method"].as_str() else {
            return Ok(Some(said));
        };
        if let Some((method, params)) = self.door.hear(method, &said["params"]) {
            self.send(method, params)?;
        }
        Ok(None)
    }

    pub fn ask(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params)?;
        let until = Instant::now() + LONGEST;
        while Instant::now() < until {
            let left = until - Instant::now();
            let Some(mut said) = self.hear(left)? else {
                continue;
            };
            if said["id"] != id {
                continue;
            }
            return match said.get("error") {
                Some(e) => Err(format!("The browser did not do {method}: {}", e["message"])),
                None => Ok(said["result"].take()),
            };
        }
        Err("The page does not answer any more.".into())
    }

    // Listens for a while without asking.
    pub fn listen(&mut self, long: Duration) -> Result<(), String> {
        let until = Instant::now() + long;
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            self.hear(left)?;
        }
        Ok(())
    }

    // What a line of script in the page gives.
    pub fn eval(&mut self, script: &str) -> Result<Value, String> {
        let how = json!({"expression": script, "returnByValue": true, "userGesture": false});
        let mut said = self.ask("Runtime.evaluate", how)?;
        match said.get("exceptionDetails") {
            Some(e) => Err(format!(
                "The page did not answer: {}",
                e["exception"]["description"]
            )),
            None => Ok(said["result"]["value"].take()),
        }
    }
}
