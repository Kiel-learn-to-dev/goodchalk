//! Tiếng phấn, ghép từ bản thu viết phấn thật (Freesound 264944 của fattirewhitey, CC0).
//! Trong bản thu, cú gõ lúc phấn chạm bảng to hơn tiếng miết khoảng 26 dB và tắt trong chưa tới 10 ms:
//! tai nghe ra "cạch, cạch", tiếng miết chỉ lót rất khẽ bên dưới. App giữ đúng tỉ lệ đó.
use std::f32::consts::{PI, TAU};

/// mm trên bảng thật ứng với một đơn vị trang (một ô 55 đơn vị tương đương ô bảng 5 cm).
pub const MM: f32 = 50.0 / 55.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    /// loại đầu (0..5 như bút, 5 là khăn lau), lực, vị trí ngang 0..1, cỡ nét
    Touch(u8, f32, f32, f32),
    /// tốc độ mm/s, lực, vị trí ngang
    Move(f32, f32, f32),
    Lift,
    /// hình do công cụ dựng: phát một nét nhanh dài từng này mm
    Auto(u8, f32),
    /// âm lượng 0..1, kiểu tiếng (0 gần tai, 1 chỉ tiếng gõ, 2 lớp học)
    Set(f32, u8),
    Quit,
}

/// 37 cú gõ thật, xếp từ nhẹ tới mạnh, mỗi cú 50 ms; và 4,5 giây tiếng miết thật đã san đều âm lượng.
static GO: &[u8] = include_bytes!("../assets/go.pcm");
static MIET: &[u8] = include_bytes!("../assets/miet.pcm");
const LEN: usize = 2400;
const RATE: f32 = 48000.0;
#[inline] fn pcm(b: &[u8], i: usize) -> f32 { i16::from_le_bytes([b[i * 2], b[i * 2 + 1]]) as f32 / 32768.0 }
#[inline] fn read(b: &[u8], base: usize, len: usize, t: f32) -> f32 { let i = t as usize; if i + 1 >= len { return 0.0; } let f = t - i as f32; pcm(b, base + i) * (1.0 - f) + pcm(b, base + i + 1) * f }

/// Độ to cú gõ, độ to tiếng miết, độ sáng (Hz), cao độ.
struct Voice { tap: f32, rub: f32, lo: f32, pitch: f32 }
const VOICES: [Voice; 6] = [
    Voice { tap: 1.0, rub: 1.0, lo: 9000.0, pitch: 1.0 },    // phấn mịn
    Voice { tap: 1.1, rub: 1.5, lo: 14000.0, pitch: 0.94 },  // phấn thường
    Voice { tap: 0.3, rub: 0.5, lo: 2600.0, pitch: 1.1 },    // bút trơn
    Voice { tap: 1.1, rub: 1.3, lo: 9000.0, pitch: 0.88 },   // thư pháp
    Voice { tap: 0.2, rub: 0.6, lo: 1800.0, pitch: 0.95 },   // dạ quang
    Voice { tap: 0.12, rub: 3.2, lo: 1100.0, pitch: 0.7 },   // khăn lau
];

#[derive(Clone, Copy)]
struct Shot { base: usize, t: f32, step: f32, g: f32, pan: f32 }
pub struct Synth {
    fs: f32, rng: u32, kind: usize, down: bool, v: f32, vt: f32, p: f32, pt: f32, x: f32, xt: f32, idle: u32,
    shots: [Option<Shot>; 6], last: usize, rub: [f32; 2], fade: f32, lp: [f32; 2], k: f32, tick: u32, top: f32, low: f32, since: u32,
    room: Vec<f32>, at: usize, damp: [f32; 2], vol: f32, volt: f32, style: u8, auto: Option<(f32, f32, f32)>, pub quiet: u32,
}

