//! App: who the app is – id, name and version from `app/config/app.toml` (checked and turned into Rust
//! constants by m3e-config). Every app has this part; m3e_use adds it by itself.

include!(concat!(env!("OUT_DIR"), "/app.rs"));

/// Static text for the bridge: pointer, length in `len`.
///
/// # Safety
/// `len` is valid.
unsafe fn static_str(text: &'static str, len: *mut usize) -> *const u8 {
    unsafe { *len = text.len() };
    text.as_ptr()
}

/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_app_id(len: *mut usize) -> *const u8 {
    unsafe { static_str(ID, len) }
}

/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_app_name(len: *mut usize) -> *const u8 {
    unsafe { static_str(NAME, len) }
}

/// # Safety
/// `len` is valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_app_version(len: *mut usize) -> *const u8 {
    unsafe { static_str(VERSION, len) }
}
