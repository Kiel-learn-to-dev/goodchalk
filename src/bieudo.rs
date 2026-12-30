//! Biểu đồ và sơ đồ: cột, tần số ghép nhóm, biểu đồ hộp, sơ đồ hình cây, biểu đồ Ven. Mỗi hình là một nút `K::Bd`, đổi số liệu thì vẽ lại.
//! `i` là [điểm neo, chỗ của số liệu trong `tx`, loại hình, vùng gạch hoặc cờ], `f[0]` là độ phóng (với đường tròn lượng giác là bán kính).
use crate::{de, geo::{hatch, Geo, Pen, K, P}, lg, tichphan, Feel, Seg, PAGE_W};

pub const COT: u32 = 0; pub const NHOM: u32 = 1; pub const HOP: u32 = 2; pub const CAY: u32 = 3; pub const VEN: u32 = 4; pub const LG: u32 = 5;
/// Phần kết quả viết cạnh hình, là một nút riêng để tẩy riêng được.
pub const LOI: u32 = 0x100;
type R<T> = Result<T, String>;

/// Chỗ vẽ: mọi tọa độ tính theo góc trên trái của hình, phóng `k` lần rồi dời tới `at`.
pub struct Ve { pub pen: Pen, pub k: f32, pub at: P, pub o: Vec<Seg> }
impl Ve {
    pub fn new(pen: Pen, k: f32, at: P) -> Ve { Ve { pen: Pen { feel: Feel { direction: false, ..pen.feel }, ..pen }, k, at, o: vec![] } }
    pub fn but(&self, w: f32) -> Pen { Pen { base: (self.pen.base * w).clamp(1.0, 20.0), ..self.pen } }
    /// Nét qua các điểm, đậm `w` lần nét bút; kiểu 0 liền, 1 đứt.
    pub fn ke(&mut self, v: &[P], w: f32, kieu: u8) { let q: Vec<P> = v.iter().map(|p| [self.at[0] + p[0] * self.k, self.at[1] + p[1] * self.k]).collect(); Geo::path(self.but(w), &q, kieu, &mut self.o); }
    pub fn khung(&mut self, r: [f32; 4], w: f32) { self.ke(&[[r[0], r[1]], [r[2], r[1]]], w, 0); self.ke(&[[r[2], r[1]], [r[2], r[3]]], w, 0); self.ke(&[[r[2], r[3]], [r[0], r[3]]], w, 0); self.ke(&[[r[0], r[3]], [r[0], r[1]]], w, 0); }
    pub fn tron(&mut self, c: P, r: P, a: [f32; 2], w: f32, kieu: u8) { let n = ((a[1] - a[0]).abs() * r[0].max(r[1]) * self.k / 5.0).ceil().clamp(12.0, 400.0) as i32; let v: Vec<P> = (0..=n).map(|i| { let t = a[0] + (a[1] - a[0]) * i as f32 / n as f32; [c[0] + r[0] * t.cos(), c[1] + r[1] * t.sin()] }).collect(); self.ke(&v, w, kieu); }
    pub fn mui(&mut self, a: P, b: P, w: f32) { self.ke(&[a, b], w, 0); self.dau(a, b, w); }
    /// Hai cạnh của đầu mũi tên tại `b`.
    pub fn dau(&mut self, a: P, b: P, w: f32) { let t = (a[1] - b[1]).atan2(a[0] - b[0]); for s in [0.42f32, -0.42] { self.ke(&[b, [b[0] + 14.0 * (t + s).cos(), b[1] + 14.0 * (t + s).sin()]], w, 0); } }
    /// Viết một dòng LaTeX: `p` là mép trái (`neo` 0), giữa (0,5) hoặc mép phải (1), ngang giữa dòng.
    pub fn chu(&mut self, tex: &str, p: P, z: f32, neo: f32) {
        let (l, [w, a, d]) = de::cong_thuc(tex, z * self.k); let (x, y) = (self.at[0] + p[0] * self.k - w * neo, self.at[1] + p[1] * self.k + (a - d) / 2.0); let b = (self.pen.base * 0.72).clamp(1.2, 2.8);
        for q in l { let q: Vec<P> = q.iter().map(|c| [c[0] + x, c[1] + y]).collect(); de::ink(&q, b, self.pen.feel, &mut self.o); }
    }
    pub fn gach(&mut self, r: [f32; 4], len: f32) { let v: Vec<P> = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]].iter().map(|p| [self.at[0] + p[0] * self.k, self.at[1] + p[1] * self.k]).collect(); let b = Pen { base: (self.pen.base * 0.4).clamp(0.9, 2.2), ..self.pen }; if len == 0.0 { return; } hatch(&v, [1.0, -len], 15.0, b, &mut self.o); }
}
/// Bề rộng của một dòng chữ.
pub fn rong(tex: &str, z: f32) -> f32 { de::cong_thuc(tex, z).1[0] }

