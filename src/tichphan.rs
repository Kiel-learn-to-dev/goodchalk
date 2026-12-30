//! Ứng dụng tích phân trên hệ trục: diện tích hình phẳng và khối tròn xoay quanh trục Ox.
//! Nút `K::Tp`: `i` = [hệ trục, chỗ của đề bài trong `tx`, loại], `f` = [hoành độ mặt cắt, 1 khi đang hiện mặt cắt]; phần công thức thì `f` là độ lệch chỗ viết.
use crate::{bieudo::Ve, dothi::{self, Ham, Moc}, geo::{Geo, Pen, K, P}, oxyz_lenh, Seg, PAGE_W};
use std::rc::Rc;

pub const DT: u32 = 0; pub const XOAY: u32 = 1; /// phần công thức viết cạnh hệ trục
pub const CHU: u32 = 0x100;

#[derive(Debug)]
pub struct Tp { /// chuỗi của từng hàm số, để vẽ đồ thị; hàm thứ hai trống khi là trục Ox
    pub chuoi: Vec<String>, f: Ham, g: Option<Ham>, pub a: f64, pub b: f64, /// chỗ hai đồ thị cắt nhau trong khoảng (a; b)
    pub cat: Vec<f64>, pub s: f64, pub v: Option<f64> }

/// Tích phân trên [a; b], chịu được đạo hàm vô hạn ở hai đầu như √x.
fn tich(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let (c, r) = ((a + b) / 2.0, (b - a) / 2.0); let h = 1.0 / 32.0; let mut s = 0.0; for k in -130..=130 { let t = k as f64 * h; let u = std::f64::consts::FRAC_PI_2 * t.sinh(); let w = std::f64::consts::FRAC_PI_2 * t.cosh() / u.cosh().powi(2); let x = u.tanh(); if w < 1e-18 || 1.0 - x.abs() < 1e-16 { continue; } let y = f(c + r * x); if y.is_finite() { s += w * y; } } s * r * h
}
pub fn doc(t: &str) -> Result<Tp, String> {
    let mut chuoi: Vec<String> = vec![]; let mut can: Vec<f64> = vec![]; let mut doan = None;
    for (i, l) in t.split(['\n']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        let e = |m: &str| format!("Dòng {}: {m}", i + 1); let s: String = l.chars().filter(|c| !c.is_whitespace()).collect(); if let Some(q) = s.strip_prefix("x=") { let h = dothi::doc(q).map_err(e)?; if q.contains('x') || q.contains('y') { return Err(e("cần dạng x = 1")); } can.push(h.tai(0.0)); continue; }
        if s.starts_with('[') { let h = dothi::doc(&format!("0{s}")).map_err(e)?; doan = h.doan; continue; } if matches!(&s.to_lowercase()[..], "ox" | "trụcox" | "trụchoành") { chuoi.push("0".into()); continue; } let h = dothi::doc(l).map_err(e)?; if h.doan.is_some() { if doan.is_some() && doan != h.doan { return Err(e("hai đoạn khác nhau")); } doan = h.doan; } // bỏ đoạn khỏi chuỗi để đồ thị vẽ hết khung
        let s = if h.doan.is_some() { let k = s.rfind('[').or_else(|| s.rfind('(')).unwrap_or(s.len()); s[..k].trim_end_matches(['∈', 'x']).to_string() } else { s }; let s = if dothi::doc(&s).is_ok() { s } else { let k = l.rfind('[').unwrap_or(l.len()); l[..k].trim().to_string() }; dothi::doc(&s).map_err(e)?; chuoi.push(s);
    }
    if chuoi.is_empty() { return Err("Nhập hàm số, ví dụ y = x^2".into()); } if chuoi.len() > 2 { return Err("Tối đa hai đồ thị".into()); } can.sort_by(f64::total_cmp); can.dedup(); if can.len() > 2 || can.iter().any(|c| !c.is_finite()) { return Err("Chỉ nhập hai cận".into()); }
    let than = |s: &str| s.split_once('=').map_or(s.to_string(), |q| q.1.to_string()); let khong = |s: &str| { let h = dothi::doc(s).unwrap(); [0.37, 1.9, -2.3].iter().all(|x| h.tai(*x) == 0.0) }; if chuoi.len() == 2 && khong(&chuoi[0]) { chuoi.swap(0, 1); } if chuoi.len() == 2 && khong(&chuoi[1]) { chuoi.pop(); } if chuoi.len() == 1 && khong(&chuoi[0]) { return Err("Hàm số bằng 0".into()); }
    let f = dothi::doc(&chuoi[0])?; let g = chuoi.get(1).map(|s| dothi::doc(s)).transpose()?; let hieu = match chuoi.get(1) { Some(g) => format!("({})-({})", than(&chuoi[0]), than(g)), None => than(&chuoi[0]) }; if let ([a, b], None) = (&can[..], doan) { doan = Some((*a, *b)); }
    let hs = dothi::doc(&match doan { Some((a, b)) => format!("{hieu}[{a:.13};{b:.13}]"), None => hieu })?; let ks = hs.khao_sat(); let mut nut: Vec<f64> = ks.nghiem.clone(); for x in mep(&hs) { if !nut.iter().any(|y| (x - y).abs() < 1e-6) { nut.push(x); } } nut.sort_by(f64::total_cmp);
    let (a, b) = match doan { Some(d) => d, None => { if ks.wave { return Err("Đồ thị cắt nhau vô số lần, thêm hai cận".into()); } let mut v = nut.clone(); v.extend(&can); v.sort_by(f64::total_cmp); v.dedup_by(|x, y| (*x - *y).abs() < 1e-7); if v.len() < 2 { return Err("Chưa đủ hai cận, thêm dòng x = 0 hoặc đoạn [0; 2]".into()); } // cho một cận thì lấy tới giao điểm gần nhất
        if let [c] = can[..] { let i = v.iter().position(|x| (x - c).abs() < 1e-7).unwrap(); if i + 1 < v.len() && i > 0 { return Err("Miền chưa rõ, nhập đủ hai cận".into()); } if i == 0 { (v[0], v[1]) } else { (v[i - 1], v[i]) } } else { (v[0], v[v.len() - 1]) } } };
    let kg = |x: f64| g.as_ref().map_or(0.0, |g| g.tai(x)); let xa = |x: f64| x > a + 1e-7 && x < b - 1e-7; for i in 0..=400 { let x = a + (b - a) * (i as f64 / 400.0).clamp(1e-7, 1.0 - 1e-7); if !(f.tai(x) - kg(x)).is_finite() || (f.tai(x)).abs().max(kg(x).abs()) > 1e6 { return Err("Hàm số phải liên tục trên đoạn lấy tích phân".into()); } } if ks.dung.iter().any(|x| *x > a - 1e-7 && *x < b + 1e-7) || ks.moc.iter().any(|m| m.1 == Moc::Ho && xa(m.0)) { return Err("Hàm số phải liên tục trên đoạn lấy tích phân".into()); }
    let cat: Vec<f64> = nut.into_iter().filter(|x| xa(*x)).collect(); let mut moc = vec![a]; moc.extend(ks.moc.iter().map(|m| m.0).chain(cat.iter().copied()).filter(|x| xa(*x))); moc.push(b); moc.sort_by(f64::total_cmp); let tong = |h: &dyn Fn(f64) -> f64| moc.windows(2).filter(|w| w[1] > w[0]).map(|w| tich(h, w[0], w[1])).sum::<f64>(); let s = tong(&|x| (f.tai(x) - kg(x)).abs());
    // miền nằm hai phía của Ox thì quay lên chồng nhau, sách không xét
    let mot = (0..=400).all(|i| { let x = a + (b - a) * i as f64 / 400.0; !(f.tai(x) * kg(x) < -1e-9) }); let v = mot.then(|| std::f64::consts::PI * tong(&|x| (f.tai(x).powi(2) - kg(x).powi(2)).abs())); Ok(Tp { chuoi, f, g, a, b, cat, s, v })
}
/// Chỗ hàm số bằng 0 ngay ở mép tập xác định, như √x tại 0.
fn mep(h: &Ham) -> Vec<f64> {
    let co = |x: f64| h.tai(x).is_finite(); let mut o = vec![]; for i in -600..600 { let (mut a, mut b) = (i as f64 / 10.0, (i + 1) as f64 / 10.0); let trai = co(a); if trai == co(b) { continue; }
        for _ in 0..80 { let c = (a + b) / 2.0; if co(c) == trai { a = c; } else { b = c; } } let x = if trai { a } else { b }; let r = (x * 60.0).round() / 60.0; let x = if (x - r).abs() < 1e-9 { r } else { x }; if h.tai(x).abs() < 1e-5 { o.push(x); } } o
}
/// Kết quả nhớ lại theo đề bài, để kéo hệ trục không phải tính lại.
pub fn nho(t: &str) -> Option<Rc<Tp>> { thread_local! { static M: std::cell::RefCell<std::collections::HashMap<String, Option<Rc<Tp>>>> = Default::default(); } M.with(|m| { let mut m = m.borrow_mut(); if m.len() > 100 { m.clear(); } m.entry(t.into()).or_insert_with(|| doc(t).ok().map(Rc::new)).clone() }) }