impl Synth {
    pub fn new(fs: f32) -> Synth {
        Synth { fs, rng: 0x1234567, kind: 0, down: false, v: 0.0, vt: 0.0, p: 0.5, pt: 0.5, x: 0.5, xt: 0.5, idle: 0,
            shots: [None; 6], last: 0, rub: [100.0, 90000.0], fade: 0.0, lp: [0.0; 2], k: 0.5, tick: 0, top: 0.0, low: 1e9, since: 0,
            room: vec![0.0; (fs * 0.09) as usize * 2], at: 0, damp: [0.0; 2], vol: 0.5, volt: 0.5, style: 0, auto: None, quiet: 0 }
    }
    #[inline] fn rnd(&mut self) -> f32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng as f32 / 4294967296.0 }
    /// Một cú gõ thật. Nhấn mạnh thì lấy trong nhóm cú mạnh; không bao giờ lặp cú vừa phát.
    fn hit(&mut self, force: f32, g: f32) {
        let n = GO.len() / 2 / LEN; let mut i = ((force * 0.7 + self.rnd() * 0.45 - 0.05).clamp(0.0, 0.999) * n as f32) as usize; if i == self.last { i = (i + 1) % n; } self.last = i;
        let v = &VOICES[self.kind]; let (tap, pitch) = (v.tap, v.pitch); let j = 0.95 + 0.1 * self.rnd(); let g = g * tap * (0.55 + 0.5 * force) * (0.85 + 0.3 * self.rnd());
        let s = Shot { base: i * LEN, t: 0.0, step: RATE / self.fs * pitch * j, g, pan: (self.xt - 0.5) * 0.5 }; self.since = 0;
        let k = self.shots.iter().position(|q| q.is_none()).unwrap_or(0); self.shots[k] = Some(s);
    }
    pub fn cmd(&mut self, c: Cmd) {
        self.quiet = 0;
        match c {
            Cmd::Touch(k, p, x, _) => { self.kind = (k as usize).min(5); self.down = true; self.auto = None; self.pt = p; self.p = p; self.xt = x; self.x = x; self.vt = 0.0; self.idle = 0; self.top = 0.0; self.low = 1e9; self.hit(p, 1.0); }
            Cmd::Move(v, p, x) => {
                self.vt = self.vt * 0.35 + v.clamp(0.0, 2500.0) * 0.65; self.xt = x; self.idle = 0;
                // góc gãy: phấn khựng lại rồi bật sang hướng khác, nghe một tiếng gõ nhẹ
                let v = self.vt; self.top = (self.top * 0.97).max(v); if v < self.top * 0.35 { self.low = self.low.min(v); }
                if self.low < 1e8 && v > self.low * 2.0 + 60.0 { self.low = 1e9; self.top = v; if self.since as f32 > self.fs * 0.07 && self.down { self.hit(p * 0.5, 0.33); } }
                // đang viết mà ấn mạnh thêm
                if p - self.p > 0.22 && self.since as f32 > self.fs * 0.09 { self.hit(p * 0.7, 0.4); }
                self.pt = p;
            }
            Cmd::Lift => { self.down = false; self.vt = 0.0; }
            Cmd::Auto(k, mm) => { self.kind = (k as usize).min(5); self.pt = 0.5; let d = (mm / 1600.0).clamp(0.14, 0.7); self.auto = Some((0.0, d, (mm / d).min(900.0))); self.hit(0.6, 0.9); }
            Cmd::Set(v, s) => { self.volt = v; self.style = s.min(2); } Cmd::Quit => {}
        }
    }
    /// Một mẫu âm thanh trái, phải.
    pub fn next(&mut self) -> [f32; 2] {
        let fs = self.fs; let c = &VOICES[self.kind]; let (rub, lo, pitch) = (c.rub, c.lo, c.pitch); self.since = self.since.saturating_add(1);
        // đứng bút một chỗ thì im: không có tin di chuyển trong 28 ms là đã dừng
        self.idle += 1; if self.idle as f32 > fs * 0.028 && self.auto.is_none() { self.vt *= 1.0 - 90.0 / fs; }
        if let Some((t, d, v)) = &mut self.auto { *t += 1.0 / fs; self.vt = *v * (PI * (*t / *d).min(1.0)).sin(); if *t >= *d { self.auto = None; self.vt = 0.0; } }
        self.v += (self.vt - self.v) * (90.0 / fs); self.p += (self.pt - self.p) * (60.0 / fs); self.x += (self.xt - self.x) * (30.0 / fs); self.vol += (self.volt - self.vol) * (40.0 / fs);
        if self.tick == 0 { self.tick = 16; let fc = (lo * (0.35 + 0.65 * (self.v / 500.0).min(1.0))).min(fs * 0.45); self.k = 1.0 - (-TAU * fc / fs).exp(); } self.tick -= 1;
        let mut o = [0.0f32; 2];
        for q in &mut self.shots { if let Some(s) = q { let y = read(GO, s.base, LEN, s.t) * s.g; o[0] += y * (1.0 - s.pan); o[1] += y * (1.0 + s.pan); s.t += s.step; if s.t >= LEN as f32 { *q = None; } } }
        // tiếng miết: hai đầu đọc chạy trong bản thu, thỉnh thoảng nhảy chỗ nên không nghe ra vòng lặp
        let v = self.v; if v > 2.0 {
            let n = MIET.len() / 2; let step = RATE / fs * pitch * (0.88 + 0.24 * (v / 700.0).min(1.0));
            let (a, b) = (read(MIET, 0, n, self.rub[0]), read(MIET, 0, n, self.rub[1])); let w = self.fade; let y = a * (1.0 - w).sqrt() + b * w.sqrt();
            for r in &mut self.rub { *r += step; if *r >= n as f32 - 2.0 { *r = 0.0; } }
            self.fade += 1.0 / (fs * 0.35); if self.fade >= 1.0 { self.fade = 0.0; self.rub[0] = self.rub[1]; self.rub[1] = self.rnd() * (n as f32 - 4.0); }
            let g = [0.055, 0.02, 0.05][self.style as usize] * rub * (0.45 + 0.75 * self.p) * (v / 300.0).min(3.0).powf(0.7) * (v / 25.0).min(1.0);
            self.lp[0] += self.k * (y * g - self.lp[0]); self.lp[1] += self.k * (self.lp[0] - self.lp[1]);
            let pan = (self.x - 0.5) * 0.5; o[0] += self.lp[1] * (1.0 - pan); o[1] += self.lp[1] * (1.0 + pan);
        }
        // tiếng dội của phòng học
        let n = self.room.len() / 2; let wet = [0.10, 0.05, 0.42][self.style as usize]; let tap = |s: &Synth, ms: f32, ch: usize| { let d = ((ms * 0.001 * fs) as usize).clamp(1, n - 1); s.room[((s.at + n - d) % n) * 2 + ch] };
        let r = [tap(self, 13.3, 1) + 0.8 * tap(self, 29.9, 0) + 0.6 * tap(self, 47.7, 1), tap(self, 17.9, 0) + 0.8 * tap(self, 37.1, 1) + 0.6 * tap(self, 61.3, 0)];
        let kd = 1.0 - (-TAU * 2600.0 / fs).exp(); for ch in 0..2 { self.damp[ch] += kd * (r[ch] - self.damp[ch]); let q = self.at * 2 + ch; self.room[q] = o[ch] + self.damp[ch] * 0.33; o[ch] += self.damp[ch] * wet; }
        self.at = (self.at + 1) % n;
        for q in &mut o { *q = (*q * 0.75).tanh() * self.vol; }
        if o[0].abs() + o[1].abs() < 2e-5 { self.quiet = self.quiet.saturating_add(1); } else { self.quiet = 0; }
        o
    }
}