// ---- số ----
/// Số thập phân kiểu Việt Nam, tối đa `n` chữ số sau dấu phẩy; kèm việc có phải làm tròn không.
fn lam_tron(v: f64, n: i32) -> (String, bool) { let m = 10f64.powi(n); let r = (v * m).round() / m; let r = if r == 0.0 { 0.0 } else { r }; (format!("{r}").replace('.', "{,}"), (r - v).abs() < 1e-9 * (1.0 + v.abs())) }
/// `= 2,5` hoặc `≈ 2,57`.
pub fn bang(v: f64) -> String { let (s, d) = lam_tron(v, 2); format!("{}{s}", if d { "=" } else { "\\approx " }) }
pub fn sx(v: f64) -> String { lam_tron(v, 4).0 }
fn doc_so(t: &str) -> Option<f64> { let t: String = t.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(',', ".").replace(['−', '–'], "-"); let t = t.trim_end_matches('%'); if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-')) { return None; } t.parse().ok().filter(|v: &f64| v.abs() < 1e9) }
/// Độ chia đẹp để chia `max` thành chừng `n` khoảng.
pub fn chia(max: f64, n: f64) -> f64 { let r = (max / n).max(1e-9); let m = 10f64.powf(r.log10().floor()); for k in [1.0, 2.0, 5.0, 10.0] { if k * m >= r * 0.999 { return k * m; } } 10.0 * m }
fn dong(t: &str) -> Vec<(usize, &str)> { t.lines().enumerate().map(|(i, l)| (i + 1, l.trim())).filter(|l| !l.1.is_empty()).collect() }
/// Chữ thường trong LaTeX.
fn thuong(t: &str) -> String { t.chars().filter(|c| !matches!(c, '$' | '\\' | '{' | '}')).flat_map(|c| if matches!(c, '%' | '&' | '#' | '_') { vec!['\\', c] } else { vec![c] }).collect() }

// ---- biểu đồ cột ----
#[derive(Debug)]
struct Cot { nhan: Vec<String>, so: Vec<Vec<f64>>, ten: Vec<String>, truc: Vec<String>, phan: bool }
fn doc_cot(t: &str) -> R<Cot> {
    let mut c = Cot { nhan: vec![], so: vec![], ten: vec![], truc: vec![], phan: false };
    for (i, l) in dong(t) {
        let Some((n, v)) = l.rsplit_once(':') else { if c.truc.len() == 2 || doc_so(l).is_some() { return Err(format!("Dòng {i}: cần dạng Tên: số liệu")); } c.truc.push(l.into()); continue }; let v: Vec<&str> = v.split(';').map(str::trim).filter(|q| !q.is_empty()).collect(); if v.is_empty() { return Err(format!("Dòng {i}: thiếu số liệu")); } if v.len() > 3 { return Err(format!("Dòng {i}: tối đa 3 số liệu")); }
        let s: Vec<Option<f64>> = v.iter().map(|q| doc_so(q)).collect(); if c.nhan.is_empty() && c.ten.is_empty() && s.iter().all(|q| q.is_none()) && v.len() > 1 { c.ten = v.iter().map(|q| q.to_string()).collect(); continue; }
        let s: Vec<f64> = s.into_iter().collect::<Option<_>>().ok_or(format!("Dòng {i}: số liệu chưa đúng"))?; if s.iter().any(|q| *q < 0.0) { return Err(format!("Dòng {i}: số liệu phải không âm")); } if c.so.first().is_some_and(|q| q.len() != s.len()) { return Err(format!("Dòng {i}: số cột khác dòng trên")); } c.phan |= l.contains('%'); c.nhan.push(n.trim().into()); c.so.push(s);
    }
    if c.so.is_empty() { return Err("Nhập mỗi dòng một cột, ví dụ Giỏi: 12".into()); } if c.so.len() > 16 { return Err("Tối đa 16 cột".into()); } if !c.ten.is_empty() && c.ten.len() != c.so[0].len() { return Err("Số tên không khớp số cột".into()); } if c.so.iter().flatten().all(|v| *v == 0.0) { return Err("Số liệu bằng 0 hết".into()); } Ok(c)
}
/// Trục đứng có vạch chia, trả về điểm ảnh cho một đơn vị. Gốc ở (x, y).
fn truc_dung(v: &mut Ve, x: f32, y: f32, cao: f32, max: f64, ten: &str) -> f32 {
    let st = chia(max, 6.0); let n = (max / st - 1e-9).ceil().max(1.0) as i32; let u = cao / (n as f64 * st) as f32; v.mui([x, y], [x, y - cao - 34.0], 0.7); for i in 0..=n { let q = y - (i as f64 * st) as f32 * u; if i > 0 { v.ke(&[[x - 6.0, q], [x + 6.0, q]], 0.6, 0); } v.chu(&format!("${}$", sx(i as f64 * st)), [x - 13.0, q], 19.0, 1.0); } if !ten.is_empty() { v.chu(&thuong(ten), [x + 14.0, y - cao - 30.0], 24.0, 0.0); } u
}
fn le_dung(max: f64) -> f32 { let st = chia(max, 6.0); (0..=6).map(|i| rong(&format!("${}$", sx(i as f64 * st)), 19.0)).fold(0.0, f32::max) + 22.0 }
fn ve_cot(c: &Cot, v: &mut Ve) -> P {
    let k = c.so[0].len(); let max = c.so.iter().flatten().fold(0.0f64, |a, b| a.max(*b)); let day = 300.0; let x0 = le_dung(max); let y0 = day + 40.0; let w = if k == 1 { 58.0 } else { 44.0 }; let so: Vec<Vec<String>> = c.so.iter().map(|r| r.iter().map(|q| format!("${}{}$", sx(*q), if c.phan { "\\%" } else { "" })).collect()).collect(); let w = so.iter().flatten().map(|t| rong(t, 20.0) + 6.0).fold(w, f32::max);
    let buoc = c.nhan.iter().map(|t| rong(&thuong(t), 25.0) + 22.0).fold(w * k as f32 + 38.0, f32::max); let u = truc_dung(v, x0, y0, day, max, c.truc.first().map_or("", |t| t)); let ngang = c.truc.get(1).map_or("", |t| t); let x1 = x0 + 20.0 + buoc * c.so.len() as f32 + 26.0; v.mui([x0, y0], [x1, y0], 0.7); if !ngang.is_empty() { v.chu(&thuong(ngang), [x1 + 8.0, y0], 24.0, 0.0); }
    for (i, r) in c.so.iter().enumerate() { let cx = x0 + 20.0 + buoc * (i as f32 + 0.5); for (j, q) in r.iter().enumerate() { let a = cx + (j as f32 - k as f32 / 2.0) * w; let h = *q as f32 * u; if h > 1.0 { let o = [a, y0 - h, a + w, y0]; v.khung(o, 0.85); v.gach(o, [1.0, -1.0, 0.0][j]); } v.chu(&so[i][j], [a + w / 2.0, y0 - h - 15.0], 20.0, 0.5); } v.chu(&thuong(&c.nhan[i]), [cx, y0 + 22.0], 25.0, 0.5); }
    // chú thích khi mỗi nhóm có nhiều cột
    let mut x = x0 + 10.0; for (j, t) in c.ten.iter().enumerate() { let o = [x, y0 + 46.0, x + 30.0, y0 + 66.0]; v.khung(o, 0.7); v.gach(o, [1.0, -1.0, 0.0][j]); let t = thuong(t); v.chu(&t, [x + 38.0, y0 + 56.0], 24.0, 0.0); x += 62.0 + rong(&t, 24.0); }
    [(x1 + if ngang.is_empty() { 0.0 } else { 10.0 + rong(&thuong(ngang), 24.0) }).max(x), y0 + if c.ten.is_empty() { 38.0 } else { 72.0 }]
}

// ---- mẫu số liệu ghép nhóm ----
#[derive(Debug)]
pub struct Nhom { pub mut_: Vec<f64>, pub m: Vec<f64>, truc: Vec<String> }
pub fn doc_nhom(t: &str) -> R<Nhom> {
    let mut o = Nhom { mut_: vec![], m: vec![], truc: vec![] };
    for (i, l) in dong(t) {
        let e = |m: &str| Err(format!("Dòng {i}: {m}")); let Some((a, m)) = l.rsplit_once(':') else { if o.truc.len() == 2 || l.contains(['[', ';']) { return e("cần dạng [0; 10): 5"); } o.truc.push(l.into()); continue }; let a = a.trim().trim_matches(|c| "[]()".contains(c)).trim(); let hai = a.split_once(';').or_else(|| a.split_once(['-', '–']));
        let Some((p, q)) = hai.and_then(|(p, q)| Some((doc_so(p)?, doc_so(q)?))) else { return e("cần dạng [0; 10): 5") }; let Some(m) = doc_so(m).filter(|m| *m >= 0.0) else { return e("tần số chưa đúng") }; if p >= q { return e("đầu mút trái phải nhỏ hơn đầu mút phải"); }
        if let Some(c) = o.mut_.last() { if (c - p).abs() > 1e-9 { return e("các nhóm phải liền nhau"); } if ((q - p) - (o.mut_[1] - o.mut_[0])).abs() > 1e-9 { return e("các nhóm phải có độ dài bằng nhau"); } } else { o.mut_.push(p); } o.mut_.push(q); o.m.push(m);
    }
    if o.m.is_empty() { return Err("Nhập mỗi dòng một nhóm, ví dụ [0; 10): 5".into()); } if o.m.len() > 14 { return Err("Tối đa 14 nhóm".into()); } if o.m.iter().sum::<f64>() <= 0.0 { return Err("Cỡ mẫu phải dương".into()); } Ok(o)
}
/// Số đặc trưng của một mẫu số liệu.
#[derive(Debug, PartialEq, Clone, Default)]
pub struct Dac { pub n: f64, pub tb: f64, pub mo: Vec<f64>, pub q: [f64; 3], pub r: f64, pub s2: f64 }
impl Nhom { pub fn dac(&self) -> Dac {
    let n: f64 = self.m.iter().sum(); let h = self.mut_[1] - self.mut_[0]; let c = |i: usize| (self.mut_[i] + self.mut_[i + 1]) / 2.0; let tb = self.m.iter().enumerate().map(|(i, m)| m * c(i)).sum::<f64>() / n; let s2 = self.m.iter().enumerate().map(|(i, m)| m * (c(i) - tb).powi(2)).sum::<f64>() / n;
    let q = [1.0, 2.0, 3.0].map(|r| { let d = r * n / 4.0; let mut t = 0.0; for (i, m) in self.m.iter().enumerate() { if *m > 0.0 && t + m >= d - 1e-9 { return self.mut_[i] + (d - t) / m * h; } t += m; } f64::NAN });
    let max = self.m.iter().fold(0.0f64, |a, b| a.max(*b)); let mo = if self.m.iter().all(|m| *m == max) { vec![] } else { (0..self.m.len()).filter(|&j| self.m[j] == max).filter_map(|j| { let (a, b) = (if j > 0 { self.m[j - 1] } else { 0.0 }, self.m.get(j + 1).copied().unwrap_or(0.0)); let d = 2.0 * max - a - b; (d > 0.0).then(|| self.mut_[j] + (max - a) / d * h) }).collect() };
    let a = self.m.iter().position(|m| *m > 0.0).unwrap(); let b = self.m.iter().rposition(|m| *m > 0.0).unwrap(); Dac { n, tb, mo, q, r: self.mut_[b + 1] - self.mut_[a], s2 }
} }
fn ve_nhom(d: &Nhom, v: &mut Ve) -> P {
    let max = d.m.iter().fold(0.0f64, |a, b| a.max(*b)); let x0 = le_dung(max); let y0 = 340.0; let nh: Vec<String> = d.mut_.iter().map(|m| format!("${}$", sx(*m))).collect(); let w = nh.iter().map(|t| rong(t, 20.0) + 14.0).fold(68.0, f32::max); let u = truc_dung(v, x0, y0, 300.0, max, d.truc.first().map_or("Tần số", |t| t)); let xa = x0 + 34.0; let x1 = xa + w * d.m.len() as f32 + 38.0; v.mui([x0, y0], [x1, y0], 0.7);
    for (i, m) in d.m.iter().enumerate() { let a = xa + w * i as f32; let h = *m as f32 * u; if h > 1.0 { let o = [a, y0 - h, a + w, y0]; v.khung(o, 0.85); v.gach(o, 1.0); v.chu(&format!("${}$", sx(*m)), [a + w / 2.0, y0 - h - 15.0], 20.0, 0.5); } } for (i, t) in nh.iter().enumerate() { let a = xa + w * i as f32; v.ke(&[[a, y0 - 5.0], [a, y0 + 5.0]], 0.6, 0); v.chu(t, [a, y0 + 20.0], 20.0, 0.5); }
    let t = d.truc.get(1).map_or("", |t| t); if !t.is_empty() { v.chu(&thuong(t), [x1 + 8.0, y0], 24.0, 0.0); } [x1 + if t.is_empty() { 0.0 } else { 10.0 + rong(&thuong(t), 24.0) }, y0 + 36.0]
}
fn loi_dac(d: &Dac, me: bool) -> Vec<String> {
    let m = |t: String| format!("${t}$"); let mut o = vec![m(format!("n={}", sx(d.n))), m(format!("\\overline{{x}}{}", bang(d.tb)))]; if me && !d.mo.is_empty() { o.push(m(d.mo.iter().map(|x| format!("M_o{}", bang(*x))).collect::<Vec<_>>().join(",\\ "))); }
    o.push(m(format!("Q_1{}", bang(d.q[0])))); o.push(m(format!("Q_2=M_e{}", bang(d.q[1])))); o.push(m(format!("Q_3{}", bang(d.q[2])))); o.push(m(format!("R{}", bang(d.r)))); o.push(m(format!("\\Delta_Q{}", bang(d.q[2] - d.q[0])))); o.push(m(format!("s^2{}", bang(d.s2)))); o.push(m(format!("s{}", bang(d.s2.sqrt())))); o
}

// ---- biểu đồ hộp ----
#[derive(Debug)]
pub struct Mau { pub ten: String, pub x: Vec<f64> }
pub fn doc_hop(t: &str) -> R<Vec<Mau>> {
    let mut o: Vec<Mau> = vec![]; for (i, l) in dong(t) { let (ten, s) = l.rsplit_once(':').map_or(("", l), |q| (q.0.trim(), q.1)); let mut x = vec![]; for w in s.split(|c: char| c == ';' || c.is_whitespace()).filter(|w| !w.is_empty()) { x.push(doc_so(w).ok_or(format!("Dòng {i}: “{w}” chưa đúng"))?); }
        // dòng không có tên là phần viết tiếp của mẫu số liệu phía trên
        if ten.is_empty() && !o.is_empty() { o.last_mut().unwrap().x.extend(x); } else { o.push(Mau { ten: ten.into(), x }); } }
    if o.is_empty() { return Err("Nhập số liệu, ví dụ 5 6 6 7 8 9 10".into()); } if o.len() > 4 { return Err("Tối đa 4 mẫu số liệu".into()); } for m in &mut o { if m.x.len() < 4 { return Err("Mỗi mẫu cần ít nhất 4 số liệu".into()); } m.x.sort_by(f64::total_cmp); } if o.iter().all(|m| m.x[0] == o[0].x[0] && m.x[m.x.len() - 1] == o[0].x[0]) { return Err("Các số liệu bằng nhau".into()); } Ok(o)
}
fn trung_vi(x: &[f64]) -> f64 { let n = x.len(); if n % 2 == 1 { x[n / 2] } else { (x[n / 2 - 1] + x[n / 2]) / 2.0 } }
impl Mau {
    /// Tứ phân vị như sách lớp 10: n lẻ thì bỏ trung vị ra khỏi hai nửa.
    pub fn dac(&self) -> Dac { let x = &self.x; let n = x.len(); let tb = x.iter().sum::<f64>() / n as f64; let s2 = x.iter().map(|v| (v - tb).powi(2)).sum::<f64>() / n as f64; let mut d: Vec<(f64, usize)> = vec![]; for v in x { match d.last_mut() { Some(q) if q.0 == *v => q.1 += 1, _ => d.push((*v, 1)) } } let max = d.iter().map(|q| q.1).max().unwrap_or(0); let mo = if max < 2 || d.iter().all(|q| q.1 == max) { vec![] } else { d.iter().filter(|q| q.1 == max).map(|q| q.0).collect() }; Dac { n: n as f64, tb, mo, q: [trung_vi(&x[..n / 2]), trung_vi(x), trung_vi(&x[n.div_ceil(2)..])], r: x[n - 1] - x[0], s2 } }
    /// Giá trị bất thường: ngoài đoạn từ Q₁ − 1,5Δ đến Q₃ + 1,5Δ.
    pub fn la(&self) -> Vec<f64> { let q = self.dac().q; let d = 1.5 * (q[2] - q[0]); self.x.iter().copied().filter(|v| *v < q[0] - d - 1e-9 || *v > q[2] + d + 1e-9).collect() }
}
fn ve_hop(m: &[Mau], v: &mut Ve) -> P {
    let (lo, hi) = m.iter().fold((f64::MAX, f64::MIN), |s, q| (s.0.min(q.x[0]), s.1.max(q.x[q.x.len() - 1]))); let st = chia(hi - lo, 10.0); let (a, b) = ((lo / st + 1e-9).floor() * st, (hi / st - 1e-9).ceil() * st); let ten = m.iter().map(|q| rong(&thuong(&q.ten), 23.0)).fold(0.0, f32::max); let x0 = if ten > 0.0 { ten + 34.0 } else { 16.0 }; let w = 640.0; let px = |t: f64| x0 + ((t - a) / (b - a)) as f32 * w; let mut y = 0.0;
    for q in m {
        let d = q.dac(); let la = q.la(); let trong: Vec<f64> = q.x.iter().copied().filter(|t| !la.contains(t)).collect(); let (p, r) = (trong[0], trong[trong.len() - 1]);
        // năm số viết phía trên hộp, sát nhau quá thì so le
        let mut hang: Vec<f32> = vec![]; let mut nh = vec![]; let mut cu: Vec<f64> = vec![]; for t in [p, d.q[0], d.q[1], d.q[2], r] { if cu.contains(&t) { continue; } cu.push(t); let s = format!("${}$", lam_tron(t, 2).0); let c = rong(&s, 20.0) / 2.0; let x = px(t); let k = hang.iter().position(|e| x - c > e + 8.0).unwrap_or(hang.len()); if k == hang.len() { hang.push(0.0); } hang[k] = x + c; nh.push((s, x, k)); }
        let tren = y + hang.len() as f32 * 24.0 + 4.0; let (o1, o2) = (tren + 6.0, tren + 58.0); let g = (o1 + o2) / 2.0; for (s, x, k) in nh { let cy = tren - 12.0 - k as f32 * 24.0; v.chu(&s, [x, cy], 20.0, 0.5); }
        if d.q[2] > d.q[0] { v.khung([px(d.q[0]), o1, px(d.q[2]), o2], 0.9); } else { v.ke(&[[px(d.q[0]), o1], [px(d.q[0]), o2]], 0.9, 0); } v.ke(&[[px(d.q[1]), o1], [px(d.q[1]), o2]], 1.15, 0); for (e, f) in [(p, d.q[0]), (r, d.q[2])] { if px(e) != px(f) { v.ke(&[[px(f), g], [px(e), g]], 0.8, 0); } v.ke(&[[px(e), g - 13.0], [px(e), g + 13.0]], 0.9, 0); }
        for t in la { v.tron([px(t), g], [5.0; 2], [0.0, 6.3], 0.7, 0); v.chu(&format!("${}$", lam_tron(t, 2).0), [px(t), g - 22.0], 20.0, 0.5); } if !q.ten.is_empty() { v.chu(&thuong(&q.ten), [ten, g], 23.0, 1.0); } y = o2 + 20.0;
    }
    y += 6.0; v.mui([x0 - 14.0, y], [x0 + w + 34.0, y], 0.7); let n = ((b - a) / st).round() as i32; let mut het = f32::MIN; for i in 0..=n { let t = a + i as f64 * st; let s = format!("${}$", sx(t)); v.ke(&[[px(t), y - 6.0], [px(t), y + 6.0]], 0.6, 0); let c = rong(&s, 19.0) / 2.0; if px(t) - c > het + 6.0 { v.chu(&s, [px(t), y + 21.0], 19.0, 0.5); het = px(t) + c; } } [x0 + w + 36.0, y + 36.0]
}

// ---- sơ đồ hình cây ----
/// Phân số tối giản, để tích và tổng xác suất ra đúng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q { pub a: i128, pub b: i128 }
fn ucln(a: i128, b: i128) -> i128 { if b == 0 { a.abs().max(1) } else { ucln(b, a % b) } }
impl Q {
    fn new(a: i128, b: i128) -> Q { let d = ucln(a, b); Q { a: a / d, b: b / d } }
    fn cong(self, o: Q) -> Q { Q::new(self.a * o.b + o.a * self.b, self.b * o.b) } fn nhan(self, o: Q) -> Q { Q::new(self.a * o.a, self.b * o.b) }
    fn doc(t: &str) -> Option<Q> { let t: String = t.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace(',', "."); let (t, m) = t.strip_suffix('%').map_or((&t[..], 1), |t| (t, 100)); let d = |t: &str| -> Option<Q> { let (a, b) = t.split_once('.').unwrap_or((t, "")); if a.is_empty() || a.len() > 6 || b.len() > 6 || !a.chars().chain(b.chars()).all(|c| c.is_ascii_digit()) { return None; } Some(Q::new(format!("{a}{b}").parse().ok()?, 10i128.pow(b.len() as u32))) }; let q = match t.split_once('/') { Some((a, b)) => { let (a, b) = (d(a)?, d(b)?); if b.a == 0 { return None; } Q::new(a.a * b.b, a.b * b.a) } None => d(t)? }; Some(Q::new(q.a, q.b * m)) }
    /// Thập phân nếu đề cho số thập phân và viết được hữu hạn, không thì phân số.
    fn tex(self, tp: bool) -> String { if self.b == 1 { return self.a.to_string(); } if tp { let mut m = 1i128; for k in 1..=6 { m *= 10; if m % self.b == 0 { let v = self.a * (m / self.b); return format!("{}{{,}}{:0w$}", v / m, v % m, w = k); } } } format!("\\frac{{{}}}{{{}}}", self.a, self.b) }
}
#[derive(Clone, Debug)]
pub struct Nut { pub ten: String, pub p: Option<Q>, pub con: Vec<Nut> }
#[derive(Debug)]
pub struct Cay { pub goc: Vec<Nut>, tp: bool, /// nhập bằng P(B|A)
    dk: bool }
/// Biến cố đối viết A', Ā hoặc !A.
fn ten_chuan(t: &str) -> String { let t = t.trim(); let t = t.strip_prefix(['!', '¬']).map_or(t.to_string(), |q| format!("{q}'")); let mut o = String::new(); let mut doi = false; for c in t.chars() { match c { '\u{304}' | '\u{305}' | '’' | '\'' => doi = true, 'Ā' => { o.push('A'); doi = true; } 'Ē' => { o.push('E'); doi = true; } 'Ī' => { o.push('I'); doi = true; } 'Ō' => { o.push('O'); doi = true; } 'Ū' => { o.push('U'); doi = true; } c => o.push(c) } } if doi { o.push('\''); } o }
fn chu_toan(t: &str) -> bool { let mut c = t.trim_end_matches('\'').chars(); c.next().is_some_and(|c| c.is_ascii_uppercase()) && c.all(|c| c.is_ascii_digit()) }
/// Tên trong công thức.
fn ten_toan(t: &str) -> String { let b = t.trim_end_matches('\''); let s = if chu_toan(t) { let (a, c) = b.split_at(1); if c.is_empty() { a.to_string() } else { format!("{a}_{{{c}}}") } } else { format!("\\text{{{}}}", thuong(b)) }; if t.ends_with('\'') { format!("\\overline{{{s}}}") } else { s } }
fn doi(t: &str) -> String { match t.strip_suffix('\'') { Some(b) => b.into(), None => format!("{t}'") } }
fn tim<'a>(v: &'a mut Vec<Nut>, ten: &str) -> Option<&'a mut Nut> { if !v.iter().any(|n| n.ten == ten) { let d = doi(ten); let p = v.iter().find(|n| n.ten == d)?.p?; if v.len() != 1 { return None; } v.push(Nut { ten: ten.into(), p: Some(Q::new(p.b - p.a, p.b)), con: vec![] }); } v.iter_mut().find(|n| n.ten == ten) }
fn du(v: &mut Vec<Nut>, sau: &str) -> R<()> {
    if v.is_empty() { return Ok(()); } if v[0].p.is_some() { let s = v.iter().fold(Q::new(0, 1), |s, n| s.cong(n.p.unwrap_or(Q::new(0, 1)))); if s.a > s.b { return Err(format!("Tổng xác suất các nhánh{sau} lớn hơn 1")); } if s.a < s.b { if v.len() > 1 { return Err(format!("Tổng xác suất các nhánh{sau} phải bằng 1")); } let d = doi(&v[0].ten); v.push(Nut { ten: d, p: Some(Q::new(s.b - s.a, s.b)), con: vec![] }); } }
    v.sort_by_key(|n| n.ten.ends_with('\'')); for n in v { let t = format!(" sau {}", n.ten); du(&mut n.con, &t)?; } Ok(())
}
fn la(v: &[Nut]) -> usize { v.iter().map(|n| if n.con.is_empty() { 1 } else { la(&n.con) }).sum() }
pub fn doc_cay(t: &str) -> R<Cay> {
    let l = dong(t); let tp = t.contains(['%', '.']) || t.char_indices().any(|(i, c)| c == ',' && t[..i].ends_with(|c: char| c.is_ascii_digit()) && t[i + 1..].starts_with(|c: char| c.is_ascii_digit())); let dk = l.iter().any(|q| q.1.to_uppercase().starts_with("P(")); let mut goc: Vec<Nut> = vec![];
    if dk { for (i, l) in l {
        let sai = || format!("Dòng {i}: cần dạng P(A) = 0,3 hoặc P(B|A) = 0,6"); let q = l.strip_prefix(['P', 'p']).map(str::trim_start).and_then(|q| q.strip_prefix('(')).ok_or_else(sai)?; let (q, p) = q.rsplit_once('=').ok_or_else(sai)?; let q = q.trim().strip_suffix(')').ok_or_else(sai)?; let p = Q::doc(p).filter(|p| p.a >= 0 && p.a <= p.b).ok_or(format!("Dòng {i}: xác suất phải từ 0 đến 1"))?; let (x, d) = q.split_once(['|', '/']).unwrap_or((q, "")); let x = ten_chuan(x); if x.is_empty() { return Err(sai()); }
        let mut v = &mut goc; let mut duong = vec![]; for k in d.split([',', '∩', '&']).map(str::trim).filter(|k| !k.is_empty()) { let k = ten_chuan(k); // P(C|AB): A rồi B
            if k.trim_end_matches('\'').len() > 1 && k.chars().all(|c| c.is_ascii_uppercase() || c == '\'') { for c in k.chars() { if c == '\'' { if let Some(q) = duong.last_mut() { let q: &mut String = q; q.push(c); } } else { duong.push(c.to_string()); } } } else { duong.push(k); } }
        for k in &duong { v = &mut tim(v, k).ok_or(format!("Dòng {i}: chưa có xác suất của {k}"))?.con; } if v.iter().any(|n| n.ten == x) { return Err(format!("Dòng {i}: xác suất của {x} đã có")); } if duong.len() > 3 { return Err("Tối đa 4 tầng".into()); } v.push(Nut { ten: x, p: Some(p), con: vec![] });
    } } else {
        let mut tang: Vec<Vec<Nut>> = vec![]; for (i, l) in l { let mut v = vec![]; for q in l.split(';').map(str::trim).filter(|q| !q.is_empty()) { let (t, p) = match q.rsplit_once(':') { Some((t, p)) => (t, Some(Q::doc(p).filter(|p| p.a <= p.b).ok_or(format!("Dòng {i}: xác suất phải từ 0 đến 1"))?)), None => (q, None) }; v.push(Nut { ten: ten_chuan(t), p, con: vec![] }); } if v.is_empty() { continue; } if v.iter().any(|n| n.p.is_some() != v[0].p.is_some()) { return Err(format!("Dòng {i}: có nhánh thiếu xác suất")); } if v[0].p.is_none() && v.len() == 1 { return Err(format!("Dòng {i}: cần ít nhất hai nhánh, cách nhau bởi dấu ;")); } tang.push(v); }
        if tang.iter().any(|v| v[0].p.is_some() != tang[0][0].p.is_some()) { return Err("Có tầng thiếu xác suất".into()); } if tang.len() > 4 { return Err("Tối đa 4 tầng".into()); } for t in &mut tang { du(t, "")?; } if tang.iter().map(|v| v.len()).product::<usize>() > 32 { return Err("Tối đa 32 nhánh cuối".into()); } for mut t in tang.into_iter().rev() { for n in &mut t { n.con = goc.clone(); } goc = t; }
    }
    if goc.is_empty() { return Err("Nhập P(A) = 0,3 hoặc mỗi dòng một tầng, ví dụ S; N".into()); } du(&mut goc, " đầu tiên")?; if la(&goc) > 32 { return Err("Tối đa 32 nhánh cuối".into()); } Ok(Cay { goc, tp, dk })
}
/// Đường đi tới các nhánh cuối.
fn duong<'a>(v: &'a [Nut], q: &mut Vec<&'a Nut>, o: &mut Vec<Vec<&'a Nut>>) { for n in v { q.push(n); if n.con.is_empty() { o.push(q.clone()); } else { duong(&n.con, q, o); } q.pop(); } }
impl Cay {
    pub fn cuoi(&self) -> Vec<Vec<&Nut>> { let mut o = vec![]; duong(&self.goc, &mut vec![], &mut o); o }
    fn tich(&self, d: &[&Nut]) -> Q { d.iter().fold(Q::new(1, 1), |s, n| s.nhan(n.p.unwrap_or(Q::new(1, 1)))) }
    fn tich_tex(&self, d: &[&Nut]) -> String { d.iter().filter_map(|n| n.p).map(|p| p.tex(self.tp)).collect::<Vec<_>>().join("\\cdot ") }
    fn ket(&self, d: &[&Nut]) -> String {
        let ngan = d.iter().all(|n| n.ten.chars().count() <= 2 && !n.ten.contains(' ') || chu_toan(&n.ten)); let ten: String = d.iter().map(|n| ten_toan(&n.ten)).collect(); if d[0].p.is_none() { return if ngan { format!("${ten}$") } else { String::new() }; } let p = self.tich(d).tex(self.tp); let t = if d.len() > 1 { format!("{}={p}", self.tich_tex(d)) } else { p }; if ngan { format!("$P({ten})={t}$") } else { format!("${t}$") }
    }
    /// Công thức xác suất toàn phần và Bayes cho cây hai tầng.
    fn loi(&self) -> Vec<String> {
        let mut o = vec![]; if !self.dk { return o; } let c = self.cuoi(); if c.iter().any(|d| d.len() != 2) { return o; } let mut da: Vec<&str> = vec![]; for d in &c { let y = &d[1].ten[..]; if da.contains(&y) || y.ends_with('\'') { continue; } da.push(y); let v: Vec<&Vec<&Nut>> = c.iter().filter(|e| e[1].ten == y).collect(); if v.len() < 2 { continue; }
            let p = v.iter().fold(Q::new(0, 1), |s, e| s.cong(self.tich(e))); let b = ten_toan(y); o.push(format!("$P({b})={}={}$", v.iter().map(|e| self.tich_tex(e)).collect::<Vec<_>>().join("+"), p.tex(self.tp))); if p.a == 0 { continue; }
            for e in v.iter().filter(|e| !e[0].ten.ends_with('\'')) { let a = ten_toan(&e[0].ten); let t = self.tich(e); let k = Q::new(t.a * p.b, t.b * p.a); let ab = if chu_toan(&e[0].ten) && chu_toan(y) { format!("{a}{b}") } else { format!("{a}\\cap {b}") }; o.push(format!("$P({a}\\mid {b})=\\dfrac{{P({ab})}}{{P({b})}}=\\dfrac{{{}}}{{{}}}{}$", t.tex(self.tp), p.tex(self.tp), if self.tp && t.b != 1 || k.b == 1 { format!("={}", k.tex(self.tp)) } else { format!("={}", k.tex(false)) })); } } o
    }
}
fn ve_cay(c: &Cay, v: &mut Ve) -> P {
    let n = la(&c.goc); let cao = if c.goc[0].p.is_none() { if n > 12 { 34.0 } else { 46.0 } } else if n > 12 { 46.0 } else { 66.0 }; let z = 24.0; let nhan = |t: &str| if chu_toan(t) { format!("${}$", ten_toan(t)) } else if let Some(b) = t.strip_suffix('\'') { format!("$\\overline{{\\text{{{}}}}}$", thuong(b)) } else { thuong(t) };
    fn sau<'a>(v: &'a [Nut], t: usize, r: &mut Vec<Vec<&'a str>>) { for n in v { if r.len() <= t { r.push(vec![]); } r[t].push(&n.ten); sau(&n.con, t + 1, r); } } let mut r = vec![]; sau(&c.goc, 0, &mut r); let w: Vec<f32> = r.iter().map(|q| q.iter().map(|t| rong(&nhan(t), z)).fold(0.0, f32::max)).collect(); let dai = 150.0; let mut cot = vec![dai]; for i in 0..w.len() { cot.push(cot[i] + w[i] + 18.0 + dai); } let phai = cot[w.len() - 1] + w[w.len() - 1] + 30.0; let mut rx = phai;
    struct B<'a> { cot: &'a [f32], cao: f32, tp: bool } fn di(b: &B, ns: &[Nut], t: usize, tu: Option<f32>, i: &mut usize, v: &mut Ve, nhan: &dyn Fn(&str) -> String, ws: &mut dyn FnMut(&mut Ve, usize, f32)) -> f32 {
        // chỗ của các nhánh con trước, rồi mới kẻ từ nút cha
        let mut ys = vec![]; for n in ns { let x = b.cot[t] + rong(&nhan(&n.ten), 24.0) + 9.0; let y = if n.con.is_empty() { let y = b.cao * (*i as f32 + 0.5); ws(v, *i, y); *i += 1; y } else { di(b, &n.con, t + 1, Some(x), i, v, nhan, ws) }; ys.push(y); } let g = (ys[0] + ys[ys.len() - 1]) / 2.0; let x0 = tu.unwrap_or(0.0);
        for (n, y) in ns.iter().zip(&ys) { let x = b.cot[t]; v.chu(&nhan(&n.ten), [x, *y], 24.0, 0.0); v.ke(&[[x0, g], [x - 9.0, *y]], 0.8, 0); if let Some(p) = n.p { let d = (y - g) / (x - 9.0 - x0); let k = 0.56; let m = [x0 + (x - 9.0 - x0) * k, g + (y - g) * k]; let s = format!("${}$", p.tex(b.tp)); let e = 17.0 + d.abs() * rong(&s, 19.0) / 2.0 + if s.contains("frac") { 8.0 } else { 0.0 }; v.chu(&s, [m[0], m[1] + if *y > g + 1.0 { e } else { -e }], 19.0, 0.5); } } g
    }
    let ket: Vec<String> = c.cuoi().iter().map(|d| c.ket(d)).collect(); let mut i = 0; di(&B { cot: &cot, cao, tp: c.tp }, &c.goc, 0, None, &mut i, v, &nhan, &mut |v, i, y| { if !ket[i].is_empty() { v.chu(&ket[i], [phai, y], 22.0, 0.0); rx = rx.max(phai + rong(&ket[i], 22.0)); } }); [rx, cao * n as f32]
}