// ---- viết số đúng ----
fn hop(p: f64, q: u32, c: &str) -> String { let s = if p < 0.0 { "-" } else { "" }; let p = p.abs(); let t = if p == 1.0 && !c.is_empty() { c.to_string() } else { format!("{p}{c}") }; if q == 1 { format!("{s}{t}") } else { format!("{s}\\dfrac{{{t}}}{{{q}}}") } }
fn huu_ti(v: f64, most: u32) -> Option<(f64, u32)> { (1..=most).find_map(|q| { let p = (v * q as f64).round(); ((v - p / q as f64).abs() < 2e-11 * (1.0 + v.abs()) && p.abs() < 1e6).then_some((p, q)) }) }
/// Viết đúng một số: phân số, căn, bội của π, tổng với ln, e. Không ra thì `None`.
pub fn dung_so(v: f64) -> Option<String> {
    use std::f64::consts::{E, PI}; if v.abs() < 1e-12 { return Some("0".into()); } if let Some((p, q)) = huu_ti(v, 400) { return Some(hop(p, q, "")); } if let Some((p, q)) = huu_ti(v / PI, 200) { return Some(hop(p, q, "\\pi")); } for n in [2, 3, 5, 6, 7, 10] { if let Some((p, q)) = huu_ti(v / (n as f64).sqrt(), 60) { return Some(hop(p, q, &format!("\\sqrt{{{n}}}"))); } }
    let c = [(2f64.ln(), "\\ln 2"), (3f64.ln(), "\\ln 3"), (5f64.ln(), "\\ln 5"), (E, "e"), (1.0 / E, "e^{-1}"), (E * E, "e^2"), (E.powi(-2), "e^{-2}"), (E.powi(3), "e^3"), (2f64.sqrt(), "\\sqrt{2}"), (3f64.sqrt(), "\\sqrt{3}"), (5f64.sqrt(), "\\sqrt{5}"), (PI, "\\pi"), (PI * PI, "\\pi^2")];
    for (x, t) in c { for q in 1..=8u32 { for p in 1..=40 { let k = p as f64 / q as f64; if (2..=q).any(|d| q % d == 0 && p % d == 0) { continue; } for s in [1.0, -1.0] { if let Some((a, b)) = huu_ti(v - s * k * x, 12) { let m = hop(k * q as f64, q, t); return Some(if a == 0.0 { format!("{}{m}", if s < 0.0 { "-" } else { "" }) } else if s > 0.0 && a < 0.0 { format!("{m}{}", hop(a, b, "")) } else { format!("{}{}{m}", hop(a, b, ""), if s > 0.0 { "+" } else { "-" }) }); } } } } } None
}
fn bang(v: f64) -> String { match dung_so(v) { Some(s) => format!("={s}"), None => format!("\\approx {}", format!("{}", (v * 100.0).round() / 100.0).replace('.', "{,}")) } }
fn can_so(v: f64) -> String { dung_so(v).map_or_else(|| format!("{}", (v * 100.0).round() / 100.0).replace('.', "{,}"), |s| s.replace("dfrac", "frac")) }
impl Tp {
    /// Hàm nào nằm trên trên cả đoạn: 1 là hàm thứ nhất, -1 là hàm thứ hai, 0 là đổi chỗ.
    fn tren(&self, h: &dyn Fn(f64) -> f64) -> i32 { let (mut a, mut b) = (false, false); for i in 1..200 { let v = h(self.a + (self.b - self.a) * i as f64 / 200.0); if v > 1e-9 { a = true; } if v < -1e-9 { b = true; } } if a && b { 0 } else if b { -1 } else { 1 } }
    fn gx(&self, x: f64) -> f64 { self.g.as_ref().map_or(0.0, |g| g.tai(x)) }
    pub fn loi(&self, loai: u32) -> Vec<String> {
        let tp = format!("\\int_{{{}}}^{{{}}}", can_so(self.a), can_so(self.b)); let f = self.f.tex(); let g = self.g.as_ref().map(|g| g.tex()); let don = |t: &str| !t.chars().skip(1).any(|c| matches!(c, '+' | '-')) && !t.starts_with('-'); let ng = |t: &str| if don(t) { t.to_string() } else { format!("\\left({t}\\right)") };
        if loai == DT { let d = match &g { Some(g) => format!("{f}-{}", ng(g)), None => f.clone() }; let mut o = vec![format!("$S={tp}\\left|{d}\\right|dx$")];
            // bỏ dấu giá trị tuyệt đối khi biết hàm nào nằm trên
            match self.tren(&|x| self.f.tai(x) - self.gx(x)) { 0 => {} s => { let d = match (&g, s) { (Some(g), 1) => format!("\\left({f}-{}\\right)", ng(g)), (Some(g), _) => format!("\\left({g}-{}\\right)", ng(&f)), (None, 1) => ng(&f), _ => format!("\\left(-{}\\right)", ng(&f)) }; o.push(format!("$S={tp}{d}\\,dx$")); } } if self.cat.len() == 1 { let c = can_so(self.cat[0]); let q = |a: &str, b: &str| format!("\\left|\\int_{{{a}}}^{{{b}}}{}\\,dx\\right|", if g.is_some() { format!("\\left({d}\\right)") } else { ng(&f) }); o.push(format!("$S={}+{}$", q(&can_so(self.a), &c), q(&c, &can_so(self.b)))); } o.push(format!("$S{}$", bang(self.s))); return o; }
        let Some(v) = self.v else { return vec![] }; let bp = |t: &str| if t == "x" { "x^2".to_string() } else { format!("\\left({t}\\right)^2") }; let d = match &g { None => bp(&f), Some(g) => { let s = self.tren(&|x| self.f.tai(x).powi(2) - self.gx(x).powi(2)); let (a, b) = if s < 0 { (bp(g), bp(&f)) } else { (bp(&f), bp(g)) }; if s == 0 { format!("\\left|{a}-{b}\\right|") } else { format!("\\left[{a}-{b}\\right]") } } };
        let r = v / std::f64::consts::PI; let kq = match dung_so(v) { Some(s) => format!("={s}"), None => match dung_so(r) { Some(s) => format!("=\\pi\\left({s}\\right)\\approx {}", format!("{}", (v * 100.0).round() / 100.0).replace('.', "{,}")), None => bang(v) } }; vec![format!("$V=\\pi {tp}{d}\\,dx$"), format!("$V{kq}$")]
    }
    /// Vùng nhỏ nhất chứa hình: x từ, x đến, y từ, y đến; có cả trục hoành.
    pub fn vung(&self, loai: u32) -> [f32; 4] { let (mut a, mut b) = (0.0f64, 0.0f64); for i in 0..=200 { let x = self.a + (self.b - self.a) * (i as f64 / 200.0).clamp(1e-7, 1.0 - 1e-7); for y in [self.f.tai(x), self.gx(x)] { a = a.min(y); b = b.max(y); if loai == XOAY { a = a.min(-y); b = b.max(-y); } } } [self.a as f32, self.b as f32, a as f32, b as f32] }
    /// Các hàm số để chọn khung hệ trục vừa hình; khối tròn xoay thì tính cả phần đối xứng.
    pub fn khung(&self, loai: u32) -> Vec<(Ham, dothi::KhaoSat)> { let mut o = vec![]; for s in &self.chuoi { let t = s.split_once('=').map_or(&s[..], |q| q.1); for d in if loai == XOAY { &["", "-"][..] } else { &[""][..] } { if let Ok(h) = dothi::doc(&format!("{d}({t})[{:.9};{:.9}]", self.a, self.b)) { let k = h.khao_sat(); o.push((h, k)); } } } o }
}

