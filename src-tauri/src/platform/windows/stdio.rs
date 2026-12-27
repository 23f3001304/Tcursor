use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
use windows::Win32::Foundation::{SetHandleInformation, HANDLE, HANDLE_FLAGS, HANDLE_FLAG_INHERIT};
use windows::Win32::System::Console::{
    GetStdHandle, SetStdHandle, STD_ERROR_HANDLE, STD_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
};

fn take(which: STD_HANDLE) -> io::Result<File> {
    let handle = unsafe { GetStdHandle(which) }?;
    if handle.is_invalid() || handle.0.is_null() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "no pipe"));
    }
    Ok(unsafe { File::from_raw_handle(handle.0) })
}

// INVARIANT: the two pipes carry a protocol. After this nothing else can reach them: a stray
// `println!` goes where errors go, a child process reads nothing, and no child inherits them.
pub fn own() -> io::Result<(File, File)> {
    let (input, output) = (take(STD_INPUT_HANDLE)?, take(STD_OUTPUT_HANDLE)?);
    let nothing = OpenOptions::new().read(true).open("NUL")?.into_raw_handle();
    unsafe {
        for pipe in [&input, &output] {
            let pipe = HANDLE(pipe.as_raw_handle());
            SetHandleInformation(pipe, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0))?;
        }
        SetStdHandle(STD_INPUT_HANDLE, HANDLE(nothing))?;
        SetStdHandle(STD_OUTPUT_HANDLE, GetStdHandle(STD_ERROR_HANDLE)?)?;
    }
    Ok((input, output))
}
