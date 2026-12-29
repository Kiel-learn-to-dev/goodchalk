//! Tiếng phấn, tổng hợp theo cơ chế thật chứ không phát lại bản ghi: đầu phấn chạm bảng (tiếng gõ),
//! rồi va liên tiếp vào các hạt nhám trên mặt bảng. Số lần va theo quãng đường, nên viết nhanh hay chậm,
//! mạnh hay nhẹ đều nghe khác, và không bao giờ lặp lại.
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
    /// âm lượng 0..1, kiểu tiếng (0 êm, 1 giòn, 2 lớp học)
    Set(f32, u8),
    Quit,
}

struct Voice { dens: f32, grit: f32, hiss: f32, lo: f32, up: f32, stick: f32, board: f32, tap: f32 }
const VOICES: [Voice; 6] = [
    Voice { dens: 2.6, grit: 0.75, hiss: 0.85, lo: 4200.0, up: 12.0, stick: 1.0, board: 1.0, tap: 1.0 },   // phấn mịn
    Voice { dens: 1.5, grit: 1.25, hiss: 1.0, lo: 3600.0, up: 14.0, stick: 1.1, board: 1.1, tap: 1.05 },   // phấn thường
    Voice { dens: 4.0, grit: 0.3, hiss: 1.7, lo: 1300.0, up: 7.0, stick: 0.25, board: 0.5, tap: 0.45 },   // bút trơn
    Voice { dens: 2.0, grit: 0.9, hiss: 1.05, lo: 3400.0, up: 11.0, stick: 0.9, board: 1.2, tap: 1.1 },    // thư pháp
    Voice { dens: 4.0, grit: 0.2, hiss: 2.2, lo: 1000.0, up: 5.0, stick: 0.12, board: 0.45, tap: 0.35 },  // dạ quang
    Voice { dens: 3.0, grit: 0.1, hiss: 5.0, lo: 650.0, up: 2.2, stick: 0.0, board: 0.8, tap: 0.3 },     // khăn lau
];

/// Một dao động tắt dần: thân viên phấn (ngắn, cao) hoặc mặt bảng (dài hơn, trầm).
#[derive(Clone, Copy)]
struct Mode { a: f32, b: f32, g: f32, y1: f32, y2: f32, l: f32, r: f32 }
impl Mode {
    fn new(fs: f32, f: f32, ms: f32, g: f32, pan: f32) -> Mode { let r = (-1.0 / (fs * ms * 0.001)).exp(); let w = TAU * f / fs; Mode { a: 2.0 * r * w.cos(), b: -r * r, g: g * w.sin(), y1: 0.0, y2: 0.0, l: 1.0 - pan, r: 1.0 + pan } }
    #[inline] fn run(&mut self, x: f32) -> f32 { let y = self.a * self.y1 + self.b * self.y2 + self.g * x + 1e-20; self.y2 = self.y1; self.y1 = y; y }
}

pub struct Synth {
    fs: f32, rng: u32, kind: usize, down: bool, v: f32, vt: f32, p: f32, pt: f32, x: f32, xt: f32, size: f32, idle: u32, dist: f32, up: f32,
    stick: [Mode; 4], board: [Mode; 6], lp: [[f32; 2]; 2], hp: [[f32; 2]; 2], k: f32, tick: u32, rough: f32, burst: f32,
    room: Vec<f32>, at: usize, damp: [f32; 2], vol: f32, volt: f32, style: u8, auto: Option<(f32, f32, f32)>, pub quiet: u32,
}

fn noise1(x: f32, seed: u32) -> f32 {
    let h = |i: i64| { let mut z = (i as u32).wrapping_mul(0x9E3779B1) ^ seed; z ^= z >> 15; z = z.wrapping_mul(0x85EBCA6B); z ^= z >> 13; z as f32 / u32::MAX as f32 * 2.0 - 1.0 };
    let i = x.floor(); let f = x - i; let s = f * f * (3.0 - 2.0 * f); h(i as i64) * (1.0 - s) + h(i as i64 + 1) * s
}

