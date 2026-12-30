//! Giả làm bảng vẽ ở chế độ chuột: mở app rồi quay ba vòng xoắn bằng SendInput, 250 điểm mỗi giây. Chỉ dùng khi kiểm thử.
#[cfg(windows)] fn main() { use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}; use std::{thread::sleep, time::{Duration, Instant}};
    let mut app = std::process::Command::new(std::env::args().nth(1).unwrap_or("BangPhan.exe".into())).spawn().unwrap(); sleep(Duration::from_secs(8));
    let (w, h) = unsafe { (GetSystemMetrics(SM_CXSCREEN) as f32, GetSystemMetrics(SM_CYSCREEN) as f32) };
    let gui = |x: f32, y: f32, f: MOUSE_EVENT_FLAGS| { let i = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: (x * 65536.0 / w) as i32 + 1, dy: (y * 65536.0 / h) as i32 + 1, mouseData: 0, dwFlags: f | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE, time: 0, dwExtraInfo: 0 } } }; unsafe { SendInput(&[i], std::mem::size_of::<INPUT>() as i32); } };
    for k in 0..3 { let c = [700.0 + 600.0 * k as f32, 750.0]; let p = |i: usize| { let t = i as f32 / 60.0; let (r, a) = (220.0 * (1.0 - t * 0.2), t * std::f32::consts::TAU); (c[0] + r * a.cos(), c[1] + r * a.sin()) };
        gui(p(0).0, p(0).1, MOUSE_EVENT_FLAGS(0)); sleep(Duration::from_millis(600)); gui(p(0).0, p(0).1, MOUSEEVENTF_LEFTDOWN); sleep(Duration::from_millis(60)); let t0 = Instant::now(); for i in 1..=120 { let (x, y) = p(i); gui(x, y, MOUSE_EVENT_FLAGS(0)); while t0.elapsed() < Duration::from_millis(4 * i as u64) { sleep(Duration::from_millis(1)); } } gui(p(120).0, p(120).1, MOUSEEVENTF_LEFTUP); sleep(Duration::from_millis(700)); }
    let _ = app.wait(); }
#[cfg(not(windows))] fn main() {}
