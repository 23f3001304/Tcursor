use crate::shoot::browser::Browser;
use crate::shoot::film::roll::Roll;
use crate::shoot::run::stage::Stage;
use crate::shoot::steps::{never, Site};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

const SCRIPTS: [&str; 3] = [
    include_str!("clock.js"),
    include_str!("tree.js"),
    include_str!("tidy.js"),
];
pub const WIDE: [f32; 2] = [1280.0, 720.0];
pub const TALL: [f32; 2] = [450.0, 800.0];
// A picture is taken at least this often, for what moves without saying so.
const LEAST: u32 = 6;
const LOAD: Duration = Duration::from_secs(25);
const SETTLE: Duration = Duration::from_millis(400);

// The page in TCursor's own browser. Its time stands still until `pass`.
pub struct Set {
    pub(super) web: Browser,
    pub(super) size: [f32; 2],
    pub(super) sharp: f32,
    pub roll: Option<Roll>,
    pub(super) now: f64,
    pub(super) touched: bool,
    pub(super) typing: bool,
    pub(super) dark: bool,
    pub(super) since: u32,
    // What was done about cookie questions.
    pub tidied: Vec<String>,
}

impl Set {
    pub fn new(web: Browser, tall: bool) -> Result<Self, String> {
        let (size, sharp) = if tall { (TALL, 2.4) } else { (WIDE, 2.0) };
        let mut s = Self {
            web,
            size,
            sharp,
            roll: None,
            now: 0.0,
            touched: false,
            typing: false,
            dark: false,
            since: 0,
            tidied: Vec::new(),
        };
        for domain in ["Page", "Runtime", "Network"] {
            s.tell(&format!("{domain}.enable"), json!({}))?;
        }
        let tree = s.tell("Page.getFrameTree", json!({}))?;
        let main = tree["frameTree"]["frame"]["id"]
            .as_str()
            .unwrap_or_default();
        s.web.talk.door.main = main.into();
        s.tell("Browser.setDownloadBehavior", json!({"behavior": "deny"}))?;
        s.tell("Target.setDiscoverTargets", json!({"discover": true}))?;
        Ok(s)
    }

    // From here on the page's time is held, and it stays on its site.
    pub fn close_the_door(&mut self, site: Site) -> Result<(), String> {
        self.web.talk.door.site = Some(site);
        let pages = json!({"patterns": [{"urlPattern": "*", "resourceType": "Document"}]});
        self.tell("Fetch.enable", pages)?;
        let [w, h] = self.size;
        let how =
            json!({"width": w, "height": h, "deviceScaleFactor": self.sharp, "mobile": false});
        self.tell("Emulation.setDeviceMetricsOverride", how)?;
        self.tell(
            "Emulation.setFocusEmulationEnabled",
            json!({"enabled": true}),
        )?;
        self.tell("Animation.enable", json!({}))?;
        self.tell("Animation.setPlaybackRate", json!({"playbackRate": 0}))?;
        let all = json!({"source": SCRIPTS.join("\n")});
        self.tell("Page.addScriptToEvaluateOnNewDocument", all)?;
        Ok(())
    }

    pub(super) fn tell(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.web.talk.ask(method, params)
    }

    // Asks the page, and once more when it has just made way for another one.
    pub(super) fn ask(&mut self, script: &str) -> Result<Value, String> {
        match self.web.talk.eval(script) {
            Err(_) if self.web.talk.door.loading => {
                self.arrive()?;
                self.web.talk.eval(script)
            }
            // The scripts are not there in the first moment of a new page.
            Err(e) if e.contains("defined") => {
                self.web.talk.listen(Duration::from_millis(100))?;
                self.arrive()?;
                self.web.talk.eval(script).map_err(|_| e)
            }
            r => r,
        }
    }

    // Waits until a page is there. None of this is in the film.
    pub(super) fn arrive(&mut self) -> Result<(), String> {
        let (began, mut quiet) = (Instant::now(), None);
        while began.elapsed() < LOAD {
            self.web.talk.listen(Duration::from_millis(20))?;
            let ready = self
                .web
                .talk
                .eval("document.readyState === 'complete' && document.fonts.status === 'loaded'");
            let there = ready.is_ok_and(|r| r == true) && self.web.talk.door.quiet();
            let since = *quiet.get_or_insert_with(Instant::now);
            if !there {
                quiet = None;
            } else if since.elapsed() > SETTLE {
                break;
            }
            // A page that waits for its own time gets some, slowly, so that little of what moves is missed.
            if began.elapsed() > SETTLE * 3 {
                let _ = self.web.talk.eval("window.__clock?.step(8)");
            }
        }
        self.web.talk.door.loading = false;
        self.touched = true;
        let (title, words) = self.words()?;
        if never::human(&title, &words) {
            return Err(never::HUMAN.into());
        }
        self.tidy()
    }

    fn tidy(&mut self) -> Result<(), String> {
        let did = self.web.talk.eval("window.__tidy?.run() ?? []")?;
        let did = did.as_array().cloned().unwrap_or_default();
        self.tidied
            .extend(did.iter().filter_map(|d| Some(d.as_str()?.to_string())));
        Ok(())
    }

    // What the page keeps for itself, so that filming begins where the rehearsal began.
    pub fn memory(&mut self) -> Result<Value, String> {
        self.ask("[{...localStorage}, {...sessionStorage}]")
    }

    pub fn remember(&mut self, memory: &Value) -> Result<(), String> {
        let script = format!("{memory}.forEach((m, i) => {{ const s = i ? sessionStorage : localStorage; s.clear(); for (const k in m) s.setItem(k, m[k]); }})");
        self.ask(&script).map(drop)
    }

    pub fn pixels(&self) -> (u32, u32) {
        let px = |v: f32| (v * self.sharp).round() as u32;
        (px(self.size[0]), px(self.size[1]))
    }

    pub(super) fn shoot(&mut self, how: Value) -> Result<Vec<u8>, String> {
        let said = self.tell("Page.captureScreenshot", how)?;
        let data = said["data"].as_str().unwrap_or_default();
        STANDARD.decode(data).map_err(|e| e.to_string())
    }

    pub(super) fn film(&mut self, moved: bool) -> Result<(), String> {
        if self.roll.is_none() {
            return Ok(());
        }
        self.since += 1;
        let picture = if moved || self.since >= LEAST {
            self.since = 0;
            let how = json!({"format": "jpeg", "quality": 95, "optimizeForSpeed": true});
            Some(self.shoot(how)?)
        } else {
            None
        };
        self.roll.as_mut().map_or(Ok(()), |r| r.push(picture))
    }

    pub(super) fn mouse(
        &mut self,
        [x, y]: [f32; 2],
        kind: &str,
        more: Value,
    ) -> Result<(), String> {
        self.touched = true;
        let mut how = json!({"type": kind, "x": x, "y": y});
        for (k, v) in more.as_object().into_iter().flatten() {
            how[k] = v.clone();
        }
        self.tell("Input.dispatchMouseEvent", how).map(drop)
    }

    pub(super) fn press(&mut self, keys: [Value; 2]) -> Result<(), String> {
        self.touched = true;
        // The line in the field stays lit while somebody types.
        self.now = 0.0;
        for k in keys {
            self.tell("Input.dispatchKeyEvent", k)?;
        }
        Ok(())
    }
}
