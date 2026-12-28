use super::kinds::{rolled_out, sort, words};
use super::pane::{owner, Pane, GONE};
use crate::platform::Platform;
use crate::ports::capture::TargetId;
use crate::ports::window::WindowPort;
use crate::shoot::page::thing::{Field, Form, Sort, Thing};
use crate::shoot::run::stage::View;
use std::sync::Arc;
use windows::core::Interface;
use windows::Win32::Foundation::{BOOL, HWND, POINT, RECT};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
use windows::Win32::UI::Accessibility::*;

const OWN: &str = "This is a window of TCursor itself. Choose another one.";
const NO_TREE: &str = "Windows does not tell what is in this window.";
const MOST: i32 = 3000;
const PATIENCE_MS: u32 = 5000;

// What Windows knows about the parts of a window, the same that it tells to screen readers.
pub struct Tree {
    pane: Pane,
    all: IUIAutomation,
    asked: IUIAutomationCacheRequest,
    known: Vec<IUIAutomationElement>,
    // The window asks for a password somewhere, so everything in it belongs to signing in.
    secret: bool,
}

impl Tree {
    // INVARIANT: never a window of TCursor, where the person answers what an AI may do.
    pub fn of(target: TargetId, platform: Arc<Platform>) -> Result<Self, String> {
        let TargetId::Window(at) = target else {
            return Err(GONE.into());
        };
        let window = HWND(at as *mut _);
        match owner(window) {
            0 => Err(GONE.into()),
            pid if pid == std::process::id() => Err(OWN.into()),
            pid => Self::read(window, pid, platform),
        }
    }

    fn read(window: HWND, pid: u32, platform: Arc<Platform>) -> Result<Self, String> {
        let made = || unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let all: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
            if let Ok(a) = all.cast::<IUIAutomation2>() {
                a.SetAutoSetFocus(false)?;
                a.SetConnectionTimeout(PATIENCE_MS)?;
                a.SetTransactionTimeout(PATIENCE_MS)?;
            }
            let asked = all.CreateCacheRequest()?;
            for p in [
                UIA_NamePropertyId,
                UIA_ControlTypePropertyId,
                UIA_BoundingRectanglePropertyId,
                UIA_IsEnabledPropertyId,
                UIA_IsOffscreenPropertyId,
                UIA_IsPasswordPropertyId,
                UIA_AutomationIdPropertyId,
                UIA_HelpTextPropertyId,
                UIA_ProcessIdPropertyId,
                UIA_ValueValuePropertyId,
            ] {
                asked.AddProperty(p)?;
            }
            asked.AddPattern(UIA_ValuePatternId)?;
            windows::core::Result::Ok((all, asked))
        };
        let (all, asked) = made().map_err(|e| format!("{NO_TREE} {}", e.message()))?;
        Ok(Self {
            pane: Pane {
                window,
                pid,
                platform,
            },
            all,
            asked,
            known: Vec::new(),
            secret: false,
        })
    }

    pub fn window(&self) -> HWND {
        self.pane.window
    }

    // The same part keeps its number.
    fn number(&mut self, e: &IUIAutomationElement) -> u32 {
        let box_of = |e: &IUIAutomationElement| unsafe { e.CachedBoundingRectangle() }.ok();
        let at = box_of(e);
        let same = |k: &IUIAutomationElement| {
            box_of(k) == at && unsafe { self.all.CompareElements(k, e) }.is_ok_and(|b| b.as_bool())
        };
        let nth = self.known.iter().position(same).unwrap_or_else(|| {
            self.known.push(e.clone());
            self.known.len() - 1
        });
        self.known[nth] = e.clone();
        nth as u32
    }

    fn thing(&mut self, e: &IUIAutomationElement) -> Option<Thing> {
        let (kind, r) = unsafe {
            (
                e.CachedControlType().ok()?,
                e.CachedBoundingRectangle().ok()?,
            )
        };
        let sort = sort(kind)?;
        let RECT {
            left,
            top,
            right,
            bottom,
        } = r;
        if right <= left || bottom <= top {
            return None;
        }
        let name = words(unsafe { e.CachedName() });
        let field = (sort == Sort::Field).then(|| unsafe {
            let secret = e.CachedIsPassword().is_ok_and(|b| b.as_bool());
            let value = e.GetCachedPattern(UIA_ValuePatternId);
            let value = value.and_then(|p| p.cast::<IUIAutomationValuePattern>());
            Field {
                sort: if secret { "password" } else { "text" }.into(),
                auto: String::new(),
                called: format!(
                    "{name} {} {}",
                    words(e.CachedAutomationId()),
                    words(e.CachedHelpText())
                ),
                holds: match (secret, value) {
                    (false, Ok(v)) => words(v.CachedValue()),
                    _ => String::new(),
                },
            }
        });
        self.secret |= field.as_ref().is_some_and(|f| f.sort == "password");
        Some(Thing {
            id: self.number(e),
            name,
            sort,
            at: [left, top, right - left, bottom - top].map(|v| v as f32),
            form: self.secret.then(|| Form {
                secret: true,
                ..Form::default()
            }),
            sends: self.secret && sort == Sort::Button,
            field,
            ..Thing::default()
        })
    }

    // What lies there, from the inside out, as far as this program goes.
    fn stack(&self, [x, y]: [f32; 2]) -> Vec<IUIAutomationElement> {
        let mut out = Vec::new();
        let at = POINT {
            x: x as i32,
            y: y as i32,
        };
        let mut e = unsafe { self.all.ElementFromPointBuildCache(at, &self.asked) };
        let walk = unsafe { self.all.ControlViewWalker() };
        while let (Ok(one), true) = (&e, out.len() < 24) {
            if unsafe { one.CachedProcessId() }.unwrap_or(0) as u32 != self.pane.pid {
                break;
            }
            out.push(one.clone());
            e = match &walk {
                Ok(w) => unsafe { w.GetParentElementBuildCache(one, &self.asked) },
                Err(_) => break,
            };
        }
        out
    }
}

