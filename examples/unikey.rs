//! Gõ thử như bộ gõ tiếng Việt: mở app rồi chờ tệp uk.txt, có tệp thì gửi từng phím Unicode bằng SendInput. Chỉ dùng khi kiểm thử.
#[cfg(windows)] fn main() { use windows::Win32::UI::Input::KeyboardAndMouse::*; use std::{thread::sleep, time::Duration};
    let mut app = std::process::Command::new("BangPhan.exe").args(std::env::args().skip(1)).spawn().unwrap();
    while app.try_wait().unwrap().is_none() { sleep(Duration::from_millis(100)); let Ok(t) = std::fs::read_to_string("uk.txt") else { continue }; if !t.ends_with('\0') { continue; }
        for c in t.trim_end_matches('\0').encode_utf16() { for up in [false, true] { let (vk, scan, f) = if c == 10 { (VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)) } else { (VIRTUAL_KEY(0), c, KEYEVENTF_UNICODE) };
            let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: if up { f | KEYEVENTF_KEYUP } else { f }, time: 0, dwExtraInfo: 0 } } }; unsafe { SendInput(&[i], std::mem::size_of::<INPUT>() as i32); } } sleep(Duration::from_millis(15)); }
        let _ = std::fs::remove_file("uk.txt"); } }
#[cfg(not(windows))] fn main() {}