// ---- biểu đồ Ven ----
/// Vùng của biểu đồ: bit thứ `m` là phần nằm trong đúng những tập có mặt trong `m`; m = 0 là phần nằm ngoài mọi tập.
#[derive(Debug, Clone)]
pub struct Ven { pub tap: Vec<char>, pub u: Option<char>, /// số phần tử từng vùng, vùng chưa đủ dữ kiện thì trống
    pub so: Vec<Option<f64>>, pub pt: Vec<Vec<String>>, pub gach: u32, pub hoi: Vec<(String, u32)>, pub trong: bool }
struct Bt<'a> { c: Vec<char>, i: usize, tap: &'a [char], u: Option<char> }
impl Bt<'_> {
    fn het(&self) -> u32 { (1u32 << (1 << self.tap.len())) - 1 }
    fn tong(&mut self) -> Option<u32> { let mut a = self.mot()?; while let Some(&c) = self.c.get(self.i) { if !"∩∪\\".contains(c) { break; } self.i += 1; let b = self.mot()?; a = match c { '∩' => a & b, '∪' => a | b, _ => a & !b }; } Some(a) }
    fn mot(&mut self) -> Option<u32> { let c = *self.c.get(self.i)?; self.i += 1; let mut a = if c == '(' { let a = self.tong()?; if self.c.get(self.i) != Some(&')') { return None; } self.i += 1; a } else if Some(c) == self.u { self.het() } else { let k = self.tap.iter().position(|t| *t == c)?; (0..1u32 << self.tap.len()).filter(|m| m >> k & 1 == 1).fold(0, |s, m| s | 1 << m) }; while self.c.get(self.i) == Some(&'\'') { self.i += 1; a = self.het() & !a; } Some(a) }
}
fn chuan_tap(t: &str) -> String { let t = t.replace("giao", "∩").replace("hợp", "∪").replace("hop", "∪").replace(['&', '⋂'], "∩").replace(['⋃'], "∪").replace("∖", "\\"); t.chars().filter(|c| !c.is_whitespace()).collect() }
fn vung(t: &str, tap: &[char], u: Option<char>) -> Option<u32> { let mut b = Bt { c: chuan_tap(t).chars().collect(), i: 0, tap, u }; let v = b.tong()?; (b.i == b.c.len()).then_some(v) }
fn tap_tex(t: &str) -> String { let mut o = String::new(); let c: Vec<char> = chuan_tap(t).chars().collect(); for (i, k) in c.iter().enumerate() { match k { '∩' => o += "\\cap ", '∪' => o += "\\cup ", '\\' => o += "\\setminus ", '\'' => {} k if c.get(i + 1) == Some(&'\'') => o += &format!("\\overline{{{k}}}"), k => o.push(*k) } } o }
pub fn doc_ven(t: &str) -> R<Ven> {
    let l = dong(t); if l.is_empty() { return Err("Nhập tên các tập hợp, ví dụ A; B".into()); } let mut tap: Vec<char> = vec![]; let mut u = None;
    for (_, q) in &l { let q = q.split(['{', ':']).next().unwrap_or(""); let q = q.trim_end().strip_suffix('=').unwrap_or(q); for c in chuan_tap(q).chars().filter(|c| c.is_uppercase()) { if matches!(c, 'U' | 'E' | 'Ω') { u = Some(c); } else if !tap.contains(&c) { tap.push(c); } } }
    if tap.is_empty() { return Err("Chưa có tập hợp nào. Tên tập hợp là một chữ in hoa".into()); } if tap.len() > 3 { return Err("Tối đa 3 tập hợp".into()); } let n = 1usize << tap.len(); let mut o = Ven { tap: tap.clone(), u, so: vec![None; n], pt: vec![vec![]; n], gach: 0, hoi: vec![], trong: false }; let mut he: Vec<(u32, f64)> = vec![]; let mut phan: Vec<(u32, Vec<String>)> = vec![];
    for (i, q) in &l {
        let e = |m: &str| format!("Dòng {i}: {m}"); let doc = |t: &str| vung(t, &tap, u).ok_or(e("biểu thức tập hợp chưa đúng"));
        if let Some((a, b)) = q.split_once('⊂') { let (a, b) = (chuan_tap(a), chuan_tap(b)); if tap.len() != 2 || a.chars().ne([tap[0]]) && a.chars().ne([tap[1]]) || b.chars().ne([tap[0]]) && b.chars().ne([tap[1]]) || a == b { return Err(e("A ⊂ B chỉ dùng cho hai tập hợp")); } if a.chars().next() != Some(tap[0]) { tap.swap(0, 1); return doc_ven_con(t, tap); } o.trong = true; he.push((1 << 1, 0.0)); }
        else if let Some((a, b)) = q.split_once('{') { let a = a.trim().trim_end_matches(['=', ':']); let v: Vec<String> = b.trim_end().strip_suffix('}').ok_or(e("thiếu dấu }"))?.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(); if v.len() > 24 { return Err(e("tối đa 24 phần tử")); } let m = doc(a)?; if !(tap.iter().enumerate().any(|(k, _)| (0..n).filter(|q| q >> k & 1 == 1).fold(0u32, |s, q| s | 1 << q) == m) || u.is_some() && m == (1u32 << n) - 1) { return Err(e("chỉ liệt kê phần tử của từng tập hợp")); } phan.push((m, v)); }
        else if let Some((a, b)) = q.rsplit_once(':') { let m = doc(a)?; if b.trim() == "?" { o.hoi.push((tap_tex(a), m)); } else { he.push((m, doc_so(b).filter(|v| *v >= 0.0).ok_or(e("số phần tử chưa đúng"))?)); } }
        else if q.contains([';', ',']) || chuan_tap(q).chars().count() == 1 { if !chuan_tap(q).chars().all(|c| c.is_uppercase() || matches!(c, ';' | ',')) { return Err(e("tên tập hợp là một chữ in hoa")); } } else { o.gach |= doc(q)?; }
    }
    if u.is_none() { for q in he.iter().map(|q| q.0).chain(o.hoi.iter().map(|q| q.1)) { if q & 1 == 1 { return Err("Cần có tập U".into()); } } o.gach &= !1; }
    if !phan.is_empty() { let mut ds: Vec<String> = vec![]; for (_, v) in &phan { for x in v { if !ds.contains(x) { ds.push(x.clone()); } } } for x in ds { let mut m = 0; for k in 0..tap.len() { let t = (0..n).filter(|q| q >> k & 1 == 1).fold(0u32, |s, q| s | 1 << q); if phan.iter().any(|(q, v)| *q == t && v.contains(&x)) { m |= 1 << k; } } if o.trong && m == 1 { return Err(format!("{x} thuộc {} nhưng không thuộc {}", tap[0], tap[1])); } if m == 0 && u.is_none() { continue; } o.pt[m].push(x); } for m in 0..n { if u.is_some() || m > 0 { let t = o.pt[m].len() as f64; he.push((1 << m, t)); } } }
    giai(&he, n).map(|s| o.so = s)?; if o.u.is_none() { o.so[0] = None; } if he.iter().all(|q| q.1 == 0.0) && phan.is_empty() { o.so = vec![None; n]; } Ok(o)
}
/// A ⊂ B mà B đứng trước: đọc lại với A là tập thứ nhất.
fn doc_ven_con(t: &str, tap: Vec<char>) -> R<Ven> { let dau = format!("{}; {}\n", tap[0], tap[1]); if t.starts_with(&dau) { return Err("A ⊂ B chưa đúng".into()); } doc_ven(&(dau + t)) }
/// Giải hệ: tổng số phần tử của các vùng trong mỗi mặt nạ. Vùng nào tính được thì có số.
fn giai(he: &[(u32, f64)], n: usize) -> R<Vec<Option<f64>>> {
    let mut a: Vec<Vec<f64>> = he.iter().map(|(m, v)| (0..n).map(|i| (m >> i & 1) as f64).chain([*v]).collect()).collect(); let mut r = 0; let mut cot = vec![];
    for c in 0..n { let Some(p) = (r..a.len()).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs())).filter(|p| a[*p][c].abs() > 1e-9) else { continue }; a.swap(r, p); let k = a[r][c]; for x in &mut a[r] { *x /= k; } for i in 0..a.len() { if i != r { let k = a[i][c]; if k != 0.0 { let d = a[r].clone(); for (x, y) in a[i].iter_mut().zip(d) { *x -= k * y; } } } } cot.push(c); r += 1; }
    if a[r..].iter().any(|q| q[n].abs() > 1e-6) { return Err("Số liệu mâu thuẫn".into()); } let mut o = vec![None; n]; for (i, c) in cot.iter().enumerate() { if (0..n).all(|j| j == *c || a[i][j].abs() < 1e-9) { let v = a[i][n]; if v < -1e-6 { return Err("Số liệu mâu thuẫn: có phần ra số âm".into()); } o[*c] = Some((v * 1e6).round() / 1e6); } } Ok(o)
}
impl Ven {
    fn tron(&self) -> Vec<(P, f32)> { let d = if self.u.is_some() { [46.0, 44.0] } else { [8.0, 34.0] }; let c = |x: f32, y: f32| [x + d[0], y + d[1]]; match (self.tap.len(), self.trong) { (1, _) => vec![(c(140.0, 140.0), 140.0)], (2, true) => vec![(c(190.0, 190.0), 80.0), (c(175.0, 165.0), 165.0)], (2, _) => vec![(c(140.0, 140.0), 140.0), (c(310.0, 140.0), 140.0)], _ => vec![(c(140.0, 140.0), 140.0), (c(310.0, 140.0), 140.0), (c(225.0, 287.0), 140.0)] } }
    fn kho(&self) -> P { let t = self.tron(); let (x, y) = t.iter().fold((0.0f32, 0.0f32), |s, (c, r)| (s.0.max(c[0] + r), s.1.max(c[1] + r))); let u = self.u.is_some(); [x + if u { 46.0 } else { 8.0 }, y + if u { 38.0 } else { 8.0 }] }
    /// Điểm này nằm trong vùng nào.
    pub fn tai(&self, p: P) -> Option<u32> { let z = self.kho(); let m = self.tron().iter().enumerate().filter(|(_, (c, r))| (p[0] - c[0]).hypot(p[1] - c[1]) < *r).fold(0, |s, (i, _)| s | 1 << i); (m > 0 || self.u.is_some() && p[0] > 0.0 && p[1] > 0.0 && p[0] < z[0] && p[1] < z[1]).then_some(m) }
    /// Chỗ viết tên từng tập hợp.
    fn cho_ten(&self) -> Vec<P> { let t = self.tron(); t.iter().enumerate().map(|(i, (c, r))| { let g: f32 = if self.trong && i == 0 { -1.571 } else if t.len() == 3 && i == 2 { 0.72 } else if i == 0 { -2.25 } else { -0.9 }; let e = if self.trong && i == 0 { r - 17.0 } else { r + 24.0 }; [c[0] + e * g.cos(), c[1] + e * g.sin()] }).collect() }
    /// Chỗ rộng nhất của một vùng.
    fn giua(&self, m: u32) -> Option<(P, f32)> { let z = self.kho(); let t = self.tron(); let ten = self.cho_ten(); let mut b: Option<(P, f32)> = None; for i in 1..60 { for j in 1..60 { let p = [z[0] * i as f32 / 60.0, z[1] * j as f32 / 60.0]; if self.tai(p) != Some(m) { continue; } let mut d = t.iter().map(|(c, r)| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs()).fold(f32::MAX, f32::min); if self.u.is_some() { d = d.min(p[0]).min(p[1]).min(z[0] - p[0]).min(z[1] - p[1]); } for q in &ten { d = d.min((p[0] - q[0]).hypot(p[1] - q[1]) * 0.6); } if b.is_none_or(|q| d > q.1 + 0.01) { b = Some((p, d)); } } } b }
    fn ve(&self, them: u32, v: &mut Ve) -> P {
        let z = self.kho(); let t = self.tron(); let mut hop: Vec<[f32; 4]> = vec![]; if let Some(u) = self.u { v.khung([0.0, 0.0, z[0], z[1]], 0.85); v.chu(&format!("${u}$"), [z[0] - 22.0, 22.0], 26.0, 0.5); hop.push([z[0] - 40.0, 6.0, z[0] - 6.0, 40.0]); } for (c, r) in &t { v.tron(*c, [*r; 2], [0.0, std::f32::consts::TAU], 1.0, 0); }
        // tên tập ở phía ngoài, chếch lên trên
        for (i, p) in self.cho_ten().into_iter().enumerate() { v.chu(&format!("${}$", self.tap[i]), p, 28.0, 0.5); hop.push([p[0] - 15.0, p[1] - 17.0, p[0] + 15.0, p[1] + 17.0]); }
        for m in 0..self.so.len() as u32 { if m == 0 && self.u.is_none() { continue; } let Some((p, d)) = self.giua(m) else { continue }; let v2: Vec<String> = if !self.pt[m as usize].is_empty() { let k = ((d * 1.7 / 34.0).floor() as usize).clamp(1, 5).max((self.pt[m as usize].len() as f32).sqrt().ceil() as usize); self.pt[m as usize].chunks(k).map(|c| c.iter().map(|s| if doc_so(s).is_some() || s.chars().count() == 1 { format!("${}$", s.replace(',', "{,}")) } else { thuong(s) }).collect::<Vec<_>>().join(";\\ ")).collect() } else if let Some(s) = self.so[m as usize].filter(|s| self.pt.iter().all(|q| q.is_empty()) && !(self.trong && m == 1 && *s == 0.0)) { vec![format!("${}$", sx(s))] } else { continue };
            let zz = if self.pt[m as usize].is_empty() { 28.0 } else { 24.0 }; let n = v2.len() as f32; for (i, s) in v2.iter().enumerate() { let y = p[1] + (i as f32 - (n - 1.0) / 2.0) * 32.0; let w = rong(s, zz) / 2.0; v.chu(s, [p[0], y], zz, 0.5); hop.push([p[0] - w - 7.0, y - 16.0, p[0] + w + 7.0, y + 16.0]); } }
        let g = self.gach ^ them; if g != 0 { self.to(g, &t, z, &hop, v); } z
    }
    /// Gạch các vùng trong mặt nạ `g`, chừa chỗ có chữ.
    fn to(&self, g: u32, t: &[(P, f32)], z: P, hop: &[[f32; 4]], v: &mut Ve) {
        let h = std::f32::consts::FRAC_1_SQRT_2; let gap = 15.0; let n = ((z[0] + z[1]) * h / gap) as i32; let b = (0.42f32).max(0.95 / v.pen.base);
        for i in 1..=n { let c = i as f32 * gap; let at = |s: f32| [c * h + s * h, c * h - s * h]; let mut k = vec![-900.0f32, 900.0]; // đường gạch chếch 45°, cắt các đường tròn và khung chữ
            for (o, r) in t { let q = (o[0] - o[1]) * h; let d = (o[0] + o[1]) * h - c; if d.abs() < *r { let e = (r * r - d * d).sqrt(); k.extend([q - e, q + e]); } } for r in hop.iter().chain([&[0.0, 0.0, z[0], z[1]]]) { k.extend([r[0] / h - c, r[2] / h - c, c - r[1] / h, c - r[3] / h]); } k.sort_by(f32::total_cmp);
            let mut mo: Option<f32> = None; for w in k.windows(2) { let p = at((w[0] + w[1]) / 2.0); let trong = w[1] - w[0] > 1e-3 && self.tai(p).is_some_and(|m| g >> m & 1 == 1) && !hop.iter().any(|r| p[0] > r[0] && p[0] < r[2] && p[1] > r[1] && p[1] < r[3]); if w[1] - w[0] <= 1e-3 { continue; } if trong { mo.get_or_insert(w[0]); } else if let Some(a) = mo.take() { if w[0] - a > 7.0 { v.ke(&[at(a + 2.0), at(w[0] - 2.0)], b, 0); } } } }
    }
    fn loi(&self) -> Vec<String> { self.hoi.iter().map(|(t, m)| match (0..self.so.len()).filter(|i| m >> i & 1 == 1).map(|i| self.so[i]).sum::<Option<f64>>() { Some(s) => format!("$n({t})={}$", sx(s)), None => format!("$n({t})$: chưa đủ dữ kiện") }).collect() }
}