impl WindowPort for Tree {
    fn bounds(&mut self) -> Result<[f32; 4], String> {
        self.pane.bounds()
    }

    fn program(&mut self) -> String {
        self.pane.program()
    }

    fn title(&mut self) -> String {
        self.pane.title()
    }

    fn front(&mut self) -> bool {
        self.pane.front()
    }

    fn ours(&mut self, at: [f32; 2]) -> bool {
        self.pane.ours(at)
    }

    fn picture(&mut self, part: Option<[f32; 4]>) -> Result<View, String> {
        self.pane.picture(part)
    }

    fn parts(&mut self) -> Result<Vec<Thing>, String> {
        let all = unsafe {
            let own = self.all.ElementFromHandle(self.pane.window);
            let every = self.all.ControlViewCondition();
            own.and_then(|o| o.FindAllBuildCache(TreeScope_Descendants, &every?, &self.asked))
        };
        let all = all.map_err(|e| format!("{NO_TREE} {}", e.message()))?;
        let n = unsafe { all.Length() }.unwrap_or(0).min(MOST);
        let all: Vec<_> = (0..n)
            .filter_map(|i| unsafe { all.GetElement(i) }.ok())
            .collect();
        let is = |b: windows::core::Result<BOOL>| b.is_ok_and(|b| b.as_bool());
        self.secret |= all.iter().any(|e| is(unsafe { e.CachedIsPassword() }));
        let place = self.pane.bounds()?;
        let mut out = Vec::new();
        for e in all.iter().filter(|e| is(unsafe { e.CachedIsEnabled() })) {
            let hidden = is(unsafe { e.CachedIsOffscreen() });
            let t = self.thing(e);
            out.extend(t.filter(|t| !hidden || rolled_out(t.at, place)));
        }
        Ok(out)
    }

    fn at(&mut self, at: [f32; 2]) -> Result<Option<Thing>, String> {
        let stack = self.stack(at);
        let all: Vec<Thing> = stack.iter().filter_map(|e| self.thing(e)).collect();
        // The words on a button are the button.
        let usable = all.iter().take(5).position(Thing::usable);
        Ok(usable
            .or((!all.is_empty()).then_some(0))
            .map(|i| all[i].clone()))
    }

    fn again(&mut self, id: u32) -> Result<Option<Thing>, String> {
        let Some(e) = self.known.get(id as usize) else {
            return Ok(None);
        };
        let Ok(now) = (unsafe { e.BuildUpdatedCache(&self.asked) }) else {
            return Ok(None);
        };
        self.known[id as usize] = now.clone();
        Ok(self.thing(&now))
    }

    fn holds(&mut self, id: u32, at: [f32; 2]) -> Result<bool, String> {
        let Some(e) = self.known.get(id as usize) else {
            return Ok(false);
        };
        let same = |o: &IUIAutomationElement| {
            unsafe { self.all.CompareElements(e, o) }.is_ok_and(|b| b.as_bool())
        };
        Ok(self.stack(at).iter().any(same))
    }

    fn focus(&mut self) -> Result<Option<Thing>, String> {
        let Ok(e) = (unsafe { self.all.GetFocusedElementBuildCache(&self.asked) }) else {
            return Ok(None);
        };
        if unsafe { e.CachedProcessId() }.unwrap_or(0) as u32 != self.pane.pid {
            return Ok(None);
        }
        Ok(self.thing(&e))
    }
}

#[cfg(test)]
#[path = "tree_tests.rs"]
mod tests;