impl Synth {
    pub fn new(fs: f32) -> Synth {
        let m = |f, ms, g, p| Mode::new(fs, f, ms, g, p);
        Synth { fs, rng: 0x1234567, kind: 0, down: false, v: 0.0, vt: 0.0, p: 0.5, pt: 0.5, x: 0.5, xt: 0.5, size: 1.0, idle: 0, dist: 0.0, up: 0.0,
            // viên phấn kẹp trong tay: vài âm cao tắt rất nhanh nên nghe "tách" chứ không ngân
            stick: [m(1350.0, 0.8, 0.35, -0.05), m(2450.0, 0.5, 0.6, 0.08), m(4700.0, 0.30, 0.75, -0.1), m(7900.0, 0.2, 0.7, 0.1)],
            // mặt bảng gắn tường: trầm, ấm
            board: [m(118.0, 34.0, 0.55, 0.0), m(196.0, 30.0, 0.6, -0.12), m(287.0, 24.0, 0.5, 0.15), m(431.0, 17.0, 0.4, -0.2), m(668.0, 11.0, 0.3, 0.2), m(1010.0, 7.0, 0.2, -0.15)],
            lp: [[0.0; 2]; 2], hp: [[0.0; 2]; 2], k: 0.1, tick: 0, rough: 1.0, burst: 0.0,
            room: vec![0.0; (fs * 0.09) as usize * 2], at: 0, damp: [0.0; 2], vol: 0.5, volt: 0.5, style: 0, auto: None, quiet: 0 }
    }
    #[inline] fn rnd(&mut self) -> f32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng as f32 / 4294967296.0 }
    #[inline] fn bi(&mut self) -> f32 { self.rnd() * 2.0 - 1.0 }
    fn hit(&mut self, k: f32) {
        let v = &VOICES[self.kind]; let crisp = [0.75, 1.15, 1.0][self.style as usize]; let (s, b) = (k * v.tap * v.stick * 2.2 * crisp, k * v.tap * v.board * 0.55);
        let j = 0.85 + 0.3 * self.rnd(); for m in &mut self.stick { m.y1 += s * j * m.g; } for m in &mut self.board { m.y1 += b * m.g * 0.55; } self.burst = self.burst.max(k * v.tap);
    }
    pub fn cmd(&mut self, c: Cmd) {
        self.quiet = 0;
        match c {
            Cmd::Touch(k, p, x, s) => { self.kind = (k as usize).min(5); self.down = true; self.auto = None; self.pt = p; self.p = p; self.xt = x; self.x = x; self.vt = 0.0; self.idle = 0; self.size = (s / 3.0).clamp(0.6, 2.5).powf(0.3); let j = 0.85 + 0.3 * self.rnd(); self.hit((0.35 + 0.65 * p) * j * 0.42); }
            Cmd::Move(v, p, x) => { self.vt = self.vt * 0.35 + v.clamp(0.0, 2500.0) * 0.65; self.pt = p; self.xt = x; self.idle = 0; }
            Cmd::Lift => { if self.down { let k = 0.05 + 0.05 * self.p; self.hit(k); } self.down = false; self.vt = 0.0; }
            Cmd::Auto(k, mm) => { self.kind = (k as usize).min(5); self.pt = 0.5; self.size = 1.0; let d = (mm / 1600.0).clamp(0.14, 0.7); self.auto = Some((0.0, d, (mm / d).min(1500.0))); self.hit(0.25); }
            Cmd::Set(v, s) => { self.volt = v; self.style = s.min(2); } Cmd::Quit => {}
        }
    }
    /// Một mẫu âm thanh trái, phải.
    pub fn next(&mut self) -> [f32; 2] {
        let fs = self.fs; let c = &VOICES[self.kind]; let (dens, grit, hiss, lo, upf, vs, vb) = (c.dens, c.grit, c.hiss, c.lo, c.up, c.stick, c.board);
        // đứng bút một chỗ thì im: không có tin di chuyển trong 28 ms là đã dừng
        self.idle += 1; if self.idle as f32 > fs * 0.028 && self.auto.is_none() { self.vt *= 1.0 - 90.0 / fs; }
        if let Some((t, d, v)) = &mut self.auto { *t += 1.0 / fs; self.vt = *v * 0.9 * (PI * (*t / *d).min(1.0)).sin(); if *t >= *d { self.auto = None; self.vt = 0.0; } }
        self.v += (self.vt - self.v) * (110.0 / fs); self.p += (self.pt - self.p) * (90.0 / fs); self.x += (self.xt - self.x) * (30.0 / fs); self.vol += (self.volt - self.vol) * (40.0 / fs);
        if self.tick == 0 {
            self.tick = 16; self.dist = (self.dist + self.v * 16.0 / fs) % 1e5;
            // mặt bảng chỗ mịn chỗ nhám, đi theo quãng đường
            self.rough = (0.78 + 0.34 * noise1(self.dist / 7.0, 11) + 0.30 * noise1(self.dist / 1.7, 71)).max(0.12);
            let tone = [0.62, 1.15, 0.8][self.style as usize]; let fc = ((lo + upf * self.v) * tone).min(12000.0).min(fs * 0.4); self.k = 1.0 - (-TAU * fc / fs).exp(); self.up = fc;
        }
        self.tick -= 1;
        let v = self.v; let amp = if v < 1.0 { 0.0 } else { (0.25 + 0.95 * self.p).powf(0.9) * (v / 260.0).min(4.0).powf(0.62) * self.size };
        // các hạt nhám: ngẫu nhiên theo quãng đường, to nhỏ khác nhau
        let mut e = 0.0; if amp > 0.0 && self.rnd() < dens * v / fs { let g = self.rnd() + self.rnd() + self.rnd() - 1.5; e = amp * self.rough * (g * 0.95).exp() * 0.85 * if self.rnd() < 0.5 { -1.0 } else { 1.0 }; }
        let crisp = [0.6, 1.25, 1.0][self.style as usize]; let e = e * grit * crisp;
        self.burst *= 1.0 - 260.0 / fs; let b = self.burst * 0.5; let na = amp * self.rough * hiss * 0.7 + b * hiss;
        let (n0, n1, n2) = (self.bi(), self.bi(), self.bi()); let nz = [n0 * 0.8 + n1 * 0.45, n0 * 0.8 + n2 * 0.45];
        let mut o = [0.0f32; 2];
        for ch in 0..2 { let l = &mut self.lp[ch]; l[0] += self.k * (nz[ch] * na + e * 0.8 - l[0]); l[1] += self.k * (l[0] - l[1]); let h = &mut self.hp[ch]; let kh = TAU * 600.0 / fs; h[0] += kh * (l[1] - h[0]); o[ch] = l[1] - h[0]; }
        let sx = e * vs * 0.8; for m in &mut self.stick { let y = m.run(sx); o[0] += y * m.l; o[1] += y * m.r; }
        let bx = (e * 0.012 + n0 * na * 0.006) * vb; for m in &mut self.board { let y = m.run(bx); o[0] += y * m.l; o[1] += y * m.r; }
        // nghiêng nhẹ theo chỗ viết trên bảng
        let pan = (self.x - 0.5) * 0.5; o[0] *= 1.0 - pan; o[1] *= 1.0 + pan;
        // vài tiếng dội sớm của phòng học, rất khẽ
        let n = self.room.len() / 2; let wet = [0.10, 0.10, 0.30][self.style as usize]; let tap = |s: &Synth, ms: f32, ch: usize| { let d = ((ms * 0.001 * fs) as usize).clamp(1, n - 1); s.room[((s.at + n - d) % n) * 2 + ch] };
        let r = [tap(self, 9.3, 1) + 0.8 * tap(self, 17.9, 0) + 0.6 * tap(self, 31.7, 1), tap(self, 11.9, 0) + 0.8 * tap(self, 21.1, 1) + 0.6 * tap(self, 37.3, 0)];
        let kd = 1.0 - (-TAU * 3200.0 / fs).exp(); for ch in 0..2 { self.damp[ch] += kd * (r[ch] - self.damp[ch]); let q = self.at * 2 + ch; self.room[q] = o[ch] + self.damp[ch] * 0.22; o[ch] += self.damp[ch] * wet; }
        self.at = (self.at + 1) % n;
        for q in &mut o { *q = (*q * 1.1).tanh() * self.vol * 0.9; }
        if o[0].abs() + o[1].abs() < 2e-5 { self.quiet = self.quiet.saturating_add(1); } else { self.quiet = 0; }
        o
    }
}