/// Vài nét viết giả lập để nghe thử và để kiểm thử: chạm, kéo có nhanh có chậm, nhấc.
pub fn demo(fs: f32, kind: u8, style: u8, secs: f32) -> Vec<[f32; 2]> {
    let mut s = Synth::new(fs); s.cmd(Cmd::Set(1.0, style)); let mut o = vec![]; let mut r = 7u32; let mut rnd = move || { r ^= r << 13; r ^= r >> 17; r ^= r << 5; r as f32 / 4294967296.0 };
    let mut x = 0.1; let step = 1.0 / 240.0;
    while (o.len() as f32) < secs * fs {
        // một nét chữ: 0,12 tới 0,45 giây
        let d = 0.12 + 0.33 * rnd() * rnd(); let top = 180.0 + 420.0 * rnd(); let p = 0.35 + 0.4 * rnd(); let turns = 1.0 + (rnd() * 2.5).floor(); s.cmd(Cmd::Touch(kind, p, x, 3.0)); let mut t = 0.0;
        while t < d { let u = t / d; let v = top * (PI * u).sin().max(0.0).powf(0.6) * (0.45 + 0.55 * (PI * u * turns).sin().abs()); s.cmd(Cmd::Move(v, p * (0.75 + 0.35 * (PI * u).sin()), x)); for _ in 0..(fs * step) as usize { o.push(s.next()); } t += step; }
        s.cmd(Cmd::Lift); let gap = if rnd() < 0.2 { 0.28 } else { 0.05 + 0.07 * rnd() }; for _ in 0..(fs * gap) as usize { o.push(s.next()); } x = (x + 0.02) % 0.9;
    }
    for _ in 0..(fs * 0.3) as usize { o.push(s.next()); } o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rms(v: &[[f32; 2]]) -> f32 { (v.iter().map(|q| q[0] * q[0] + q[1] * q[1]).sum::<f32>() / v.len() as f32 / 2.0).sqrt() }
    fn hold(kind: u8, v: f32, p: f32) -> (f32, f32) {
        let mut s = Synth::new(48000.0); s.cmd(Cmd::Touch(kind, p, 0.5, 3.0)); let mut o = vec![]; for _ in 0..120 { s.cmd(Cmd::Move(v, p, 0.5)); for _ in 0..200 { o.push(s.next()); } } let o = &o[12000..];
        // độ sáng: năng lượng của hiệu liên tiếp so với năng lượng tín hiệu
        let d: Vec<[f32; 2]> = o.windows(2).map(|w| [w[1][0] - w[0][0], w[1][1] - w[0][1]]).collect(); (rms(o), rms(&d) / rms(o))
    }
    #[test] fn faster_and_harder_is_louder_and_brighter() {
        let (a, ba) = hold(0, 100.0, 0.5); let (b, bb) = hold(0, 600.0, 0.5); assert!(b > a * 1.6, "{a} {b}"); assert!(bb > ba, "{ba} {bb}");
        let (c, _) = hold(0, 300.0, 0.2); let (d, _) = hold(0, 300.0, 0.9); assert!(d > c * 1.4);
    }
    #[test] fn taps_stand_far_above_the_rub() {
        let mut s = Synth::new(48000.0); s.cmd(Cmd::Touch(0, 0.5, 0.5, 3.0)); let tap = (0..480).map(|_| s.next()[0].abs()).fold(0.0, f32::max);
        for _ in 0..60 { s.cmd(Cmd::Move(300.0, 0.5, 0.5)); for _ in 0..200 { s.next(); } } let mut o = vec![]; for _ in 0..60 { s.cmd(Cmd::Move(300.0, 0.5, 0.5)); for _ in 0..200 { o.push(s.next()); } }
        assert!(tap > rms(&o) * 15.0, "gõ {tap}, miết {}", rms(&o));
    }
    #[test] fn silent_when_still_and_never_clips() {
        let mut s = Synth::new(48000.0); s.cmd(Cmd::Touch(0, 0.6, 0.5, 3.0)); for _ in 0..100 { s.cmd(Cmd::Move(500.0, 0.6, 0.5)); for _ in 0..200 { s.next(); } }
        let o: Vec<_> = (0..48000).map(|_| s.next()).collect(); assert!(rms(&o[24000..]) < 1e-4, "giữ bút yên vẫn còn tiếng {}", rms(&o[24000..])); assert!(s.quiet > 1000);
        for k in 0..6 { for st in 0..3 { let o = demo(48000.0, k, st, 2.0); assert!(o.iter().all(|q| q[0].is_finite() && q[0].abs() <= 1.0 && q[1].abs() <= 1.0)); } }
    }
}
