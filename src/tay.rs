//! Làm mịn nét viết tay. Bút báo tọa độ theo từng điểm ảnh và rung nhẹ, viết chậm thì mép nét thành bậc thang.
//! Lấy mẫu đều theo quãng đường rồi lấy trung bình hai phía: hết bậc mà nét không trễ sau đầu bút.
//! Chỗ gập góc được giữ nguyên, cái móc nhỏ lúc đặt và nhấc bút thì bỏ.
use crate::{Builder, Feel, Pt, Seg};

/// Khoảng cách mẫu, độ rộng làm mịn đường đi, độ rộng làm mịn lực nhấn, tầm dò góc; tính bằng điểm ảnh.
const BUOC: f32 = 1.5; const MIN: f32 = 4.6; const LUC: f32 = 13.0; const GOC: f32 = 7.5; const MOC: f32 = 7.0;

pub struct Tay { b: Builder, h: f32, raw: Pt, /// mẫu đều, quãng còn thiếu tới mẫu kế, chỗ gập góc
    q: Vec<Pt>, du: f32, goc: Vec<usize>, /// đã xét góc tới đâu, đã chốt tới đâu, bỏ mấy mẫu đầu
    xet: usize, xong: usize, dau: Option<usize> }

fn huong(a: Pt, b: Pt, c: Pt) -> f32 { let (u, v) = ((b.x - a.x, b.y - a.y), (c.x - b.x, c.y - b.y)); (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1).abs() }
fn mau(px: f32) -> usize { (px / BUOC).round() as usize }