/// Vài nét viết giả lập để nghe thử và để kiểm thử: chạm, kéo có nhanh có chậm, nhấc.
pub fn demo(fs: f32, kind: u8, style: u8, secs: f32) -> Vec<[f32; 2]> {
    let mut s = Synth::new(fs); s.cmd(Cmd::Set(0.5, style)); let mut o = vec![]; let mut r = 7u32; let mut rnd = move || { r ^= r << 13; r ^= r >> 17; r ^= r << 5; r as f32 / 4294967296.0 };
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
    #[test] fn silent_when_still_and_never_clips() {
        let mut s = Synth::new(48000.0); s.cmd(Cmd::Touch(0, 0.6, 0.5, 3.0)); for _ in 0..100 { s.cmd(Cmd::Move(500.0, 0.6, 0.5)); for _ in 0..200 { s.next(); } }
        let o: Vec<_> = (0..48000).map(|_| s.next()).collect(); assert!(rms(&o[24000..]) < 1e-4, "giữ bút yên vẫn còn tiếng {}", rms(&o[24000..])); assert!(s.quiet > 1000);
        for k in 0..6 { for st in 0..3 { let o = demo(48000.0, k, st, 2.0); assert!(o.iter().all(|q| q[0].is_finite() && q[0].abs() < 0.95 && q[1].abs() < 0.95)); } }
    }
}
