//! Gõ thử như bộ gõ tiếng Việt: gửi phím Unicode bằng SendInput. Chỉ dùng khi kiểm thử.
#[cfg(windows)] fn main() { use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let t = std::env::args().nth(1).unwrap_or_default();
    for c in t.encode_utf16() { for f in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] { let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: c, dwFlags: f, time: 0, dwExtraInfo: 0 } } }; unsafe { SendInput(&[i], std::mem::size_of::<INPUT>() as i32); } } std::thread::sleep(std::time::Duration::from_millis(15)); } }
#[cfg(not(windows))] fn main() {}
