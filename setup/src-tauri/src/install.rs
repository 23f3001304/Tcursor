//! Install, update, repair and going back to this version: the same steps, over whatever is there.

use std::path::Path;
use std::time::Instant;

use crate::child;
use crate::found::{self, Found, Shared};
use crate::job::{failed, Stop};
use crate::log;
use crate::payload;
use crate::programs::{self, Patience};
use crate::progress::{self, Step, EXPECTED_BYTES};

/// Where a job reports its steps.
pub type Say<'a> = &'a dyn Fn(Step);

pub fn install(found: &Found, patience: &Patience, say: Say) -> Result<(), Stop> {
    say(Step::note("Preparing"));
    // Before the old one goes: a setup that cannot install must not remove either.
    let payload = payload::stage()?;
    let dest = found::destination(found);
    log::line(format!("found {found:?}, installing to {}", dest.display()));
    close(found, patience, say)?;
    if let Some(shared) = &found.shared {
        say(Step::note(format!("Removing version {}", shared.version)));
        remove_shared(shared)?;
    }
    clear(found, say);
    put(&payload, &dest, found.own.is_some(), say)?;
    let _ = std::fs::remove_file(payload);
    Ok(())
}

pub fn close(found: &Found, patience: &Patience, say: Say) -> Result<(), Stop> {
    let dir = found.own.as_ref().map(|o| o.dir.as_path());
    match programs::close_all(dir, patience, || say(Step::note("Waiting for TCursor to close"))) {
        true => Ok(()),
        false => Err(Stop::StillOpen),
    }
}

/// The old uninstaller takes away what the new version no longer has. `/UPDATE` makes it leave the
/// shortcuts alone. If it cannot, the new files still go over the old ones.
fn clear(found: &Found, say: Say) {
    let Some(own) = &found.own else { return };
    if !own.cleaner().is_file() {
        return log::line("the old version has no uninstaller, installing over it");
    }
    say(Step::note(format!("Removing version {}", own.version)));
    let _ = child::run(&own.cleaner(), &format!("/S /UPDATE _?={}", own.dir.display()), || ());
}

/// Windows asks for permission here, because this copy belongs to everyone on the computer.
pub fn remove_shared(shared: &Shared) -> Result<(), Stop> {
    let msiexec = found::system().join("msiexec.exe");
    match child::run(&msiexec, &format!("/x {} /passive /norestart", shared.code), || ())? {
        // 3010: done, with a restart to follow. 1605: it was gone already.
        0 | 3010 | 1605 => Ok(()),
        1602 => failed("TCursor is installed for everyone on this computer, and you kept that copy."),
        code => failed(format!("Windows could not remove the TCursor for everyone (code {code}).")),
    }
}

fn put(payload: &Path, dest: &Path, over: bool, say: Say) -> Result<(), Stop> {
    let started = Instant::now();
    let before = progress::dir_bytes(dest);
    let seen = || {
        let bytes = progress::dir_bytes(dest).saturating_sub(before);
        progress::step(bytes, EXPECTED_BYTES, true, started.elapsed().as_millis() as u64)
    };
    say(seen());
    // `/UPDATE` leaves the shortcuts as the person has them.
    let args = if over { "/S /UPDATE" } else { "/S" };
    let code = child::run(payload, args, || say(seen()))?;
    log::line(format!("{} bytes in {}", progress::dir_bytes(dest), dest.display()));
    if code != 0 {
        return failed(format!("The installer ended with code {code}."));
    }
    say(progress::step(0, EXPECTED_BYTES, false, 0));
    Ok(())
}