// ---- dùng chung ----
/// Đọc thử số liệu, sai thì trả về lời nhắc.
pub fn thu(loai: u32, t: &str) -> R<()> { match loai { COT => doc_cot(t).map(|_| ()), NHOM => doc_nhom(t).map(|_| ()), HOP => doc_hop(t).map(|_| ()), CAY => doc_cay(t).map(|_| ()), _ => doc_ven(t).map(|_| ()) } }
/// Vẽ hình, trả về khổ của nó khi chưa phóng.
pub fn ve(loai: u32, t: &str, co: u32, v: &mut Ve) -> P { match loai { COT => doc_cot(t).map(|c| ve_cot(&c, v)), NHOM => doc_nhom(t).map(|c| ve_nhom(&c, v)), HOP => doc_hop(t).map(|c| ve_hop(&c, v)), CAY => doc_cay(t).map(|c| ve_cay(&c, v)), _ => doc_ven(t).map(|c| c.ve(co, v)) }.unwrap_or([0.0; 2]) }
/// Các dòng kết quả đi kèm hình.
pub fn loi(loai: u32, t: &str) -> Vec<String> {
    match loai { NHOM => doc_nhom(t).map(|c| loi_dac(&c.dac(), true)).unwrap_or_default(), CAY => doc_cay(t).map(|c| c.loi()).unwrap_or_default(), VEN => doc_ven(t).map(|c| c.loi()).unwrap_or_default(),
        HOP => doc_hop(t).map(|m| if m.len() == 1 { let mut l = loi_dac(&m[0].dac(), true); let b = m[0].la(); if !b.is_empty() { l.push(format!("Giá trị bất thường: ${}$", b.iter().map(|x| lam_tron(*x, 2).0).collect::<Vec<_>>().join(";\\ "))); } l } else { m.iter().map(|q| { let d = q.dac(); format!("{}: $\\overline{{x}}{},\\ \\Delta_Q{},\\ s{}$", if q.ten.is_empty() { "Mẫu".into() } else { thuong(&q.ten) }, bang(d.tb), bang(d.q[2] - d.q[0]), bang(d.s2.sqrt())) }).collect() }).unwrap_or_default(), _ => vec![] }
}
const Z: f32 = 26.0;
/// Khổ của hình và của phần kết quả.
pub fn kho(loai: u32, t: &str, pen: Pen) -> (P, P) { let mut v = Ve::new(pen, 1.0, [0.0; 2]); let a = ve(loai, t, 0, &mut v); let l = loi(loai, t); (a, if l.is_empty() { [0.0; 2] } else { crate::oxyz_lenh::viet(&l, Z, pen).1 }) }
/// Chỗ viết kết quả, tính từ điểm neo: bên phải hình, hết chỗ thì xuống dưới.
fn cho_loi(x: f32, a: P, b: P, k: f32) -> P { if x + a[0] * k + 50.0 + b[0] > PAGE_W - 15.0 { [0.0, a[1] * k + 26.0] } else { [a[0] * k + 50.0, ((a[1] * k - b[1]) / 2.0).max(0.0)] } }
fn kho_k(loai: u32, t: &str, pen: Pen, k: f32) -> P { let (a, _) = kho(loai, t, pen); let l = loi(loai, t); if l.is_empty() { return [a[0] * k, a[1] * k]; } let b = crate::oxyz_lenh::viet(&l, Z * k, pen).1; let c = cho_loi(if a[0] * k + 50.0 + b[0] > PAGE_W - 80.0 { PAGE_W } else { 0.0 }, a, b, k); [(a[0] * k).max(c[0] + b[0]), (a[1] * k).max(c[1] + b[1])] }
/// Độ phóng khi đặt mới: chữ to bằng chữ viết trên bảng, hình dài quá thì để nhỏ.
fn phong(loai: u32, t: &str, pen: Pen) -> f32 { if loai == VEN { 1.1 } else if kho_k(loai, t, pen, 1.25)[0] < PAGE_W - 300.0 { 1.25 } else { 1.0 } }
/// Khổ cả hình lẫn kết quả khi đặt mới.
pub fn kho_ca(loai: u32, t: &str, pen: Pen) -> P { kho_k(loai, t, pen, phong(loai, t, pen)) }
fn chep(g: &mut Geo, t: &str) -> u32 { g.tx.iter().position(|q| q == t).unwrap_or_else(|| { g.tx.push(t.into()); g.tx.len() - 1 }) as u32 }
/// Đặt một hình mới, góc trên trái ở `at`.
pub fn dat(g: &mut Geo, loai: u32, t: &str, at: P, pen: Pen) -> u32 { let x = chep(g, t); let k = phong(loai, t, pen); let a = g.push(K::Free, [0; 4], at, pen); g.n[a as usize].vis = false; let i = g.push(K::Bd, [a, x, loai, 0], [k, 0.0], pen); if !loi(loai, t).is_empty() { g.push(K::Bd, [a, x, loai | LOI, 0], [k, 0.0], pen); } i }
/// Đổi số liệu của hình có sẵn.
pub fn sua(g: &mut Geo, id: u32, t: &str) { let x = chep(g, t); let n = g.n[id as usize].clone(); let co = !loi(n.i[2], t).is_empty(); let phu = phan_loi(g, id); g.n[id as usize].i[1] = x; g.n[id as usize].i[3] = 0; match phu { Some(p) => { g.n[p as usize].i[1] = x; if !co { g.n[p as usize].vis = false; } } None => if co { let k = g.push(K::Bd, [n.i[0], x, n.i[2] | LOI, 0], n.f, n.pen); g.n[k as usize].vis = true; } } }
/// Phần kết quả của một hình.
pub fn phan_loi(g: &Geo, id: u32) -> Option<u32> { let n = &g.n[id as usize]; g.n.iter().position(|m| m.k == K::Bd && m.i[0] == n.i[0] && m.i[2] == n.i[2] | LOI).map(|i| i as u32) }
/// Hiện hoặc ẩn phần kết quả.
pub fn bat_loi(g: &mut Geo, id: u32) -> bool { let n = g.n[id as usize].clone(); let t = g.tx[n.i[1] as usize].clone(); if loi(n.i[2], &t).is_empty() { return false; } match phan_loi(g, id) { Some(p) if g.n[p as usize].vis => g.n[p as usize].vis = false, Some(p) => { let m = &mut g.n[p as usize]; m.vis = true; m.i[1] = n.i[1]; m.f = n.f; } None => { g.push(K::Bd, [n.i[0], n.i[1], n.i[2] | LOI, 0], n.f, n.pen); } } true }
pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; if n.i[2] == LG { return lg::ve_vong(g, id, pos, out); } let Some(t) = g.tx.get(n.i[1] as usize) else { return }; let at = pos[id as usize]; let k = n.f[0].clamp(0.05, 20.0);
    if n.i[2] & LOI == 0 { let mut v = Ve::new(n.pen, k, at); ve(n.i[2], t, n.i[3], &mut v); out.extend(v.o); return; }
    let l = loi(n.i[2] & 0xff, t); let (a, _) = kho(n.i[2] & 0xff, t, n.pen); let (s, z) = crate::oxyz_lenh::viet(&l, Z * k, n.pen); let c = cho_loi(at[0], a, z, k); for mut q in s.into_iter().flatten() { for p in [&mut q.a, &mut q.b] { p[0] += at[0] + c[0]; p[1] += at[1] + c[1]; } out.push(q); }
}
/// Khung của một hình trên bảng.
pub fn khung(g: &Geo, id: u32, pos: &[P]) -> [f32; 4] { let n = &g.n[id as usize]; let p = pos[id as usize]; if n.i[2] == LG { let r = n.f[0] * 1.35; return [p[0] - r, p[1] - r, p[0] + r, p[1] + r]; } let z = g.tx.get(n.i[1] as usize).map_or([0.0; 2], |t| kho(n.i[2] & 0xff, t, n.pen).0); [p[0], p[1], p[0] + z[0] * n.f[0], p[1] + z[1] * n.f[0]] }
/// Hình nằm dưới bút, không kể đường tròn lượng giác.
pub fn tai(g: &Geo, pos: &[P], p: P) -> Option<u32> { (0..g.n.len() as u32).rev().find(|&i| { let n = &g.n[i as usize]; n.k == K::Bd && n.vis && n.i[2] < LG && { let f = khung(g, i, pos); p[0] > f[0] - 8.0 && p[0] < f[2] + 8.0 && p[1] > f[1] - 8.0 && p[1] < f[3] + 8.0 } }) }
/// Gạch hoặc bỏ gạch vùng Ven chứa điểm `p`.
pub fn cham_ven(g: &mut Geo, id: u32, pos: &[P], p: P) -> bool { let n = &g.n[id as usize]; if n.i[2] != VEN { return false; } let Some(v) = g.tx.get(n.i[1] as usize).and_then(|t| doc_ven(t).ok()) else { return false }; let (o, k) = (pos[id as usize], n.f[0]); match v.tai([(p[0] - o[0]) / k, (p[1] - o[1]) / k]) { Some(m) => { g.n[id as usize].i[3] ^= 1 << m; true } None => false } }
/// Vật của phần này nằm dưới bút, và có kéo cả hình hay không.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<(u32, bool)> { lg::cam(g, pos, p, rad).or_else(|| tichphan::cam(g, pos, p, rad).map(|i| (i, false))).or_else(|| tai(g, pos, p).map(|i| (i, true))) }
/// Hình gốc đã xóa thì phần đi kèm xóa theo.
pub fn mat(g: &Geo, i: usize) -> bool { let n = &g.n[i]; let an = |k: u32| !g.n[k as usize].vis; match n.k { K::Lg => an(n.i[0]) || an(n.i[1]), K::Tp => an(n.i[0]) || n.i[2] & tichphan::CHU != 0 && !g.n.iter().any(|m| m.k == K::Tp && m.vis && m.i[..2] == n.i[..2] && m.i[2] == n.i[2] & !tichphan::CHU), K::Bd => n.i[2] & LOI != 0 && !g.n.iter().any(|m| m.k == K::Bd && m.vis && m.i[0] == n.i[0] && m.i[2] & LOI == 0), _ => false } }

