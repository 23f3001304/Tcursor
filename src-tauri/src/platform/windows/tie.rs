use std::os::windows::io::AsRawHandle;
use std::process::Child;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
    SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

// Ties a program to this one. INVARIANT: when the tie is dropped, or this program ends in whatever way,
// Windows ends the other one too, and everything that one started.
pub struct Tie(HANDLE);

// A handle belongs to the whole process, not to a thread.
unsafe impl Send for Tie {}

impl Tie {
    pub fn to(child: &Child) -> Option<Self> {
        unsafe {
            let tie = Self(CreateJobObjectW(None, None).ok()?);
            let mut how = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            how.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                tie.0,
                JobObjectExtendedLimitInformation,
                &how as *const _ as *const _,
                std::mem::size_of_val(&how) as u32,
            )
            .ok()?;
            AssignProcessToJobObject(tie.0, HANDLE(child.as_raw_handle())).ok()?;
            Some(tie)
        }
    }
}

impl Drop for Tie {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}
