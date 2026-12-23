use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use crate::core::error::KafheResult;
use crate::core::ports::Autostart;
use crate::i18n;

const REG_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const REG_VALUE: &str = "kafhe";

const HKEY_CURRENT_USER: usize = 0x80000001;
const KEY_READ: u32 = 0x00020019;
const KEY_WRITE: u32 = 0x00020006;
const REG_SZ: u32 = 1;
const ERROR_SUCCESS: u32 = 0;
const ERROR_FILE_NOT_FOUND: u32 = 2;

#[link(name = "advapi32", kind = "dylib")]
unsafe extern "system" {
    fn RegOpenKeyExW(
        hkey: usize,
        subkey: *const u16,
        ul_options: u32,
        sam_desired: u32,
        phk_result: *mut usize,
    ) -> u32;
    fn RegQueryValueExW(
        hkey: usize,
        value_name: *const u16,
        reserved: *mut u32,
        r#type: *mut u32,
        data: *mut u8,
        data_size: *mut u32,
    ) -> u32;
    fn RegSetValueExW(
        hkey: usize,
        value_name: *const u16,
        reserved: u32,
        r#type: u32,
        data: *const u8,
        data_size: u32,
    ) -> u32;
    fn RegDeleteValueW(hkey: usize, value_name: *const u16) -> u32;
    fn RegCloseKey(hkey: usize) -> u32;
}

/// Inicio automático en Windows mediante el registro del usuario (`HKCU\...\Run`).
pub struct DesktopAutostart {
    exec_path: String,
}

impl DesktopAutostart {
    pub fn new(exec_path: String) -> Self {
        Self { exec_path }
    }

    fn open_key(write: bool) -> KafheResult<usize> {
        let wide: Vec<u16> = OsStr::new(REG_KEY).encode_wide().chain(Some(0)).collect();
        let mut hkey: usize = 0;
        let desired = if write { KEY_WRITE } else { KEY_READ };
        let status =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide.as_ptr(), 0, desired, &mut hkey) };
        if status != ERROR_SUCCESS {
            return Err(crate::core::error::KafheError::AutostartPath);
        }
        Ok(hkey)
    }
}

impl Autostart for DesktopAutostart {
    fn is_enabled(&self) -> bool {
        match Self::open_key(false) {
            Ok(hkey) => {
                let wide: Vec<u16> = OsStr::new(REG_VALUE).encode_wide().chain(Some(0)).collect();
                let mut data = [0u8; 512];
                let mut data_size: u32 = data.len() as u32;
                let mut r#type: u32 = 0;
                let status = unsafe {
                    RegQueryValueExW(
                        hkey,
                        wide.as_ptr(),
                        std::ptr::null_mut(),
                        &mut r#type,
                        data.as_mut_ptr(),
                        &mut data_size,
                    )
                };
                unsafe { RegCloseKey(hkey) };
                status == ERROR_SUCCESS
            }
            Err(_) => false,
        }
    }

    fn toggle(&mut self) -> KafheResult<bool> {
        let hkey = Self::open_key(true)?;
        let wide: Vec<u16> = OsStr::new(REG_VALUE).encode_wide().chain(Some(0)).collect();

        if self.is_enabled() {
            let status = unsafe { RegDeleteValueW(hkey, wide.as_ptr()) };
            unsafe { RegCloseKey(hkey) };
            if status != ERROR_SUCCESS {
                return Err(crate::core::error::KafheError::AutostartPath);
            }
            return Ok(false);
        }

        let data = std::ffi::OsStr::new(&self.exec_path)
            .encode_wide()
            .collect::<Vec<u16>>();
        let data_size = (data.len() * std::mem::size_of::<u16>()) as u32;
        let status = unsafe {
            RegSetValueExW(
                hkey,
                wide.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr() as *const u8,
                data_size,
            )
        };
        unsafe { RegCloseKey(hkey) };
        if status != ERROR_SUCCESS {
            return Err(crate::core::error::KafheError::AutostartPath);
        }
        Ok(true)
    }
}

#[allow(dead_code)]
fn _ensure_i18n_used() {
    let _ = i18n::messages().err_registry_autostart;
    let _ = PathBuf::from("");
}
