use super::Profile;
use std::{path::PathBuf, sync::OnceLock};
use windows_sys::Win32::System::LibraryLoader::*;
type Render = unsafe extern "system" fn(*const Profile, *const u32, *mut u32, usize) -> bool;
fn path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .with_file_name("YozakuraGlass.dll"),
    )
}
pub(super) fn installed() -> bool {
    renderer().is_some()
}
fn renderer() -> Option<Render> {
    static API: OnceLock<Option<Render>> = OnceLock::new();
    *API.get_or_init(|| unsafe {
        use std::os::windows::ffi::OsStrExt;
        let dll = path()?;
        use std::io::Read;
        // Reject truncated/non-PE files before invoking the Windows image loader.
        let mut header = [0u8; 64];
        std::fs::File::open(&dll)
            .ok()?
            .read_exact(&mut header)
            .ok()?;
        if &header[..2] != b"MZ" {
            return None;
        }
        let name: Vec<u16> = dll.as_os_str().encode_wide().chain([0]).collect();
        // Keep the module mapped until exit: workers may be rendering concurrently.
        use windows_sys::Win32::System::Diagnostics::Debug::{
            GetThreadErrorMode, SetThreadErrorMode, SEM_FAILCRITICALERRORS, SEM_NOOPENFILEERRORBOX,
        };
        let old = GetThreadErrorMode();
        if SetThreadErrorMode(
            old | SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX,
            std::ptr::null_mut(),
        ) == 0
        {
            return None;
        }
        let module = LoadLibraryExW(
            name.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        SetThreadErrorMode(old, std::ptr::null_mut());
        if module.is_null() {
            return None;
        }
        let Some(entry) = GetProcAddress(module, c"yozakura_refract_v1".as_ptr().cast()) else {
            windows_sys::Win32::Foundation::FreeLibrary(module);
            return None;
        };
        Some(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Render,
        >(entry))
    })
}
pub(super) fn refract(p: Profile, raw: &[u32]) -> Vec<u32> {
    let mut dst = vec![0; raw.len()];
    let ok =
        renderer().is_some_and(|f| unsafe { f(&p, raw.as_ptr(), dst.as_mut_ptr(), raw.len()) });
    if !ok {
        return Vec::new();
    }
    dst
}
