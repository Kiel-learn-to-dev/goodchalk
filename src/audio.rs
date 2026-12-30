//! Đưa tiếng phấn ra loa bằng WASAPI, trên luồng riêng để không bao giờ làm chậm nét viết.
//! Không viết một lúc thì dừng hẳn luồng âm thanh.
use bangphan::sound::{Cmd, Synth};
use std::sync::mpsc::{channel, Receiver, Sender};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::*;

pub struct Sound { tx: Sender<Cmd>, wake: usize, th: Option<std::thread::JoinHandle<()>>, pub vol: u8, pub style: u8, pub on: bool }
/// Phần trăm trên thanh trượt ra độ lớn, cong một chút cho thuận tai.
fn lon(p: u8) -> f32 { (p.min(100) as f32 / 100.0).powf(1.5) }

impl Sound {
    pub fn new(on: bool, vol: u8, style: u8) -> Result<Sound> {
        let ev = unsafe { CreateEventW(None, false, false, None)? }; let wake = ev.0 as usize; let (tx, rx) = channel();
        let th = std::thread::Builder::new().name("tieng-phan".into()).stack_size(256 << 10).spawn(move || unsafe { body(rx, HANDLE(wake as _)) }).ok();
        let s = Sound { tx, wake, th, vol, style, on }; s.set(); Ok(s)
    }
    pub fn set(&self) { let _ = self.tx.send(Cmd::Set(lon(self.vol), self.style)); }
    pub fn send(&self, c: Cmd) { if self.on { let _ = self.tx.send(c); self.wake(); } }
    /// Bút vừa tới gần: bật sẵn luồng âm thanh để nét đầu không bị trễ tiếng.
    pub fn wake(&self) { if self.on { unsafe { let _ = SetEvent(HANDLE(self.wake as _)); } } }
}
impl Drop for Sound { fn drop(&mut self) { let _ = self.tx.send(Cmd::Quit); unsafe { let _ = SetEvent(HANDLE(self.wake as _)); } if let Some(t) = self.th.take() { let _ = t.join(); } unsafe { let _ = CloseHandle(HANDLE(self.wake as _)); } } }

unsafe fn body(rx: Receiver<Cmd>, wake: HANDLE) {
    let _ = CoInitializeEx(None, COINIT_MULTITHREADED); let mut task = 0; let _ = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task);
    let mut set = Cmd::Set(lon(75), 0);
    loop {
        // ngủ tới khi có việc; loa vừa rút hay đổi thì mở lại ở lần viết sau
        WaitForSingleObject(wake, INFINITE);
        match play(&rx, wake, &mut set) { Ok(true) => return, Ok(false) => {} Err(_) => { for c in rx.try_iter() { match c { Cmd::Quit => return, Cmd::Set(..) => set = c, _ => {} } } if WaitForSingleObject(wake, 1000) == WAIT_OBJECT_0 { let _ = SetEvent(wake); std::thread::sleep(std::time::Duration::from_millis(500)); } } }
    }
}

/// Trả về true khi app đóng. Lỗi khi thiết bị âm thanh biến mất.
unsafe fn play(rx: &Receiver<Cmd>, wake: HANDLE, set: &mut Cmd) -> Result<bool> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?; let dev = en.GetDefaultAudioEndpoint(eRender, eConsole)?; let id = dev.GetId()?.to_string().unwrap_or_default();
    let mut cl: IAudioClient = dev.Activate(CLSCTX_ALL, None)?; let f = cl.GetMixFormat()?; let (fs, ch, bits) = ((*f).nSamplesPerSec, (*f).nChannels as usize, (*f).wBitsPerSample);
    let ev = CreateEventW(None, false, false, None)?; struct Close(HANDLE); impl Drop for Close { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } } let _c = Close(ev);
    // Windows 10 trở lên cho nhịp ngắn hơn 10 ms nếu card âm thanh hỗ trợ
    let low = (|| -> Result<u32> { let c3: IAudioClient3 = cl.cast()?; let (mut d, mut u, mut mn, mut mx) = (0, 0, 0, 0); c3.GetSharedModeEnginePeriod(f, &mut d, &mut u, &mut mn, &mut mx)?; let q = mn.max(fs / 400).div_ceil(u.max(1)) * u.max(1); c3.InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, q, f, None)?; Ok(q) })();
    let r = if low.is_err() { cl = dev.Activate(CLSCTX_ALL, None)?; cl.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 200_000, 0, f, None) } else { Ok(()) };
    CoTaskMemFree(Some(f as _)); r?; cl.SetEventHandle(ev)?; let size = cl.GetBufferSize()?; let rc: IAudioRenderClient = cl.GetService()?;
    let mut s = Synth::new(fs as f32); s.cmd(*set); let fill = |n: u32, s: &mut Synth| -> Result<()> { if n == 0 { return Ok(()); }
        let p = rc.GetBuffer(n)?; for i in 0..n as usize { let q = s.next(); let q = if ch == 1 { [(q[0] + q[1]) * 0.5; 2] } else { q }; for c in 0..ch { let v = if c < 2 { q[c] } else { 0.0 }; if bits == 32 { *(p as *mut f32).add(i * ch + c) = v; } else { *(p as *mut i16).add(i * ch + c) = (v * 32767.0) as i16; } } } rc.ReleaseBuffer(n, 0) };
    if bits != 32 && bits != 16 { return Err(E_FAIL.into()); }
    // giữ hàng đợi ngắn: 10 ms nếu card cho phép, không thì 20 ms
    let target = size.min(low.map_or(fs / 50, |q| (q * 3).max(fs / 100))); cl.Start()?;
    loop {
        if WaitForSingleObject(ev, 2000) != WAIT_OBJECT_0 { return Err(E_FAIL.into()); }
        for c in rx.try_iter() { match c { Cmd::Quit => return Ok(true), Cmd::Set(..) => *set = c, _ => {} } s.cmd(c); }
        let pad = cl.GetCurrentPadding()?; fill(target.saturating_sub(pad), &mut s)?;
        // 15 giây không có tiếng thì tắt, lần sau mở lại (kể cả khi người dùng vừa đổi loa sang tai nghe)
        if s.quiet > fs * 15 { cl.Stop()?; ResetEvent(wake)?; return Ok(false); }
        if s.quiet > fs / 2 && s.quiet % fs < target && en.GetDefaultAudioEndpoint(eRender, eConsole).and_then(|d| d.GetId()).ok().and_then(|q| q.to_string().ok()).is_some_and(|q| q != id) { cl.Stop()?; SetEvent(wake)?; return Ok(false); }
    }
}
