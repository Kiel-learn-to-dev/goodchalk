//! Khử răng cưa cho nét viết tay. Bút báo tọa độ theo từng điểm ảnh và rung nhẹ, viết chậm thì mép nét thành bậc thang.
//! Lấy mẫu đều theo quãng đường rồi khớp cung cong ở hai phía mỗi mẫu. Cửa sổ rộng tới đâu còn tùy nét: chỉ rộng khi cung khớp
//! lệch khỏi đường tay chưa tới một điểm ảnh, nên chỗ cong nhỏ, chỗ gập, đầu và cuối nét giữ đúng như tay viết. Không bỏ mẫu nào.
use crate::{Builder, Feel, Pt, Seg};

/// Khoảng cách mẫu, độ rộng làm mịn lực nhấn, tầm dò góc; tính bằng điểm ảnh.
const BUOC: f32 = 1.5; const LUC: f32 = 5.0; const GOC: f32 = 7.5;
/// Các độ rộng khớp cung thử lần lượt, và tầm nhìn xa nhất của độ rộng lớn nhất.
const RONG: [f32; 5] = [1.8, 3.0, 5.0, 7.5, 11.0]; const XA: f32 = 27.5;
/// Cung khớp lệch khỏi đường tay dưới `SAI.0` điểm ảnh thì nhận, quá `SAI.1` thì bỏ.
const SAI: (f32, f32) = (0.6, 1.0);

pub struct Tay { b: Builder, h: f32, /// hai điểm trước điểm mới nhất, điểm mới nhất
    a0: Pt, a: Pt, raw: Pt, /// mẫu đều, quãng còn thiếu tới mẫu kế, chỗ gập góc
    q: Vec<Pt>, du: f32, goc: Vec<usize>, /// đã xét góc tới đâu, đã chốt tới đâu
    xet: usize, xong: usize }

fn huong(a: Pt, b: Pt, c: Pt) -> f32 { let (u, v) = ((b.x - a.x, b.y - a.y), (c.x - b.x, c.y - b.y)); (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1).abs() }
fn mau(px: f32) -> usize { (px / BUOC).round() as usize }
fn xa(a: Pt, b: Pt) -> f32 { (a.x - b.x).hypot(a.y - b.y) }

