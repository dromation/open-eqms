//! Keeping a password or a sign-in token on the disk so that only the same Windows account on
//! the same computer can read it back (the data protection of Windows, DPAPI). On other
//! systems nothing is kept: the call says so.

#[cfg(windows)]
mod system {
    use std::ffi::c_void;

    #[repr(C)]
    struct Blob {
        length: u32,
        data: *mut u8,
    }

    /// No window is ever shown by the protection.
    const NO_WINDOW: u32 = 1;

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            input: *const Blob,
            description: *const u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
        fn CryptUnprotectData(
            input: *const Blob,
            description: *mut *mut u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *const c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    pub fn apply(data: &[u8], protect: bool) -> Option<Vec<u8>> {
        let mut copy = data.to_vec();
        let input = Blob {
            length: u32::try_from(copy.len()).ok()?,
            data: copy.as_mut_ptr(),
        };
        let mut output = Blob {
            length: 0,
            data: std::ptr::null_mut(),
        };
        // SAFETY: `input` describes `copy`, which outlives the call and is only read; the
        // other pointers may be null as the functions document; `output` is filled by
        // Windows with memory that is copied and then released with LocalFree.
        unsafe {
            let done = if protect {
                CryptProtectData(
                    &input,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    NO_WINDOW,
                    &mut output,
                )
            } else {
                CryptUnprotectData(
                    &input,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    NO_WINDOW,
                    &mut output,
                )
            };
            if done == 0 || output.data.is_null() {
                return None;
            }
            let out = std::slice::from_raw_parts(output.data, output.length as usize).to_vec();
            LocalFree(output.data.cast());
            Some(out)
        }
    }
}

#[cfg(not(windows))]
mod system {
    pub fn apply(_: &[u8], _: bool) -> Option<Vec<u8>> {
        None
    }
}

/// A secret as it may be written into a file.
pub fn protect(secret: &str) -> Result<String, String> {
    let bytes = system::apply(secret.as_bytes(), true)
        .ok_or("a password can only be kept on Windows, for the account signed in")?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The secret a protected text holds.
pub fn reveal(kept: &str) -> Result<String, String> {
    let unreadable = || {
        "the kept password cannot be read here (another computer or account?): enter it again"
            .to_owned()
    };
    let bytes = (0..kept.len() / 2)
        .map(|at| {
            kept.get(at * 2..at * 2 + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(unreadable)?;
    let plain = system::apply(&bytes, false).ok_or_else(unreadable)?;
    String::from_utf8(plain).map_err(|_| unreadable())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn what_is_protected_is_not_readable_in_the_file_and_is_read_back() {
        let kept = protect("test-only-value ž").expect("protected");
        assert!(!kept.contains("test-only"));
        assert!(kept.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_eq!(reveal(&kept).unwrap(), "test-only-value ž");
        assert!(reveal("abcd").is_err());
        assert!(reveal("zz").is_err());
    }
}