/// Khung hệ trục vừa với hình: trái, phải, dưới, trên theo đơn vị bảng, bước chia hai trục, cỡ một vạch.
pub fn truc(q: &Tp, loai: u32) -> ([f32; 4], [f32; 2], f32) { let (f, s) = dothi::khung(&q.khung(loai));
    // miền hẹp thì phóng to gấp đôi cho dễ nhìn
    let r = q.vung(loai).map(|v| v as f64); let (xa, xb, ya, yb) = (r[0].min(0.0), r[1].max(0.0), r[2], r[3]);
    if xb - xa <= 2.5 && yb - ya <= 4.0 { return ([xa - 1.0, xb + 1.0, ya - 0.8, yb + 1.0].map(|x| (x * 110.0) as f32), [1.0; 2], 110.0); } let k = 55.0f64.min(1000.0 / (f[1] - f[0])).min(880.0 / (f[3] - f[2])); (f.map(|x| (x * k) as f32), [s[0] as f32, s[1] as f32], k as f32) }

// ---- dựng ----
fn vao(g: &mut Geo, t: &str) -> u32 { g.tx.iter().position(|q| q == t).unwrap_or_else(|| { g.tx.push(t.into()); g.tx.len() - 1 }) as u32 }
/// Thêm hình vào hệ trục: đồ thị nào chưa có thì vẽ, rồi tới miền hoặc khối, rồi công thức.
pub fn dat(g: &mut Geo, ax: u32, t: &str, loai: u32, line: u8, pen: Pen) -> Result<u32, String> {
    let q = nho(t).ok_or("Hàm số chưa đúng")?; if loai == XOAY && q.v.is_none() { return Err("Hình phẳng phải nằm về một phía của trục Ox".into()); }
    for s in &q.chuoi { let x = vao(g, s); if !g.n.iter().any(|n| n.k == K::Func && n.vis && n.i[0] == ax && n.f[0] == 0.0 && n.i[1] == x) { let i = g.push(K::Func, [ax, x, 0, 0], [0.0; 2], pen); g.n[i as usize].line = line; } }
    let x = vao(g, t); let pos = g.eval(); let mut y = 0.0; for n in &g.n { if n.k == K::Tp && n.vis && n.i[0] == ax && n.i[2] & CHU != 0 { if let Some(q) = g.tx.get(n.i[1] as usize).and_then(|t| nho(t)) { y += oxyz_lenh::viet(&q.loi(n.i[2] & 0xff), Z, pen).1[1] + 16.0; } } } let _ = pos;
    let i = g.push(K::Tp, [ax, x, loai, 0], [((q.a + q.b) / 2.0) as f32, 0.0], pen); g.push(K::Tp, [ax, x, loai | CHU, 0], [0.0, y], pen); Ok(i)
}
const Z: f32 = 34.0;
fn cho_chu(g: &Geo, id: u32, pos: &[P]) -> Option<(P, P, Vec<Vec<Seg>>)> { let n = &g.n[id as usize]; let q = nho(g.tx.get(n.i[1] as usize)?)?; let (s, z) = oxyz_lenh::viet(&q.loi(n.i[2] & 0xff), Z, n.pen); let f = g.frame(n.i[0], pos); let p = if f[2] + 40.0 + z[0] < PAGE_W - 10.0 { [f[2] + 40.0, f[1] + 20.0] } else if f[0] - 40.0 - z[0] > 5.0 { [f[0] - 40.0 - z[0], f[1] + 20.0] } else { [f[0].max(15.0).min((PAGE_W - 10.0 - z[0]).max(15.0)), f[3] + 24.0] }; Some(([p[0] + n.f[0], p[1] + n.f[1]], z, s)) }
pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; let ax = n.i[0]; if g.n[ax as usize].k != K::Axes { return; } if n.i[2] & CHU != 0 { if let Some((p, _, s)) = cho_chu(g, id, pos) { for mut q in s.into_iter().flatten() { for e in [&mut q.a, &mut q.b] { e[0] += p[0]; e[1] += p[1]; } out.push(q); } } return; }
    let Some(q) = g.tx.get(n.i[1] as usize).and_then(|t| nho(t)) else { return }; let fr = g.frame(ax, pos); let at = |x: f64, y: f64| g.at_value(ax, [x as f32, y as f32], pos); let mut v = Ve::new(n.pen, 1.0, [0.0; 2]); let o = at(0.0, 0.0); let (xa, xb) = (at(q.a, 0.0)[0], at(q.b, 0.0)[0]); let ga = |x: f32| g.value(ax, [x, 0.0], pos)[0] as f64; let fy = |x: f64| at(0.0, q.f.tai(x).clamp(-1e6, 1e6))[1]; let gy = |x: f64| at(0.0, q.gx(x).clamp(-1e6, 1e6))[1]; let (lo, hi) = (fr[1] + 4.0, fr[3] - 2.0);
    let lx = xa.max(fr[0]); let rx = xb.min(fr[2]); if rx - lx < 2.0 { return; }
    // gạch chéo miền giữa hai đường, dò từng vạch chếch 45°
    let gap = 17.0; let b = 0.42f32.max(0.95 / n.pen.base); let dem = ((rx - lx) / 2.0) as usize + 2; let bien: Vec<(f32, f32)> = (0..=dem).map(|i| { let x = lx + (rx - lx) * i as f32 / dem as f32; let t = ga(x).clamp(q.a, q.b); let (a, b) = (fy(t), gy(t)); if a.is_finite() && b.is_finite() { (a.min(b).max(lo), a.max(b).min(hi)) } else { (0.0, 0.0) } }).collect(); let trong = |x: f32, y: f32| { let u = ((x - lx) / (rx - lx) * dem as f32).clamp(0.0, dem as f32 - 0.001); let i = u as usize; let k = u - i as f32; let (p, r) = (bien[i], bien[i + 1]); x >= lx && x <= rx && y > p.0 + (r.0 - p.0) * k && y < p.1 + (r.1 - p.1) * k };
    let (y0, y1) = bien.iter().fold((f32::MAX, f32::MIN), |s, q| (s.0.min(q.0), s.1.max(q.1))); let c0 = ((lx + y0) / gap).floor() as i32; let c1 = ((rx + y1) / gap).ceil() as i32; for k in c0..=c1 { let c = k as f32 * gap; let (s, e) = (lx.max(c - y1), rx.min(c - y0)); if e <= s { continue; } let m = ((e - s) / 1.5).ceil() as i32; let mut mo: Option<f32> = None; for i in 0..=m + 1 { let x = s + (e - s) * i as f32 / m as f32; let t = i <= m && trong(x, c - x); if t { mo.get_or_insert(x); } else if let Some(a) = mo.take() { let z = x - 1.5; if z - a > 4.0 { v.ke(&[[a + 1.0, c - a - 1.0], [z - 1.0, c - z + 1.0]], b, 0); } } } }
    for (t, x) in [(q.a, xa), (q.b, xb)] { if x < fr[0] || x > fr[2] { continue; } let (a, b) = (fy(t).clamp(lo, hi), gy(t).clamp(lo, hi)); if a.is_finite() && b.is_finite() && (a - b).abs() > 3.0 && n.i[2] == DT { v.ke(&[[x, a], [x, b]], 0.9, 0); } // từ miền dóng xuống trục hoành
        let gan = if (a - o[1]).abs() < (b - o[1]).abs() { a } else { b }; if gan.is_finite() && (a - o[1]) * (b - o[1]) > 1.0 && (gan - o[1]).abs() > 8.0 { v.ke(&[[x, gan], [x, o[1]]], 0.6, 1); } let st = g.steps(ax)[0] as f64; if ((t / st) - (t / st).round()).abs() > 1e-6 { let e = if a.min(b) < o[1] - 2.0 { 24.0 } else { -24.0 }; v.ke(&[[x, o[1] - 5.0], [x, o[1] + 5.0]], 0.6, 0); v.chu(&format!("${}$", can_so(t)), [x, o[1] + e], 22.0, 0.5); } }
    if n.i[2] == XOAY {
        let m = 160usize.max(((rx - lx) / 5.0) as usize); for h in 0..if q.g.is_some() { 2 } else { 1 } { let f = |x: f64| if h == 0 { q.f.tai(x) } else { q.gx(x) }; let trong = q.g.is_some() && { let c = (q.a + q.b) / 2.0; let e = f(c).abs(); e < q.f.tai(c).abs().max(q.gx(c).abs()) - 1e-9 }; // nét của mặt trong bị che
            let mut r: Vec<P> = vec![]; for i in 0..=m { let t = q.a + (q.b - q.a) * i as f64 / m as f64; let p = at(t, -f(t.clamp(q.a + 1e-9 * (q.b - q.a), q.b - 1e-9 * (q.b - q.a)))); if p[1].is_finite() && p[1] > lo && p[1] < hi && p[0] >= fr[0] && p[0] <= fr[2] { r.push(p); } else { if r.len() > 1 { v.ke(&r, 1.0, trong as u8); } r.clear(); } } if r.len() > 1 { v.ke(&r, 1.0, trong as u8); }
            for (t, phai) in [(q.a, false), (q.b, true)] { mat_cat(&mut v, at(t, 0.0), (at(0.0, f(t))[1] - o[1]).abs(), if phai { 2 } else if trong { 0 } else { 1 }, 0.9, fr); } }
        if n.f[1] > 0.0 { let t = (n.f[0] as f64).clamp(q.a, q.b); let p = at(t, 0.0); let (r1, r2) = ((fy(t) - o[1]).abs(), (gy(t) - o[1]).abs()); mat_cat(&mut v, p, r1.max(r2), 1, 1.1, fr); if r1.min(r2) > 2.0 { mat_cat(&mut v, p, r1.min(r2), 1, 1.0, fr); } if r1.max(r2) > 3.0 { let y = o[1] - r1.max(r2); v.ke(&[[p[0], o[1] - r1.min(r2)], [p[0], y]], 1.3, 0); } }
    }
    out.extend(v.o);
}
fn beo(r: f32) -> f32 { (r * 0.24).min(34.0) }
/// Vòng tròn nhìn nghiêng tại một chỗ trên trục: 2 thấy cả vòng, 1 thấy nửa trái, 0 khuất cả.
fn mat_cat(v: &mut Ve, c: P, r: f32, thay: u8, w: f32, fr: [f32; 4]) { use std::f32::consts::PI; if !(r > 2.0) || c[0] < fr[0] || c[0] > fr[2] || c[1] - r < fr[1] - 2.0 || c[1] + r > fr[3] + 2.0 { return; } let e = [beo(r), r]; v.tron(c, e, [PI / 2.0, 1.5 * PI], w, (thay == 0) as u8); v.tron(c, e, [-PI / 2.0, PI / 2.0], w, (thay < 2) as u8); }
/// Mặt cắt đang hiện, hoặc phần công thức, nằm dưới bút.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<u32> { (0..g.n.len() as u32).rev().find(|&i| { let n = &g.n[i as usize]; if n.k != K::Tp || !n.vis { return false; } if n.i[2] & CHU != 0 { return cho_chu(g, i, pos).is_some_and(|(q, z, _)| p[0] > q[0] - 6.0 && p[0] < q[0] + z[0] + 6.0 && p[1] > q[1] - 6.0 && p[1] < q[1] + z[1]); } if n.i[2] != XOAY || n.f[1] == 0.0 { return false; } let Some(q) = g.tx.get(n.i[1] as usize).and_then(|t| nho(t)) else { return false }; let o = g.at_value(n.i[0], [n.f[0], 0.0], pos); let r = (g.at_value(n.i[0], [0.0, q.f.tai(n.f[0] as f64).abs().max(q.gx(n.f[0] as f64).abs()) as f32], pos)[1] - o[1]).abs(); (p[0] - o[0]).abs() < rad + beo(r) && (p[1] - o[1]).abs() < r + rad }) }
pub fn keo(g: &mut Geo, id: u32, to: P, d: P, pos: &[P]) { let n = &g.n[id as usize]; if n.i[2] & CHU != 0 { let f = &mut g.n[id as usize].f; f[0] += d[0]; f[1] += d[1]; return; } if let Some(q) = g.tx.get(n.i[1] as usize).and_then(|t| nho(t)) { let x = g.value(n.i[0], to, pos)[0]; g.n[id as usize].f[0] = x.clamp(q.a as f32, q.b as f32); } }

