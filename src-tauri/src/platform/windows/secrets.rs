use crate::ports::secrets::{Secret, SecretPort};
use windows::core::{HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

// The Windows Credential Manager. Every entry is kept for this user on this computer.
pub struct Win32Secrets;

fn target(name: &str) -> HSTRING {
    HSTRING::from(format!("TCursor/{name}"))
}

impl SecretPort for Win32Secrets {
    fn get(&self, name: &str) -> Option<Secret> {
        let mut found: *mut CREDENTIALW = std::ptr::null_mut();
        unsafe {
            CredReadW(&target(name), CRED_TYPE_GENERIC, 0, &mut found).ok()?;
            let c = &*found;
            let secret = if c.CredentialBlob.is_null() {
                None
            } else {
                let len = c.CredentialBlobSize as usize;
                let bytes = std::slice::from_raw_parts(c.CredentialBlob, len);
                std::str::from_utf8(bytes).ok().and_then(Secret::new)
            };
            CredFree(found as *const _);
            secret
        }
    }

    fn put(&self, name: &str, secret: &Secret) -> Result<(), String> {
        let mut target: Vec<u16> = target(name).as_wide().to_vec();
        target.push(0);
        let mut bytes = secret.reveal().as_bytes().to_vec();
        let c = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_mut_ptr()),
            CredentialBlobSize: bytes.len() as u32,
            CredentialBlob: bytes.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        unsafe { CredWriteW(&c, 0) }.map_err(|_| "Windows did not keep the key.".to_string())
    }

    fn forget(&self, name: &str) -> Result<(), String> {
        match unsafe { CredDeleteW(PCWSTR(target(name).as_ptr()), CRED_TYPE_GENERIC, 0) } {
            Err(e) if e.code() != ERROR_NOT_FOUND.to_hresult() => {
                Err("Windows did not remove the key.".into())
            }
            _ => Ok(()),
        }
    }
}
