//! Optional launch at sign-in for the current Windows user.
use std::os::windows::ffi::OsStrExt;

const USER: isize = 0x80000001u32 as i32 as isize;
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "Prilo";
const REG_SZ: u32 = 1;
const FILE_NOT_FOUND: i32 = 2;

#[link(name = "advapi32")]
extern "system" {
    fn RegSetKeyValueW(key: isize, sub: *const u16, name: *const u16, kind: u32, data: *const u16, bytes: u32) -> i32;
    fn RegDeleteKeyValueW(key: isize, sub: *const u16, name: *const u16) -> i32;
}

pub fn options() -> Vec<(String, String)> {
    vec![
        ("Startup   ·   Launch at sign-in".into(), "pref:startup-on".into()),
        ("Startup   ·   Disable launch at sign-in".into(), "pref:startup-off".into()),
    ]
}

fn quoted(path: &std::path::Path) -> Vec<u16> {
    let mut command = vec![b'"' as u16];
    command.extend(path.as_os_str().encode_wide());
    command.extend([b'"' as u16, 0]);
    command
}

pub fn apply(value: &str) -> bool {
    let sub: Vec<_> = RUN.encode_utf16().chain(Some(0)).collect();
    let name: Vec<_> = NAME.encode_utf16().chain(Some(0)).collect();
    match value {
        "startup-on" => {
            let Ok(path) = std::env::current_exe() else { return false };
            let command = quoted(&path);
            // Windows Run commands are limited to 260 characters.
            if command.len() > 261 { return false; }
            unsafe {
                RegSetKeyValueW(USER, sub.as_ptr(), name.as_ptr(), REG_SZ,
                    command.as_ptr(), (command.len() * 2) as u32) == 0
            }
        }
        "startup-off" => {
            let status = unsafe { RegDeleteKeyValueW(USER, sub.as_ptr(), name.as_ptr()) };
            matches!(status, 0 | FILE_NOT_FOUND)
        }
        _ => false,
    }
}

#[test]
fn startup_command_quotes_spaces_and_unicode() {
    let path = std::path::Path::new(r"C:\Apps 你好\Prilo.exe");
    let command = quoted(path);
    assert_eq!(command.last(), Some(&0));
    assert_eq!(String::from_utf16_lossy(&command[..command.len()-1]), format!("\"{}\"", path.display()));
    assert!(!apply("unrelated"));
}