#[cfg(test)]
mod tests {
    use super::*; use crate::{geo::{axes_at, Snap}, Feel}; use std::f64::consts::PI;
    fn s(t: &str) -> f64 { doc(t).unwrap().s } fn v(t: &str) -> f64 { doc(t).unwrap().v.unwrap() }
    #[test] fn areas_and_volumes() {
        for (t, k) in [("y=x^(2)\ny=x+2", 4.5), ("x^2\n[0;3]", 9.0), ("y=x^3-x", 0.5), ("sin x [0; 2π]", 4.0), ("x^2-4x+3\nx=0\nx=3", 8.0 / 3.0), ("√x\ny=0\nx=4", 16.0 / 3.0), ("e^x\nx=0\nx=1", 1f64.exp() - 1.0), ("1/x [1; 2]", 2f64.ln()), ("abs(x)\ny=2", 4.0), ("y=0\ny=4-x^2", 32.0 / 3.0)] { let k: f64 = k; assert!((s(t) - k).abs() < 1e-10, "{t}: {}", s(t)); }
        for (t, k) in [("√x\nx=0\nx=4", 8.0 * PI), ("x^2\ny=x", 2.0 * PI / 15.0), ("√(4-x^2)", 32.0 * PI / 3.0), ("sin x [0; π]", PI * PI / 2.0), ("2 [0; 3]", 12.0 * PI)] { assert!((v(t) - k).abs() < 1e-9, "{t}: {}", v(t)); } assert!(doc("x\n-x^2-1 [1; 2]").unwrap().v.is_none());
        for b in ["", "1/x [-1; 1]", "x^2+1", "sin x", "x\nx^2\nx^3", "ln x [-1; 2]", "0", "tan x [0; 2]"] { assert!(doc(b).is_err(), "{b}"); }
    }
    #[test] fn exact_numbers() { for (x, k) in [(4.5, "\\dfrac{9}{2}"), (2.0 * PI / 15.0, "\\dfrac{2\\pi}{15}"), (1f64.exp() - 1.0, "e-1"), (2f64.ln(), "\\ln 2"), (4.0 * 2f64.sqrt() / 3.0, "\\dfrac{4\\sqrt{2}}{3}"), (PI * PI / 2.0, "\\dfrac{\\pi^2}{2}"), (1.5 - 2f64.ln(), "\\dfrac{3}{2}-\\ln 2")] { assert_eq!(dung_so(x).as_deref(), Some(k)); } assert_eq!(dung_so(0.123456789012), None); }
    #[test] fn formulas_name_the_upper_curve() { let l = doc("y=x^2\ny=x+2").unwrap().loi(DT); assert!(l[1].contains("x+2-x^{2}") && l.last().unwrap().contains("\\dfrac{9}{2}"), "{l:?}"); let l = doc("y=x^2\ny=x").unwrap().loi(XOAY); assert!(l[0].contains("\\left[x^2-\\left(x^{2}\\right)^2\\right]"), "{l:?}"); }
    #[test] fn drawing_stays_inside_the_frame() {
        let pen = Pen { color: 1, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } }; for (t, l) in [("y=x^2\ny=x+2", DT), ("√x\nx=0\nx=4", XOAY), ("x^2\ny=x", XOAY), ("sin x [0; 2π]", DT)] { let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [600.0, 600.0]), [-200.0, -350.0], [400.0, 300.0], 55.0, [1.0, 1.0], pen); let i = dat(&mut g, ax, t, l, 0, pen).unwrap(); g.n[i as usize].f[1] = 1.0; let p = g.eval(); let mut o = vec![]; g.build(i, &p, &mut o); assert!(o.len() > 20); for s in &o { assert!(s.a[0] > 396.0 && s.a[0] < 1004.0 && s.a[1] > 246.0 && s.a[1] < 904.0, "{t} {:?}", s.a); } let r = g.drag(i, [700.0, 600.0], [0.0; 2]); assert!(g.affected(&r)[i as usize]); g.n[ax as usize].vis = false; g.orphan(); assert!(!g.n[i as usize].vis); }
    }
}
