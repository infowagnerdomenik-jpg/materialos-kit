//! App: who the app is – id, name and version from `config/app.toml` (checked by m3e-config, turned into
//! constants by the library's build script). Every app has this part; m3e_use adds it by itself.

// every key of the configuration file; a part uses the ones it needs
#[allow(dead_code)]
mod config {
    include!(concat!(env!("OUT_DIR"), "/config/app.rs"));
}

pub use config::{ID, NAME, VERSION};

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
