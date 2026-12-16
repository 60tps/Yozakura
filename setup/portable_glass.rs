//! Maintenance tool for the existing portable build only, never for MSI installations.
#![windows_subsystem = "windows"]
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
const MODULE: &[u8] = include_bytes!("../target/package/YozakuraGlass.dll");
#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(owner: usize, text: *const u16, title: *const u16, flags: u32) -> i32;
}
fn prompt(message: &str, flags: u32) -> i32 {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    unsafe {
        MessageBoxW(
            0,
            wide(message).as_ptr(),
            wide("Yozakura 2.0.1  ·  Liquid Glass").as_ptr(),
            flags,
        )
    }
}
fn change(dir: &Path, install: bool) -> io::Result<()> {
    let exe = dir.join("Yozakura-Rust.exe");
    if !exe.is_file()
        || fs::read(&exe)? != include_bytes!("../target/release/yozakura.exe")
    {
        return Err(io::Error::other(
            "This tool requires the portable Yozakura 2.0.1 build.",
        ));
    }
    let path = dir.join("YozakuraGlass.dll");
    if install {
        let tmp = dir.join(format!("glass-{}.tmp", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        let result = (|| {
            f.write_all(MODULE)?;
            f.sync_all()?;
            drop(f);
            use std::os::windows::ffi::OsStrExt;
            #[link(name = "kernel32")]
            extern "system" {
                fn MoveFileW(source: *const u16, dest: *const u16) -> i32;
            }
            let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
            if unsafe { MoveFileW(wide(&tmp).as_ptr(), wide(&path).as_ptr()) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        })();
        let _ = fs::remove_file(tmp);
        result
    } else if fs::read(&path)? == MODULE {
        fs::remove_file(path)
    } else {
        Err(io::Error::other(
            "The installed module belongs to another build. No changes were made.",
        ))
    }
}
fn main() {
    let Some(base) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let dir = Path::new(&base).join("Yozakura-Rust");
    let install = !dir.join("YozakuraGlass.dll").exists();
    let text = if install {
        "Install Liquid Glass for portable Yozakura?\n\nWhen enabled, it samples the local screen behind panels. Restart Yozakura to apply."
    } else {
        "Remove Liquid Glass from portable Yozakura?\n\nClose Yozakura first. Your settings will be kept. Run this tool again to reinstall."
    };
    if prompt(text, 0x124) != 6 {
        return;
    }
    match change(&dir, install) {
        Ok(()) => {
            prompt(
                if install {
                    "Installed. Restart Yozakura to use Liquid Glass."
                } else {
                    "Removed. Yozakura will use classic mode on the next launch."
                },
                64,
            );
        }
        Err(e) => {
            prompt(&e.to_string(), 16);
        }
    }
}
#[test]
fn round_trip() {
    let dir = std::env::temp_dir().join(format!("YozakuraTest-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let exe = dir.join("Yozakura-Rust.exe");
    fs::write(&exe, include_bytes!("../target/release/yozakura.exe")).unwrap();
    let mut altered=fs::read(&exe).unwrap();
    altered[0]^=1;
    fs::write(&exe,altered).unwrap();
    assert!(change(&dir,true).is_err());
    fs::write(&exe,include_bytes!("../target/release/yozakura.exe")).unwrap();
    change(&dir, true).unwrap();
    assert!(change(&dir, true).is_err());
    change(&dir, false).unwrap();
    let dll = dir.join("YozakuraGlass.dll");
    fs::write(&dll, b"unrelated").unwrap();
    assert!(change(&dir, false).is_err());
    assert_eq!(fs::read(&dll).unwrap(), b"unrelated");
    fs::remove_file(dll).unwrap();
    fs::remove_file(exe).unwrap();
    fs::remove_dir(dir).unwrap();
}