impl Tay {
    /// `px`: một điểm ảnh màn hình dài mấy đơn vị bảng.
    pub fn new(base: f32, feel: Feel, dash: u8, px: f32, p: Pt) -> Tay { Tay { b: Builder::new(base, feel, p).dashed(dash).sat(), h: BUOC * px, a0: p, a: p, raw: p, q: vec![p], du: BUOC * px, goc: vec![], xet: 0, xong: 0 } }
    pub fn push(&mut self, p: Pt, out: &mut Vec<Seg>) {
        let l = xa(p, self.raw); if !l.is_finite() { return; } if l < 1e-4 { self.raw.p = self.raw.p.max(p.p); return; }
        self.rai(p); self.a0 = self.a; self.a = self.raw; self.raw = p;
        let n = self.q.len(); let w = mau(GOC); while self.xet + 2 * w < n { self.xet_goc(self.xet, n); self.xet += 1; }
        // phần cuối còn đổi theo điểm sắp tới, chưa chốt
        let giu = mau(XA + GOC * 2.0) + 1; if n <= giu { return; } let g = std::mem::take(&mut self.goc); let mut i = self.xong + 1;
        while i <= n - giu { if i % 2 == 0 || g.binary_search(&i).is_ok() { let v = self.min(i, n - 1, &g); self.b.push(v, out); } self.xong = i; i += 1; } self.goc = g;
    }
    /// Rải mẫu đều từ `a` tới `raw`; `sau` là điểm kế tiếp. Viết nhanh thì hai điểm cách xa nhau, nối bằng cung cong chứ không nối thẳng.
    fn rai(&mut self, sau: Pt) {
        let (a0, a, b) = (self.a0, self.a, self.raw); let l = xa(a, b); if l < 1e-4 { return; }
        let cong = l > self.h * 2.0; let (d0, d1, d2) = (xa(a0, a).sqrt(), l.sqrt(), xa(b, sau).sqrt());
        let tt = |p: f32, q: f32, r: f32, u: f32, v: f32, k: f32| ((q - p) / u - (r - p) / (u + v) + (r - q) / v) * k;
        let ma = if d0 > 1e-3 { [tt(a0.x, a.x, b.x, d0, d1, d1), tt(a0.y, a.y, b.y, d0, d1, d1)] } else { [b.x - a.x, b.y - a.y] };
        let mb = if d2 > 1e-3 { [tt(a.x, b.x, sau.x, d1, d2, d1), tt(a.y, b.y, sau.y, d1, d2, d1)] } else { [b.x - a.x, b.y - a.y] };
        let at = |t: f32| { let u = 1.0 - t; let p = a.p + (b.p - a.p) * t; if !cong { return Pt { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, p }; }
            let (h0, h1, k0, k1) = ((1.0 + 2.0 * t) * u * u, t * t * (3.0 - 2.0 * t), t * u * u, -t * t * u); Pt { x: a.x * h0 + b.x * h1 + ma[0] * k0 + mb[0] * k1, y: a.y * h0 + b.y * h1 + ma[1] * k0 + mb[1] * k1, p } };
        let m = if cong { (l / self.h * 2.0).ceil().min(4000.0) as usize } else { 1 }; let mut t = a;
        for i in 1..=m { let c = at(i as f32 / m as f32); let l = xa(t, c); let mut s = self.du; while s <= l { let k = s / l; self.q.push(Pt { x: t.x + (c.x - t.x) * k, y: t.y + (c.y - t.y) * k, p: t.p + (c.p - t.p) * k }); s += self.h; } self.du = s - l; t = c; }
    }
    /// Mẫu `i` là chỗ gập góc nếu hướng đi trước và sau nó lệch nhiều, và lệch nhất trong vùng quanh nó.
    fn xet_goc(&mut self, i: usize, n: usize) {
        let w = mau(GOC); if i < 2 { return; } let q = &self.q; let g = |i: usize| { let k = w.min(i).min(n - 1 - i); if k < 2 { 0.0 } else { huong(q[i - k], q[i], q[i + k]) } };
        let v = g(i); if v < 0.95 { return; } for j in i.saturating_sub(w)..(i + w + 1).min(n) { let o = g(j); if o > v || (o == v && j < i) { return; } } if self.goc.last().is_none_or(|l| i > *l + 2) { self.goc.push(i); }
    }
    /// Vị trí đã khử răng cưa của mẫu `i`; `c` là mẫu cuối, `g` là các chỗ gập góc.
    fn min(&self, i: usize, c: usize, g: &[usize]) -> Pt {
        let k = g.partition_point(|x| *x <= i); let truoc = if k > 0 { g[k - 1] } else { 0 }; let sau = g.get(k).copied().unwrap_or(c).min(c); let r = (i - truoc).min(sau.saturating_sub(i));
        let q = &self.q; let mut o = Pt { p: 0.0, ..q[i] }; let mut nhan = 1.0;
        if r >= 2 { for (n, s) in RONG.iter().enumerate() {
            let s = s / BUOC; let m = (s * 2.5).round().max(2.0) as usize; let (s, m, het) = if m > r { (r as f32 / 2.5, r, true) } else { (s, m, false) };
            // khớp bậc hai có trọng số quanh mẫu i
            let (mut m0, mut m2, mut m4) = (0.0, 0.0, 0.0); let mut t = [[0f32; 3]; 2];
            for j in i - m..=i + m { let e = j as f32 - i as f32; let u = e / s; let w = (-0.5 * u * u).exp(); m0 += w; m2 += w * e * e; m4 += w * e * e * e * e; for (t, v) in t.iter_mut().zip([q[j].x - q[i].x, q[j].y - q[i].y]) { t[0] += w * v; t[1] += w * e * v; t[2] += w * e * e * v; } }
            let d = m0 * m4 - m2 * m2; let f = t.map(|t| [(m4 * t[0] - m2 * t[2]) / d, t[1] / m2, (m0 * t[2] - m2 * t[0]) / d]);
            // lệch ngang nét, lấy trung bình năm mẫu liền nhau: rung và làm tròn điểm ảnh thì triệt tiêu, còn lại là dáng nét bị đổi thật
            let l = f[0][1].hypot(f[1][1]).max(1e-6); let h = [f[0][1] / l, f[1][1] / l]; let mut du = [[0f32; 2]; 64];
            for j in i - m..=i + m { let e = j as f32 - i as f32; let y = f.map(|f| f[0] + f[1] * e + f[2] * e * e); let (u, v) = (q[j].x - q[i].x - y[0], q[j].y - q[i].y - y[1]); du[j + m - i] = [u * h[1] - v * h[0], (u * h[0] + v * h[1]) * 0.35]; }
            let mut sai = 0f32; for w in du[..2 * m + 1].windows(5) { let t = w.iter().fold([0.0; 2], |t, d| [t[0] + d[0] * 0.2, t[1] + d[1] * 0.2]); sai = sai.max(t[0].hypot(t[1])); }
            let k = ((SAI.1 - sai / self.h * BUOC) / (SAI.1 - SAI.0)).clamp(0.0, 1.0); if n > 0 { nhan *= k * k * (3.0 - 2.0 * k); }
            let v = [q[i].x + f[0][0], q[i].y + f[1][0]]; o.x += (v[0] - o.x) * nhan; o.y += (v[1] - o.y) * nhan; if het || nhan < 0.01 { break; }
        } }
        let s = LUC / BUOC; let m = (s * 2.0) as usize; let mut t = 0.0; for j in i.saturating_sub(m)..=(i + m).min(c) { let e = (j as f32 - i as f32) / s; let e = (-0.5 * e * e).exp(); o.p += q[j].p * e; t += e; } o.p /= t; o
    }
    /// Phần từ chỗ đã chốt tới đúng đầu bút, vẽ lại mỗi khung.
    pub fn tail(&self) -> Vec<Seg> {
        let mut o = vec![]; let mut t = Tay { b: self.b.moi_ban(), q: self.q.clone(), goc: self.goc.clone(), ..*self }; t.rai(t.raw);
        let cach = xa(t.raw, t.q[t.q.len() - 1]); if t.q.len() == 1 && cach < 0.35 { return vec![t.b.moi(Pt { p: t.raw.p.max(t.q[0].p), ..t.q[0] }).tail()]; } // một chấm: lấy lực nhấn mạnh nhất
        if cach > t.h * 0.2 || t.q.len() == 1 { t.q.push(t.raw); } else { let n = t.q.len(); t.q[n - 1] = t.raw; } let n = t.q.len(); for i in t.xet..n { t.xet_goc(i, n); }
        let c = n - 1; for i in t.xong + 1..c { if i % 2 == 0 || t.goc.binary_search(&i).is_ok() { let v = t.min(i, c, &t.goc); t.b.push(v, &mut o); } } let v = t.min(c, c, &t.goc); t.b.push(v, &mut o); o.push(t.b.tail()); o.retain(|s| s.r[0] > 0.0 || s.r[1] > 0.0); o
    }
    /// Như trên, lúc nhấc bút. Giống hệt hình đang thấy, nhấc bút không làm nét đổi.
    pub fn end(&self) -> Vec<Seg> { self.tail() }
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
        let (mut xa, mut lech) = (0f32, 0f32); for s in &o { let y = (200.0 + (s.a[0] / PX - 100.0) * 14.0 / 160.0) * PX; xa = xa.max((s.a[1] - y).abs() / PX); let l = (s.b[0] - s.a[0]).hypot(s.b[1] - s.a[1]); if l > 0.8 { let g = ((s.b[1] - s.a[1]).atan2(s.b[0] - s.a[0]) - (14f32 / 160.0).atan()).abs(); lech = lech.max(((s.b[1] - s.a[1]).atan2(s.b[0] - s.a[0]) - (14f32 / 160.0).atan()).abs()); } }
        assert!(xa < 0.7, "{xa}"); assert!(lech < 0.16, "{lech}"); let r: Vec<f32> = o.iter().map(|s| s.r[0]).collect(); let (a, b) = r.iter().fold((9f32, 0f32), |q, v| (q.0.min(*v), q.1.max(*v))); assert!(b / a < 1.12, "{a} {b}");
    }
    #[test] fn ends_and_corners_stay_put() {
        for tron in [false, true] { let o = keo(200, tron, 0.0, |t| if t < 0.5 { (100.0 + 160.0 * t, 100.0 + 160.0 * t) } else { (180.0 + 160.0 * (t - 0.5), 180.0 - 160.0 * (t - 0.5)) }); lien(&o);
            let gan = |x: f32, y: f32| o.iter().map(|s| (s.a[0] / PX - x).hypot(s.a[1] / PX - y).min((s.b[0] / PX - x).hypot(s.b[1] / PX - y))).fold(99f32, f32::min); assert!(gan(100.0, 100.0) < 0.8 && gan(260.0, 100.0) < 0.8, "đầu nét"); assert!(gan(180.0, 180.0) < 2.2, "góc {}", gan(180.0, 180.0)); }
    }
    #[test] fn small_circles_keep_their_size() { let o = keo(120, true, 0.0, |t| { let a = t * 6.283; (200.0 + 14.0 * a.cos(), 200.0 + 14.0 * a.sin()) }); lien(&o); for s in &o { let r = (s.a[0] / PX - 200.0).hypot(s.a[1] / PX - 200.0); assert!((r - 14.0).abs() < 1.9, "{r}"); } }
    /// Khoảng cách xa nhất từ một điểm của đường tay tới tâm nét, tính bằng điểm ảnh: lớn là mất nét.
    fn hut(o: &[Seg], n: usize, f: impl Fn(f32) -> (f32, f32)) -> f32 { (0..=n).map(|i| { let (x, y) = f(i as f32 / n as f32); o.iter().map(|s| { let (a, b) = ([s.a[0] / PX, s.a[1] / PX], [s.b[0] / PX, s.b[1] / PX]); let d = [b[0] - a[0], b[1] - a[1]]; let t = (((x - a[0]) * d[0] + (y - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(1e-9)).clamp(0.0, 1.0); (a[0] + d[0] * t - x).hypot(a[1] + d[1] * t - y) }).fold(99f32, f32::min) }).fold(0.0, f32::max) }
    #[test] fn nothing_the_hand_drew_goes_missing() {
        let pi = std::f32::consts::PI; let bung = |v: &'static [(f32, f32)]| move |t: f32| { let l: f32 = v.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum(); let mut s = t * l; for w in v.windows(2) { let d = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1); if s <= d { return (w[0].0 + (w[1].0 - w[0].0) * s / d, w[0].1 + (w[1].1 - w[0].1) * s / d); } s -= d; } *v.last().unwrap() };
        let mut ds: Vec<(&str, f32, Box<dyn Fn(f32) -> (f32, f32)>)> = vec![];
        ds.push(("móc đầu số 1", 1.6, Box::new(bung(&[(100.0, 106.0), (105.0, 100.0), (105.0, 140.0)])))); ds.push(("móc cuối", 1.6, Box::new(bung(&[(100.0, 100.0), (100.0, 140.0), (106.0, 136.0)])))); ds.push(("dấu mũ", 1.6, Box::new(bung(&[(100.0, 108.0), (107.0, 100.0), (114.0, 108.0)]))));
        ds.push(("chữ m nhỏ", 1.6, Box::new(move |t| (100.0 + 60.0 * t, 100.0 - 7.0 * (t * 6.0 * pi).sin())))); ds.push(("vòng nhỏ", 1.6, Box::new(move |t| (100.0 + 5.0 * (t * 2.0 * pi).cos(), 100.0 + 5.0 * (t * 2.0 * pi).sin())))); ds.push(("dấu ngã", 1.6, Box::new(move |t| (100.0 + 16.0 * t, 100.0 - 3.0 * (t * 2.0 * pi).sin())))); ds.push(("vòng chữ e", 1.6, Box::new(move |t| (100.0 + 22.0 * t - 6.0 * (t * 4.0 * pi).sin(), 100.0 + 9.0 * (t * 4.0 * pi).cos()))));
        // dày điểm là viết chậm, thưa điểm là viết nhanh
        for (ten, cho, f) in &ds { for n in [150, 40, 16] { for rung in [0.0, 0.6] { let o = keo(n, true, rung, f); lien(&o); let h = hut(&o, 200, f); println!("{ten} {n} {rung}: {h:.2}"); let cho = if n == 16 { cho + 0.9 } else { cho + rung * 0.5 }; assert!(h < cho, "{ten}, {n} điểm, rung {rung}: hụt {h}"); } } }
    }
    #[test] fn lifting_the_pen_changes_nothing() { let mut t = Tay::new(3.0, F, 0, PX, Pt { x: 0.0, y: 0.0, p: 0.4 }); let mut o = vec![]; for i in 1..60 { let a = i as f32 * 0.3; t.push(Pt { x: i as f32 * 1.5, y: 9.0 * a.sin(), p: 0.4 }, &mut o); } let (a, b) = (t.tail(), t.end()); assert_eq!(a.len(), b.len()); assert!(a.iter().zip(&b).all(|(a, b)| a.a == b.a && a.b == b.b && a.r == b.r)); }
    #[test] fn fast_curves_stay_round() { let o = keo(10, false, 0.0, |t| { let a = t * 6.283; (200.0 + 40.0 * a.cos(), 200.0 + 40.0 * a.sin()) }); lien(&o); for s in &o[1..o.len() - 1] { let r = (s.b[0] / PX - 200.0).hypot(s.b[1] / PX - 200.0); assert!((r - 40.0).abs() < 2.0, "{r}"); } }
    #[test] fn pressure_still_makes_thick_and_thin() { let mut t = Tay::new(3.0, F, 0, PX, Pt { x: 0.0, y: 0.0, p: 0.2 }); let mut o = vec![]; for i in 1..200 { let x = i as f32; t.push(Pt { x: x * PX, y: 0.0, p: 0.5 - 0.3 * (x * 6.283 / 50.0).cos() }, &mut o); } o.extend(t.end()); let v: Vec<f32> = o[10..].iter().map(|s| s.r[0]).collect(); let (a, b) = v.iter().fold((9f32, 0f32), |q, v| (q.0.min(*v), q.1.max(*v))); let k = Builder::new(3.0, F, Pt::default()); let du = k.shape(0.8).0 - k.shape(0.2).0; assert!((b - a) / du > 0.7, "{}", (b - a) / du); }
    #[test] fn dots_and_short_marks_survive() {
        let t = Tay::new(3.0, F, 0, PX, Pt { x: 5.0, y: 5.0, p: 0.5 }); assert_eq!(t.end().len(), 1); let o = keo(6, true, 0.0, |t| (100.0 + 9.0 * t, 100.0 + 7.0 * t)); lien(&o); let l = o.last().unwrap(); assert!((l.b[0] / PX - 109.0).abs() < 0.1, "{l:?}");
        for st in 1..4 { let mut t = Tay::new(3.0, F, st, PX, Pt { x: 0.0, y: 0.0, p: 0.5 }); let mut o = vec![]; for i in 1..200 { t.push(Pt { x: i as f32 * 2.0, y: 0.0, p: 0.5 }, &mut o); } o.extend(t.end()); assert!(o.windows(2).filter(|w| w[1].a[0] - w[0].b[0] > 3.0).count() > 5); }
    }
    #[test] fn long_strokes_stay_cheap() { let t0 = std::time::Instant::now(); let o = keo(20000, true, 0.5, |t| (1000.0 + 800.0 * (t * 150.0).cos() * t, 1000.0 + 800.0 * (t * 150.0).sin() * t)); lien(&o); assert!(t0.elapsed().as_secs_f32() < 20.0); println!("{:?} {}", t0.elapsed(), o.len()); }
}