#[cfg(test)]
mod tests {
    use super::*;
    fn gan(a: f64, b: f64) { assert!((a - b).abs() < 5e-3 * (1.0 + b.abs()), "{a} khác {b}"); }
    const PEN: Pen = Pen { color: 1, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn quartiles_follow_the_textbook() {
        let q = |t: &str| doc_hop(t).unwrap()[0].dac(); let d = q("1 2 3 4 5 6 7"); assert_eq!(d.q, [2.0, 4.0, 6.0]); assert_eq!(q("8; 7; 6; 5; 4; 3; 2; 1").q, [2.5, 4.5, 6.5]); assert_eq!(q("5 6 6 7,5 8 9\n10 10").n, 8.0); assert_eq!(q("5 6 6 7 8 9 9 9").mo, [9.0]); gan(q("2 4 4 4 5 5 7 9").s2, 4.0);
        // bài đo hàm lượng canxi: 0 và 34 là giá trị bất thường
        let m = &doc_hop("0 13 14 15 16 18 20 20 34").unwrap()[0]; assert_eq!(m.la(), [0.0, 34.0]); for b in ["", "1 2 3", "1 2 a 4", "3 3 3 3"] { assert!(doc_hop(b).is_err(), "{b}"); }
    }
    #[test] fn grouped_data_matches_the_formulas() {
        // tính tay: n = 20, trung vị trong [40; 60) với 5 + 5 đứng trước... kiểm từng công thức
        let d = doc_nhom("[0; 20): 5\n[20; 40): 9\n[40; 60): 12\n[60; 80): 10\n80-100: 6").unwrap().dac(); assert_eq!(d.n, 42.0); gan(d.tb, (10.0 * 5.0 + 30.0 * 9.0 + 50.0 * 12.0 + 70.0 * 10.0 + 90.0 * 6.0) / 42.0); gan(d.q[1], 40.0 + (21.0 - 14.0) / 12.0 * 20.0); gan(d.q[0], 20.0 + (10.5 - 5.0) / 9.0 * 20.0); gan(d.q[2], 60.0 + (31.5 - 26.0) / 10.0 * 20.0); gan(d.mo[0], 40.0 + 3.0 / 5.0 * 20.0); assert_eq!(d.r, 100.0);
        assert!(doc_nhom("[0; 10): 5\n[20; 30): 4").unwrap_err().contains("liền nhau")); assert!(doc_nhom("[0; 10): 5\n[10; 30): 4").unwrap_err().contains("bằng nhau")); assert!(doc_nhom("[0; 10)").is_err());
    }
    #[test] fn trees_multiply_and_complete() {
        let c = doc_cay("P(A) = 0,3\nP(B|A) = 0,6\nP(B|A') = 0,2").unwrap(); let k = c.cuoi(); assert_eq!(k.len(), 4); assert_eq!(k.iter().map(|d| d.iter().map(|n| &n.ten[..]).collect::<String>()).collect::<Vec<_>>(), ["AB", "AB'", "A'B", "A'B'"]); assert_eq!(c.tich(&k[0]), Q::new(18, 100)); let l = c.loi(); assert!(l[0].ends_with("=0{,}32$"), "{l:?}"); assert!(l[1].contains("0{,}5625"), "{l:?}");
        let c = doc_cay("P(A) = 1/3\nP(B|A) = 1/4\nP(B|Ā) = 1/2").unwrap(); assert!(c.loi()[0].ends_with("=\\frac{5}{12}$"), "{:?}", c.loi()); assert_eq!(doc_cay("S; N\nS; N\nS; N").unwrap().cuoi().len(), 8); assert_eq!(doc_cay("Trúng: 0,7\nTrúng: 0,7").unwrap().cuoi().len(), 4); assert_eq!(doc_cay("P(A)=0,5\nP(B|A)=0,5\nP(C|AB)=0,2").unwrap().cuoi().len(), 4);
        for b in ["P(A) = 1,2", "P(B|A) = 0,5", "Đ: 0,3; X: 0,3; V: 0,3", "S", "P(A = 1"] { assert!(doc_cay(b).is_err(), "{b}"); }
    }
    #[test] fn venn_solves_the_regions() {
        let v = doc_ven("U: 40\nA: 20\nB: 15\nA ∩ B: 7\nA ∪ B: ?").unwrap(); assert_eq!(v.so, [Some(12.0), Some(13.0), Some(8.0), Some(7.0)]); assert_eq!(v.loi(), ["$n(A\\cup B)=28$"]); let v = doc_ven("A = {1; 2; 3}\nB = {3; 4}\nA \\ B").unwrap(); assert_eq!(v.pt[1], ["1", "2"]); assert_eq!(v.pt[3], ["3"]); assert_eq!(v.gach, 1 << 1);
        assert_eq!(doc_ven("A; B; C\n(A giao B) hợp C").unwrap().gach, 0b11111000); assert!(doc_ven("B; A\nA ⊂ B").unwrap().trong); assert_eq!(doc_ven("B; A\nA ⊂ B").unwrap().tap, ['A', 'B']); assert_eq!(doc_ven("A; B\nU\nA'").unwrap().gach & 1, 1);
        for b in ["A: 5\nB: 3\nA ∩ B: 4", "", "A; B; C; D", "A ∩", "A = {1; 2", "A: 5\nA: 6", "A: 3\nB: 4\nA': 2"] { assert!(doc_ven(b).is_err(), "{b}"); }
    }
    #[test] fn every_chart_stays_in_its_box() {
        for (l, t) in [(COT, "Số học sinh\nMôn: Lý; Hóa\n10A: 12; 7,5\n10B: 0; 20"), (COT, "Tốt: 45%\nKhá: 55%"), (NHOM, "[0; 5): 3\n[5; 10): 0\n[10; 15): 8"), (HOP, "10A: 5 6 7 8 9 20\n10B: 1 2 3 4"), (CAY, "P(A)=0,3\nP(B|A)=0,6\nP(B|A')=0,2"), (CAY, "Áo trắng; Áo xanh\nQuần đen; Quần nâu; Quần be"), (VEN, "U: 40\nA: 20\nB: 15\nA ∩ B: 7"), (VEN, "A = {1; 2; 3}\nB = {3; 4}\nC = {3; 5}"), (VEN, "A ⊂ B\nB \\ A")] {
            thu(l, t).unwrap(); let mut v = Ve::new(PEN, 1.0, [0.0; 2]); let z = ve(l, t, 0, &mut v); assert!(v.o.len() > 30 && z[0] < PAGE_W, "{t}"); for s in &v.o { assert!(s.a[0] > -12.0 && s.a[1] > -16.0 && s.a[0] < z[0] + 14.0 && s.a[1] < z[1] + 14.0, "{t}: {:?} ngoài {z:?}", s.a); }
            let mut g = Geo::default(); let i = dat(&mut g, l, t, [100.0, 100.0], PEN); let e = g.eval(); let mut o = vec![]; for k in 0..g.n.len() { g.build(k as u32, &e, &mut o); } assert!(o.iter().all(|s| s.a[0].is_finite())); let r = g.drag(i, [0.0; 2], [50.0, 30.0]); assert!(g.affected(&r)[i as usize]); assert_eq!(g.eval()[i as usize], [150.0, 130.0]);
        }
    }
    #[test] fn a_tap_strikes_one_region() { let mut g = Geo::default(); let i = dat(&mut g, VEN, "A; B", [0.0; 2], PEN); g.n[i as usize].f[0] = 1.0; let e = g.eval(); let n = |g: &Geo| { let mut o = vec![]; g.build(i, &g.eval(), &mut o); o.len() }; let a = n(&g); assert!(cham_ven(&mut g, i, &e, [230.0, 170.0])); assert_eq!(g.n[i as usize].i[3], 1 << 3); assert!(n(&g) > a + 40); assert!(cham_ven(&mut g, i, &e, [230.0, 170.0])); assert_eq!(n(&g), a); }
}