impl Tay {
    /// `px`: một điểm ảnh màn hình dài mấy đơn vị bảng.
    pub fn new(base: f32, feel: Feel, dash: u8, px: f32, p: Pt) -> Tay { Tay { b: Builder::new(base, feel, p).dashed(dash), h: BUOC * px, raw: p, q: vec![p], du: BUOC * px, goc: vec![], xet: 0, xong: 0, dau: None } }
    pub fn push(&mut self, p: Pt, out: &mut Vec<Seg>) {
        let (dx, dy) = (p.x - self.raw.x, p.y - self.raw.y); let l = dx.hypot(dy); if !l.is_finite() { return; } if l < 1e-4 { self.raw.p = self.raw.p.max(p.p); return; }
        let a = self.raw; let mut s = self.du; while s <= l { let t = s / l; self.q.push(Pt { x: a.x + dx * t, y: a.y + dy * t, p: a.p + (p.p - a.p) * t }); s += self.h; } self.du = s - l; self.raw = p;
        let n = self.q.len(); let w = mau(GOC); while self.xet + 2 * w < n { self.xet_goc(self.xet, n); self.xet += 1; }
        // phần cuối còn đổi theo điểm sắp tới, chưa chốt
        let giu = mau(MIN * 3.0 + GOC * 2.0); if n <= giu + mau(MOC) + 2 { return; } let den = n - giu;
        if self.dau.is_none() { let d = self.moc(&self.goc, 0); self.dau = Some(d); self.xong = d; let g = self.goc.clone(); self.b = self.b.moi(self.min(d, d, n - 1, &g)); }
        let (d, g) = (self.dau.unwrap(), std::mem::take(&mut self.goc)); let mut i = self.xong + 1;
        while i <= den { if (i - d) % 2 == 0 || g.binary_search(&i).is_ok() { let v = self.min(i, d, n - 1, &g); self.b.push(v, out); } self.xong = i; i += 1; } self.goc = g;
    }
    /// Mẫu `i` là chỗ gập góc nếu hướng đi trước và sau nó lệch nhiều, và lệch nhất trong vùng quanh nó.
    fn xet_goc(&mut self, i: usize, n: usize) {
        let w = mau(GOC); if i < 2 { return; } let q = &self.q; let g = |i: usize| { let k = w.min(i).min(n - 1 - i); if k < 2 { 0.0 } else { huong(q[i - k], q[i], q[i + k]) } };
        let v = g(i); if v < 0.95 { return; } for j in i.saturating_sub(w)..(i + w + 1).min(n) { let o = g(j); if o > v || (o == v && j < i) { return; } } if self.goc.last().is_none_or(|l| i > *l + 2) { self.goc.push(i); }
    }
    /// Mẫu đầu tiên của nét thật, nếu nét mở đầu bằng một cái móc ngắn.
    fn moc(&self, g: &[usize], d: usize) -> usize { match g.iter().rev().find(|i| **i <= d + mau(MOC)) { Some(i) => *i, None => d } }
    fn min(&self, i: usize, d: usize, c: usize, g: &[usize]) -> Pt {
        let k = g.partition_point(|x| *x <= i); let truoc = if k > 0 { g[k - 1].max(d) } else { d }; let sau = g.get(k).copied().unwrap_or(c).min(c);
        let r = (MIN * 3.0 / BUOC).min((i - truoc).min(sau.saturating_sub(i)) as f32); let q = &self.q; let mut o = Pt { p: 0.0, ..q[i] };
        if r >= 1.0 { let (m, s) = (r as usize, (r / 3.0).max(0.5)); let (mut x, mut y, mut t) = (0.0, 0.0, 0.0); for j in i - m..=i + m { let e = (j as f32 - i as f32) / s; let e = (-0.5 * e * e).exp(); x += (q[j].x - o.x) * e; y += (q[j].y - o.y) * e; t += e; } o.x += x / t; o.y += y / t; }
        let s = LUC / BUOC; let m = (s * 2.0) as usize; let mut t = 0.0; for j in i.saturating_sub(m).max(d)..=(i + m).min(c) { let e = (j as f32 - i as f32) / s; let e = (-0.5 * e * e).exp(); o.p += q[j].p * e; t += e; } o.p /= t; o
    }
    fn cuoi(&self, nhac: bool) -> Vec<Seg> {
        let mut o = vec![]; let n = self.q.len(); let mut t = Tay { b: self.b.moi_ban(), q: self.q.clone(), goc: self.goc.clone(), ..*self }; let cach = (self.raw.x - t.q[n - 1].x).hypot(self.raw.y - t.q[n - 1].y); if n == 1 && cach < 0.35 { return vec![t.b.tail()]; }
        if cach > self.h * 0.2 { t.q.push(self.raw); } else { t.q[n - 1] = Pt { p: t.q[n - 1].p, ..self.raw }; } let n = t.q.len(); for i in t.xet..n { t.xet_goc(i, n); }
        let d = t.dau.unwrap_or_else(|| if n > mau(MOC) * 3 { t.moc(&t.goc, 0) } else { 0 }); let mut c = n - 1; if nhac && n > mau(MOC) * 3 { if let Some(i) = t.goc.iter().find(|i| **i + mau(MOC) >= n && **i > t.xong && **i > d + mau(MOC)) { c = *i; } }
        if t.dau.is_none() { t.b = t.b.moi(t.min(d, d, c, &t.goc)); t.xong = d; }
        for i in t.xong + 1..c { if (i - d) % 2 == 0 || t.goc.binary_search(&i).is_ok() { let v = t.min(i, d, c, &t.goc); t.b.push(v, &mut o); } } let v = t.min(c, d, c, &t.goc); t.b.push(v, &mut o); o.push(t.b.tail()); o.retain(|s| s.r[0] > 0.0 || s.r[1] > 0.0); o
    }
    /// Phần từ chỗ đã chốt tới đúng đầu bút, vẽ lại mỗi khung.
    pub fn tail(&self) -> Vec<Seg> { self.cuoi(false) }
    /// Như trên, lúc nhấc bút.
    pub fn end(&self) -> Vec<Seg> { self.cuoi(true) }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::Rng;
    const F: Feel = Feel { contrast: 0.6, direction: false, kind: 0 }; const PX: f32 = 1.0 / 1.7;
    /// Kéo bút theo `f` (điểm ảnh), tọa độ bị làm tròn tới điểm ảnh như ở chế độ chuột.
    fn keo(n: usize, tron: bool, rung: f32, f: impl Fn(f32) -> (f32, f32)) -> Vec<Seg> {
        let mut r = Rng(5); let mut d = |i: usize| { let (x, y) = f(i as f32 / n as f32); let (x, y) = (x + (r.f() - 0.5) * rung, y + (r.f() - 0.5) * rung); let (x, y) = if tron { (x.round(), y.round()) } else { (x, y) }; Pt { x: x * PX, y: y * PX, p: 0.5 + (r.f() - 0.5) * 0.3 } };
        let mut t = Tay::new(3.0, F, 0, PX, d(0)); let mut o = vec![]; for i in 1..=n { t.push(d(i), &mut o); let _ = t.tail(); } o.extend(t.end()); o
    }
    fn lien(o: &[Seg]) { for w in o.windows(2) { assert!((w[0].b[0] - w[1].a[0]).hypot(w[0].b[1] - w[1].a[1]) < 0.01, "đứt nét {:?} {:?}", w[0], w[1]); } for s in o { assert!(s.a.iter().chain(&s.b).chain(&s.r).all(|v| v.is_finite())); } }
    #[test] fn slow_slanted_line_has_no_steps() {
        let o = keo(400, true, 0.8, |t| (100.0 + 160.0 * t, 200.0 + 14.0 * t)); lien(&o);
        // góc của từng đoạn so với đường thật; nét thô từng điểm ảnh lệch tới 45 độ
        let (mut xa, mut lech) = (0f32, 0f32); for s in &o { let y = (200.0 + (s.a[0] / PX - 100.0) * 14.0 / 160.0) * PX; xa = xa.max((s.a[1] - y).abs() / PX); let l = (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]); if l > 0.8 { lech = lech.max(((s.b[1] - s.a[1]).atan2(s.b[0] - s.a[0]) - (14f32 / 160.0).atan()).abs()); } }
        assert!(xa < 0.7, "{xa}"); assert!(lech < 0.16, "{lech}"); let r: Vec<f32> = o.iter().map(|s| s.r[0]).collect(); let (a, b) = r.iter().fold((9f32, 0f32), |q, v| (q.0.min(*v), q.1.max(*v))); assert!(b / a < 1.12, "{a} {b}");
    }
    #[test] fn ends_and_corners_stay_put() {
        for tron in [false, true] { let o = keo(200, tron, 0.0, |t| if t < 0.5 { (100.0 + 160.0 * t, 100.0 + 160.0 * t) } else { (180.0 + 160.0 * (t - 0.5), 180.0 - 160.0 * (t - 0.5)) }); lien(&o);
            let gan = |x: f32, y: f32| o.iter().map(|s| (s.a[0] / PX - x).hypot(s.a[1] / PX - y).min((s.b[0] / PX - x).hypot(s.b[1] / PX - y))).fold(99f32, f32::min); assert!(gan(100.0, 100.0) < 0.8 && gan(260.0, 100.0) < 0.8, "đầu nét"); assert!(gan(180.0, 180.0) < 2.2, "góc {}", gan(180.0, 180.0)); }
    }
    #[test] fn small_circles_keep_their_size() { let o = keo(120, true, 0.0, |t| { let a = t * 6.283; (200.0 + 14.0 * a.cos(), 200.0 + 14.0 * a.sin()) }); lien(&o); for s in &o { let r = (s.a[0] / PX - 200.0).hypot(s.a[1] / PX - 200.0); assert!((r - 14.0).abs() < 1.9, "{r}"); } }
    #[test] fn landing_and_lifting_hooks_go_away() {
        let o = keo(100, true, 0.0, |t| if t < 0.04 { (100.0 + 100.0 * t, 104.0 - 100.0 * t) } else if t < 0.96 { (104.0 , 100.0 + 90.0 * (t - 0.04)) } else { (104.0 - 100.0 * (t - 0.96), 182.0) }); lien(&o);
        for s in &o { assert!((s.a[0] / PX - 104.0).abs() < 1.6, "còn móc {:?}", s.a); }
    }
    #[test] fn dots_and_short_marks_survive() {
        let t = Tay::new(3.0, F, 0, PX, Pt { x: 5.0, y: 5.0, p: 0.5 }); assert_eq!(t.end().len(), 1); let o = keo(6, true, 0.0, |t| (100.0 + 9.0 * t, 100.0 + 7.0 * t)); lien(&o); let l = o.last().unwrap(); assert!((l.b[0] / PX - 109.0).abs() < 0.1, "{l:?}");
        for st in 1..4 { let mut t = Tay::new(3.0, F, st, PX, Pt { x: 0.0, y: 0.0, p: 0.5 }); let mut o = vec![]; for i in 1..200 { t.push(Pt { x: i as f32 * 2.0, y: 0.0, p: 0.5 }, &mut o); } o.extend(t.end()); assert!(o.windows(2).filter(|w| w[1].a[0] - w[0].b[0] > 3.0).count() > 5); }
    }
    #[test] fn long_strokes_stay_cheap() { let t0 = std::time::Instant::now(); let o = keo(20000, true, 0.5, |t| (1000.0 + 800.0 * (t * 150.0).cos() * t, 1000.0 + 800.0 * (t * 150.0).sin() * t)); lien(&o); assert!(t0.elapsed().as_secs_f32() < 20.0); println!("{:?} {}", t0.elapsed(), o.len()); }
}
