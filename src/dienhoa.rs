//! Pin Galvani, dãy thế điện cực chuẩn, điện phân.
use crate::{geo::Pen, hoa, phanung::*};

/// Cặp oxi hóa – khử: dạng oxi hóa, dạng khử, số electron, E° (V), số chữ số thập phân như trong bảng sách giáo khoa Hóa học 12.
struct Cap { ox: &'static str, kh: &'static str, n: u8, e: f64, le: usize }
const fn c(ox: &'static str, kh: &'static str, n: u8, e: f64, le: usize) -> Cap { Cap { ox, kh, n, e, le } }
const CAP: [Cap; 19] = [c("Li+", "Li", 1, -3.040, 3), c("K+", "K", 1, -2.924, 3), c("Ba2+", "Ba", 2, -2.92, 2), c("Ca2+", "Ca", 2, -2.84, 2), c("Na+", "Na", 1, -2.713, 3), c("Mg2+", "Mg", 2, -2.356, 3), c("Al3+", "Al", 3, -1.676, 3), c("Zn2+", "Zn", 2, -0.762, 3), c("Cr3+", "Cr", 3, -0.74, 2), c("Fe2+", "Fe", 2, -0.44, 2),
    c("Cd2+", "Cd", 2, -0.403, 3), c("Ni2+", "Ni", 2, -0.257, 3), c("Sn2+", "Sn", 2, -0.137, 3), c("Pb2+", "Pb", 2, -0.126, 3), c("H+", "H2", 2, 0.0, 3), c("Cu2+", "Cu", 2, 0.340, 3), c("Fe3+", "Fe2+", 1, 0.771, 3), c("Ag+", "Ag", 1, 0.799, 3), c("Au3+", "Au", 3, 1.52, 2)];
#[derive(Clone)]
struct Cuc { ox: &'static str, kh: &'static str, n: i64, e: f64, le: usize }
impl Cuc {
    fn he(&self) -> i64 { if self.ox == "H+" { 2 } else { 1 } }
    fn ox(&self) -> String { if self.ox == "H+" { "2‹H+›".into() } else { format!("‹{}›", self.ox) } }
    fn oxh(&self) -> String { format!("‹{}› → {} + {}e", self.kh, self.ox(), self.n) }
    fn khu(&self) -> String { format!("{} + {}e → ‹{}›", self.ox(), self.n, self.kh) }
    fn ky(&self) -> String { format!("E°_{{{}/‹{}›}}", self.ox(), self.kh) }
}
fn tim(s: &str, n: &Nhap) -> Result<Cuc, String> {
    let t = s.trim(); let t = t.split('/').next().unwrap_or("").trim(); let t = if matches!(t, "H" | "H+" | "2H+" | "Pt") { "H2" } else { t }; let k = CAP.iter().find(|c| c.ox == t).or_else(|| CAP.iter().find(|c| c.kh == t)).ok_or_else(|| format!("Chưa có thế điện cực của {s}"))?;
    let mut o = Cuc { ox: k.ox, kh: k.kh, n: k.n as i64, e: k.e, le: k.le }; if let Some(m) = n.muc.iter().find(|m| { let a = m.0.split('/').next().unwrap_or("").trim(); a == k.kh || a == k.ox || (k.kh == "H2" && a == "H") }).filter(|m| !m.1.is_empty()) { o.e = doc_so(m.1.trim_end_matches('V'))?; if o.e.abs() > 5.0 { return Err("Thế điện cực tính bằng V".into()); } o.le = m.1.replace('.', ",").split_once(',').map_or(0, |q| q.1.chars().filter(|c| c.is_ascii_digit()).count()).clamp(2, 4); } Ok(o)
}
/// Mục đổi thế điện cực phải là một cặp có trong bảng.
fn soat(n: &Nhap) -> Result<(), String> { for m in &n.muc { let a = m.0.split('/').next().unwrap_or("").trim(); if a != "H" && !CAP.iter().any(|c| c.kh == a || c.ox == a) { return Err(format!("Không hiểu mục \"{}\"", m.0)); } } Ok(()) }
fn ucln(a: i64, b: i64) -> i64 { if b == 0 { a } else { ucln(b, a % b) } }

pub fn pin(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    soat(n)?; let s = n.dong_dau("Nhập hai điện cực, ví dụ: Zn - Cu")?; let v: Vec<&str> = s.split([' ', '-', '–', '−', '|', ',', ';']).filter(|q| !q.trim().is_empty()).collect(); if v.len() != 2 { return Err("Cần hai điện cực, ví dụ: Zn - Cu".into()); }
    let (mut a, mut k) = (tim(v[0], n)?, tim(v[1], n)?); for q in [&a, &k] { if matches!(q.kh, "Li" | "K" | "Ba" | "Ca" | "Na") { return Err(format!("{} phản ứng với nước, không dùng làm điện cực trong dung dịch", q.kh)); } if q.kh == "Fe2+" { return Err("Pin ở đây dùng điện cực kim loại hoặc điện cực hydrogen".into()); } } if a.ox == k.ox || a.e == k.e { return Err("Hai điện cực phải khác nhau".into()); } if a.e > k.e { std::mem::swap(&mut a, &mut k); }
    let mut b = Ban::moi(pen); let e = k.e - a.e; let d = a.le.max(k.le);
    for (x, q, dau) in [(0.0f32, &a, "−"), (380.0, &k, "+")] {
        let r = if x == 0.0 { 1.0f32 } else { -1.0 }; let g = |t: f32| if x == 0.0 { t } else { 580.0 - t }; // hai nửa đối xứng, cầu muối ở giữa
        b.ke(&[[x - 8.0, 118.0], [x, 128.0], [x, 330.0], [x + 200.0, 330.0], [x + 200.0, 128.0], [x + 208.0, 118.0]]); let (e0, e1) = (g(52.0), g(82.0));
        b.manh(&[[x, 186.0], [e0.min(e1), 186.0]]); let (c0, c1) = (g(134.0), g(158.0)); b.manh(&[[e0.max(e1), 186.0], [c0.min(c1).max(e0.max(e1)), 186.0]]); if x == 0.0 { b.manh(&[[c1, 186.0], [200.0, 186.0]]); } else { b.manh(&[[380.0, 186.0], [c1, 186.0]]); b.manh(&[[c0, 186.0], [e1, 186.0]]); }
        for i in 0..4 { let y = 214.0 + 26.0 * i as f32; let s = if i % 2 == 0 { 8.0 } else { 26.0 }; b.manh(&[[g(s), y], [g(s + 22.0), y]]); b.manh(&[[g(94.0 + s * 0.4), y], [g(116.0 + s * 0.4), y]]); }
        b.ke(&[[e0, 60.0], [e0, 300.0], [e1, 300.0], [e1, 60.0], [e0, 60.0]]); let m = (e0 + e1) / 2.0; b.manh(&[[m, 60.0], [m, 0.0], [290.0 - r * 42.0, 0.0]]);
        if q.kh == "H2" { b.ghi([g(20.0), 84.0], 30.0, "Pt", 0); b.mui([g(-90.0), 150.0], [g(44.0), 150.0], 0.7); b.ghi([g(-14.0), 60.0 + 64.0 - 140.0 + 100.0 + 30.0], 1.0, "", 0); b.ghi([g(-100.0), 150.0], 27.0, "‹H2› (1 bar)", if x == 0.0 { 1 } else { -1 }); for (u, y) in [(44.0, 230.0), (40.0, 262.0), (46.0, 204.0), (88.0, 246.0), (90.0, 216.0)] { let p = [g(u), y]; let v: Vec<_> = (0..=12).map(|i| { let t = i as f32 / 12.0 * std::f32::consts::TAU; [p[0] + 4.5 * t.cos(), p[1] + 4.5 * t.sin()] }).collect(); b.manh(&v); } } else { b.ghi([g(20.0), 84.0], 34.0, &format!("‹{}›", q.kh), 0); }
        b.ghi([g(20.0), 34.0], 34.0, dau, 0); b.ghi([x + 100.0, 362.0], 30.0, &format!("‹{}› 1 M", q.ox), 0); b.ghi([x + 100.0, 404.0], 29.0, if x == 0.0 { "Anode" } else { "Cathode" }, 0);
    }
    // cầu muối, vôn kế, chiều electron
    for (o, y) in [(134.0f32, 100.0f32), (158.0, 124.0)] { b.net.net(&crate::hinhmau::bo(&[[o, 292.0], [o, y], [580.0 - o, y], [580.0 - o, 292.0]], 30.0), 0.9, 0); } for x in [134.0, 422.0] { b.manh(&[[x, 292.0], [x + 24.0, 292.0]]); } b.ghi([290.0, 80.0], 27.0, "cầu muối", 0);
    b.net.net(&crate::hinhmau::cung(290.0, 0.0, 42.0, 42.0, -90.0, 270.0), 0.9, 0); b.ghi([290.0, 0.0], 34.0, "V", 0); b.mui([110.0, -22.0], [190.0, -22.0], 0.7); b.ghi([150.0, -44.0], 28.0, "e", 0); b.mui([390.0, -22.0], [470.0, -22.0], 0.7); b.ghi([430.0, -44.0], 28.0, "e", 0);
    b.y = 452.0; b.loi(0.0, &format!("Anode (−): {}", a.oxh())); b.loi(0.0, &format!("Cathode (+): {}", k.khu()));
    let g = a.n * k.n / ucln(a.n, k.n); let (p, q) = (g / a.n, g / k.n); let h = |n: i64| if n == 1 { String::new() } else { n.to_string() }; b.loi(0.0, &format!("{}‹{}› + {}‹{}› → {}‹{}› + {}‹{}›", h(p), a.kh, h(q * k.he()), k.ox, h(p * a.he()), a.ox, h(q), k.kh));
    b.loi(0.0, &format!("E°_{{pin}} = {} − {}", k.ky(), a.ky())); b.loi(0.0, &format!("= {} − {} = {} V", le(k.e, k.le), co_ngoac(&le(a.e, a.le)), le(e, d))); Ok(b.xong(""))
}

pub fn day(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    soat(n)?; let mut v: Vec<Cuc> = vec![]; for s in n.dong_dau("Nhập các kim loại")?.split([' ', ',', ';']).filter(|s| !s.is_empty()) { let q = tim(s, n)?; if !v.iter().any(|c| c.ox == q.ox) { v.push(q); } } if v.len() < 2 { return Err("Cần ít nhất hai cặp".into()); } v.sort_by(|a, b| a.e.total_cmp(&b.e));
    let mut b = Ban::moi(pen); let w = 118.0; let l = w * v.len() as f32; let h = 34.0; b.mui([20.0, 0.0], [l - 10.0, 0.0], 0.8); b.ghi([l / 2.0, -28.0], 29.0, "Tính oxi hóa tăng dần", 0);
    for (i, q) in v.iter().enumerate() { let x = w * (i as f32 + 0.5); b.ghi([x, 48.0], h, &q.ox(), 0); b.manh(&[[x - 34.0, 78.0], [x + 34.0, 78.0]]); b.ghi([x, 108.0], h, &format!("‹{}›", q.kh), 0); b.ghi([x, 156.0], 26.0, &if q.e == 0.0 { "0,000".into() } else { format!("{}{}", if q.e > 0.0 { "+" } else { "" }, le(q.e, q.le)) }, 0); }
    b.mui([20.0, 200.0], [l - 10.0, 200.0], 0.8); b.ghi([l / 2.0, 230.0], 29.0, "Tính khử giảm dần", 0); b.ghi([l + 10.0, 156.0], 26.0, "E° (V)", -1); Ok(b.xong(""))
}

// ---- điện phân ----
const ANION: [(&str, i64); 8] = [("SO4", 2), ("NO3", 1), ("OH", 1), ("Cl", 1), ("Br", 1), ("I", 1), ("F", 1), ("O", 2)];
struct Muoi { m: String, dien: i64, x: &'static str, /// số ion trong công thức
    k: [i64; 2] }
fn tach(s: &str) -> Result<Muoi, String> {
    let c = hoa::chat(s.trim())?; let loi = || format!("Chưa đọc được muối \"{}\"", s.trim()); if c.mo || c.dien != 0 || !c.he.is_empty() { return Err(loi()); } let t: String = c.thuan.clone(); let l = t.chars().take_while(|q| q.is_alphabetic()).count(); let m = c.dem.iter().map(|d| d.0.clone()).filter(|e| t.starts_with(e.as_str())).max_by_key(|e| e.len()).ok_or_else(loi)?; let _ = l;
    let mut r = &t[m.len()..]; let so_dau = |r: &mut &str| -> i64 { let k = r.bytes().take_while(|b| b.is_ascii_digit()).count(); let v = r[..k].parse().unwrap_or(1); *r = &r[k..]; v }; let a = so_dau(&mut r); let (x, d, b) = ANION.iter().find_map(|(x, d)| { if let Some(q) = r.strip_prefix('(').and_then(|q| q.strip_prefix(x)).and_then(|q| q.strip_prefix(')')) { let mut q = q; let k = so_dau(&mut q); return q.is_empty().then_some((*x, *d, k)); } let mut q = r.strip_prefix(x)?; let k = so_dau(&mut q); (q.is_empty() && (k == 1 || x.len() <= 2 && *x != "OH")).then_some((*x, *d, k)) }).ok_or_else(loi)?;
    let hoa_tri = |m: &str| match m { "Li" | "Na" | "K" | "Ag" | "H" => 1, "Al" => 3, _ => 2 }; if a < 1 || b < 1 || b * d != a * hoa_tri(&m) || ucln(a, b) != 1 { return Err(match m.as_str() { "Fe" => "Chưa có bài điện phân muối sắt".into(), _ => format!("Công thức {t} không đúng hóa trị hoặc chưa có trong bài") }); } Ok(Muoi { dien: hoa_tri(&m), m, x, k: [a, b] })
}
fn ion(m: &str, d: i64) -> String { format!("‹{m}{}+›", if d == 1 { String::new() } else { d.to_string() }) }
fn ion_am(x: &str, d: i64) -> String { format!("‹{x}{}-›", if d == 1 { String::new() } else { d.to_string() }) }
/// Kết quả ở một điện cực: bán phản ứng, chất sinh ra, số electron cho mỗi mol chất, có phải khí.
struct O { pt: String, chat: String, e: i64, khi: bool }

/// Chỗ cần kiến thức sách giáo khoa: ion nào phản ứng trước ở mỗi điện cực khi điện phân dung dịch, điện cực trơ.
fn cuc_dd(q: &Muoi) -> Result<(O, O), String> {
    let nuoc_c = || O { pt: "2‹H2O› + 2e → ‹H2^› + 2‹OH-›".into(), chat: "H2".into(), e: 2, khi: true };
    let cat = match q.m.as_str() { "Cu" | "Ag" | "Ni" => O { pt: format!("{} + {}e → ‹{}›", ion(&q.m, q.dien), q.dien, q.m), chat: q.m.clone(), e: q.dien, khi: false }, "H" => O { pt: "2‹H+› + 2e → ‹H2^›".into(), chat: "H2".into(), e: 2, khi: true }, "Li" | "Na" | "K" | "Ca" | "Ba" | "Mg" | "Al" => nuoc_c(), m => return Err(format!("Chưa có bài điện phân dung dịch muối {m}. Có: muối của Cu, Ag, Ni, Na, K, Mg, Ca, Ba, Al")) };
    let an = match q.x { "Cl" | "Br" | "I" => O { pt: format!("2‹{0}-› → ‹{0}2{1}› + 2e", q.x, if q.x == "Cl" { "^" } else { "" }), chat: format!("{}2", q.x), e: 2, khi: q.x == "Cl" }, "OH" => O { pt: "4‹OH-› → ‹O2^› + 2‹H2O› + 4e".into(), chat: "O2".into(), e: 4, khi: true }, "SO4" | "NO3" | "F" => O { pt: "2‹H2O› → ‹O2^› + 4‹H+› + 4e".into(), chat: "O2".into(), e: 4, khi: true }, _ => return Err("Oxide: dùng bài Điện phân nóng chảy".into()) }; Ok((cat, an))
}
fn tan(q: &Muoi) -> bool { let (m, x) = (q.m.as_str(), q.x); !(m == "Ag" && x != "NO3" && x != "F" || matches!(m, "Ba" | "Ca") && x == "SO4" || x == "OH" && !matches!(m, "Li" | "Na" | "K" | "Ba" | "Ca") || m == "Cu" && x == "I" || x == "F" && !matches!(m, "Na" | "K")) }
fn viet_ct(m: &str, d: i64, x: &str, e: i64) -> String { let g = ucln(d, e); let (a, b) = (e / g, d / g); let s = |n: i64| if n == 1 { String::new() } else { n.to_string() }; format!("{m}{}{}", s(a), if b == 1 { x.to_string() } else if x.len() > 1 && x != "Cl" && x != "Br" { format!("({x}){b}") } else { format!("{x}{b}") }) }

/// Bình điện phân. `mang`: có màng ngăn; `tan`: anode kim loại tan.
fn binh(b: &mut Ban, ca: &str, an: &str, k: &O, a: &O, mang: bool, a_ten: &str, duoi: &str) {
    b.ke(&[[-10.0, 90.0], [0.0, 100.0], [0.0, 340.0], [440.0, 340.0], [440.0, 100.0], [450.0, 90.0]]); let y = 160.0;
    for (x, t, dau) in [(95.0, "Cathode", "−"), (345.0, "Anode", "+")] { let w = 14.0; b.ke(&[[x - w, 60.0], [x - w, 300.0], [x + w, 300.0], [x + w, 60.0], [x - w, 60.0]]); let s = if x < 200.0 { -1.0 } else { 1.0 }; b.manh(&[[x, 60.0], [x, 0.0], [220.0 + s * 10.0, 0.0]]); b.ghi([x + s * 26.0, 34.0], 28.0, t, if s < 0.0 { 1 } else { -1 }); b.ghi([220.0 + s * 34.0, -26.0], 32.0, dau, 0); }
    // nguồn: vạch dài là cực dương, nối với anode
    b.ke(&[[230.0, -26.0], [230.0, 26.0]]); b.net.net(&[[210.0, -14.0], [210.0, 14.0]], 1.8, 0); for v in [[0.0, 81.0], [109.0, 331.0], [359.0, 440.0]] { b.manh(&[[v[0], y], [v[1], y]]); }
    for (r, y) in [190.0, 316.0].into_iter().enumerate() { for v in [[12.0, 66.0], [126.0, 176.0], [262.0, 314.0], [374.0, 428.0]] { let o = r as f32 * 10.0; b.manh(&[[v[0] + o, y], [v[1] - 14.0 + o, y]]); } }
    if mang { b.net.net(&[[220.0, 110.0], [220.0, 340.0]], 0.8, 1); b.ghi([220.0, 80.0], 25.0, "màng ngăn", 0); }
    b.ghi([168.0, 224.0], 28.0, ca, 0); b.mui([192.0, 250.0], [124.0, 250.0], 0.7); b.ghi([274.0, 262.0], 28.0, an, 0); b.mui([248.0, 288.0], [318.0, 288.0], 0.7);
    for (x, o, s) in [(95.0f32, k, -1.0f32), (345.0, a, 1.0)] {
        if o.khi { for (dx, y) in [(24.0, 280.0), (30.0, 246.0), (23.0, 214.0), (31.0, 184.0)] { b.net.net(&crate::hinhmau::cung(x + s * dx, y, 5.0, 5.0, -90.0, 270.0), 0.55, 0); } b.mui([x + s * 38.0, 142.0], [x + s * 38.0, 104.0], 0.7); }
        else if !o.chat.is_empty() { for i in 0..9 { let y = 176.0 + 14.0 * i as f32; b.net.cham([x + s * 19.0, y], 4.0); } }
        if !o.chat.is_empty() { let p = if o.khi { [x + s * 56.0, 122.0] } else { [x + s * 150.0, 226.0] }; if !o.khi { b.manh(&[[x + s * 27.0, 226.0], [x + s * 112.0, 226.0]]); } b.ghi(if o.khi { [x + s * 112.0, 122.0] } else { p }, 30.0, &format!("‹{}›", o.chat), if s < 0.0 { 1 } else { -1 }); }
    }
    if !a_ten.is_empty() { b.ghi([480.0, 72.0], 26.0, a_ten, -1); } b.ghi([220.0, 374.0], 28.0, duoi, 0); b.y = 418.0;
}
fn khoi(c: &str) -> f64 { let f = |e: &str| match e { "Ba" => 137.0, _ => hoa::NT.iter().find(|n| n.0 == e).map_or(0.0, |n| n.1 as f64) }; hoa::chat(c).map(|c| c.dem.iter().map(|d| f(&d.0) * d.1 as f64).sum()).unwrap_or(0.0) }
/// Lượng chất theo biểu thức n = It/F (F = 96 500 C/mol), thể tích khí ở đkc 24,79 L/mol.
fn faraday(b: &mut Ban, n: &Nhap, o: &[&O]) -> Result<bool, String> {
    let (i, t) = match (n.so(&["i"])?, n.so(&["t"])?) { (Some(i), Some(t)) if i > 0.0 && t > 0.0 => (i, t), (None, None) => return Ok(false), (Some(_), Some(_)) => return Err("I và t phải dương".into()), _ => return Err("Nhập cả I (A) và t (s)".into()) };
    let ne = i * t / 96500.0; b.loi_ps(0.0, &[Manh::C("n_{e} =".into()), Manh::Ps("I⋅t".into(), "F".into()), Manh::C("=".into()), Manh::Ps(format!("{}⋅{}", so(i, 4), so(t, 2)), "96500".into()), Manh::C(format!("= {} mol", nghia(ne, 3)))]);
    for o in o.iter().filter(|o| !o.chat.is_empty()) { let v = ne / o.e as f64; let (kq, dv) = if o.khi { (format!("V = {}⋅24,79 = {}", nghia(v, 3), nghia(v * 24.79, 3)), " L (đkc)") } else { let m = khoi(&o.chat); (format!("m = {}⋅{} = {}", nghia(v, 3), so(m, 1), nghia(v * m, 3)), " g") }; b.loi(0.0, &format!("n_{{‹{}›}} = {} mol; {kq}{dv}", o.chat, if o.e == 1 { format!("n_{{e}} = {}", nghia(v, 3)) } else { format!("n_{{e}}/{} = {}", o.e, nghia(v, 3)) })); } Ok(true)
}

pub fn dung_dich(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["anode", "anot", "mangngan", "i", "t"])?; let s = n.dong_dau("Nhập chất điện li, ví dụ: CuSO4")?; let q = tach(s)?; let ct = viet_ct(&q.m, q.dien, q.x, ANION.iter().find(|a| a.0 == q.x).unwrap().1); if !tan(&q) { return Err(format!("{ct} ít tan hoặc không tồn tại trong dung dịch")); } if q.m == "H" && q.x == "NO3" { return Err("Chưa có bài điện phân dung dịch HNO3".into()); } if q.m == "H" && q.x == "OH" { return Err("Nhập chất điện li, ví dụ: CuSO4".into()); }
    let (k, mut a) = cuc_dd(&q)?; let anode = n.lay(&["anode", "anot"]).unwrap_or("trơ").trim().to_string(); let tro = matches!(gon(&anode).as_str(), "tro" | "c" | "pt" | "graphite" | "thanchi");
    if !tro { if anode != q.m || k.khi { return Err(format!("Anode tan: chỉ có khi anode là kim loại của muối, ví dụ CuSO4 với anode Cu. Còn lại nhập: trơ")); } a = O { pt: format!("‹{}› → {} + {}e", q.m, ion(&q.m, q.dien), q.dien), chat: String::new(), e: q.dien, khi: false }; }
    let mang = match n.lay(&["mangngan"]).map(gon).as_deref() { None => true, Some("co") => true, Some("khong") => false, _ => return Err("Màng ngăn: có hoặc không".into()) }; let hal = tro && matches!(q.x, "Cl" | "Br" | "I") && k.pt.contains("OH"); if hal && !mang && !(q.x == "Cl" && matches!(q.m.as_str(), "Na" | "K")) { return Err("Không màng ngăn: chỉ có bài NaCl, KCl (nước Javel)".into()); }
    if hal && !mang { a.chat.clear(); a.khi = false; } // Cl2 phản ứng hết với NaOH, không thoát ra
    let mut b = Ban::moi(pen); let ax = ANION.iter().find(|a| a.0 == q.x).unwrap().1; binh(&mut b, &ion(&q.m, q.dien), &ion_am(q.x, ax), &k, &a, hal && mang, &if tro { String::new() } else { format!("anode bằng ‹{}›", q.m) }, &format!("dung dịch ‹{ct}›"));
    b.loi(0.0, &format!("Cathode (−): {}", k.pt)); b.loi(0.0, &format!("Anode (+): {}", a.pt));
    if !tro { b.loi(0.0, &format!("‹{0}› tan ở anode, bám vào cathode. Nồng độ {1} không đổi.", q.m, ion(&q.m, q.dien))); }
    else { let x2 = format!("{}2{}", q.x, if a.khi { "^" } else { "" }); let base = viet_ct(&q.m, q.dien, "OH", 1); let base = if matches!(q.m.as_str(), "Mg" | "Al") { format!("{base}v") } else { base }; let kl = !k.khi; let acid = if q.x == "SO4" { "H2SO4" } else if q.x == "NO3" { "HNO3" } else { "HF" };
        let pt = if hal && !mang { b.pt(0.0, "", &format!("{} + 2{base} -> {ct} + {}ClO + H2O", "Cl2", q.m))?; format!("{ct} + H2O ->[đpdd][không màng ngăn] {}ClO + H2^", q.m) } else if hal { format!("{ct} + H2O ->[đpdd][có màng ngăn] {base} + {x2} + H2^") } else if a.chat != "O2" { format!("{ct} ->[đpdd] {}{} + {x2}", k.chat, if k.khi { "^" } else { "" }) } else if kl { format!("{ct} + H2O ->[đpdd] {} + O2^ + {acid}", k.chat) } else { "H2O ->[điện phân] H2^ + O2^".into() }; b.pt(0.0, "", &pt)?; }
    let co = faraday(&mut b, n, &[&k, &a])?; let giu = !k.khi || q.x == "Cl" || q.x == "Br" || q.x == "I"; Ok(b.xong(if co && giu && tro { "Lượng chất tính khi muối vẫn còn trong dung dịch" } else { "" }))
}
pub fn nong_chay(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["i", "t"])?; let q = tach(n.dong_dau("Nhập chất nóng chảy, ví dụ: NaCl")?)?; let ax = ANION.iter().find(|a| a.0 == q.x).unwrap().1; let ct = viet_ct(&q.m, q.dien, q.x, ax); let co = match q.x { "Cl" | "Br" | "I" | "F" => matches!(q.m.as_str(), "Li" | "Na" | "K" | "Mg" | "Ca" | "Ba"), "OH" => matches!(q.m.as_str(), "Li" | "Na" | "K"), "O" => q.m == "Al", _ => false }; if !co { return Err(format!("Chưa có bài điện phân nóng chảy {ct}. Có: muối halide, hydroxide của kim loại nhóm IA, IIA và Al2O3")); }
    let k = O { pt: format!("{} + {}e → ‹{}›", ion(&q.m, q.dien), q.dien, q.m), chat: q.m.clone(), e: q.dien, khi: false }; let a = match q.x { "OH" => O { pt: "4‹OH-› → ‹O2^› + 2‹H2O› + 4e".into(), chat: "O2".into(), e: 4, khi: true }, "O" => O { pt: "2‹O2-› → ‹O2^› + 4e".into(), chat: "O2".into(), e: 4, khi: true }, x => O { pt: format!("2‹{x}-› → ‹{x}2^› + 2e"), chat: format!("{x}2"), e: 2, khi: true } };
    let mut b = Ban::moi(pen); binh(&mut b, &ion(&q.m, q.dien), &ion_am(q.x, ax), &k, &a, false, "", &if q.x == "O" { "‹Al2O3› nóng chảy trong cryolite".to_string() } else { format!("‹{ct}› nóng chảy") }); b.loi(0.0, &format!("Cathode (−): {}", k.pt)); b.loi(0.0, &format!("Anode (+): {}", a.pt));
    b.pt(0.0, "", &match q.x { "OH" => format!("{ct} ->[đpnc] {} + O2^ + H2O", q.m), "O" => "Al2O3 ->[đpnc][cryolite] Al + O2^".into(), x => format!("{ct} ->[đpnc] {} + {x}2^", q.m) })?; faraday(&mut b, n, &[&k, &a])?; let _ = q.k; Ok(b.xong(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn doc_muoi() { for (s, m, d, x, k) in [("CuSO4", "Cu", 2, "SO4", [1, 1]), ("AgNO3", "Ag", 1, "NO3", [1, 1]), ("Al2O3", "Al", 3, "O", [2, 3]), ("MgCl2", "Mg", 2, "Cl", [1, 2]), ("Ni(NO3)2", "Ni", 2, "NO3", [1, 2]), ("Na2SO4", "Na", 1, "SO4", [2, 1]), ("H2SO4", "H", 1, "SO4", [2, 1]), ("KOH", "K", 1, "OH", [1, 1]), ("Al2(SO4)3", "Al", 3, "SO4", [2, 3])] { let q = tach(s).unwrap_or_else(|e| panic!("{s}: {e}")); assert_eq!((q.m.as_str(), q.dien, q.x, q.k), (m, d, x, k), "{s}"); assert_eq!(viet_ct(&q.m, q.dien, q.x, ANION.iter().find(|a| a.0 == q.x).unwrap().1), s); } for s in ["CuSO", "NaCl2", "Cu", "", "CO2", "FeCl3", "2NaCl", "Na2Cl2"] { assert!(tach(s).is_err(), "{s}"); } }
    /// Mọi phương trình tổng tự cân bằng được, không có lời nhắc sai.
    #[test] fn moi_muoi() { for s in ["CuSO4", "CuCl2", "Cu(NO3)2", "AgNO3", "NiSO4", "NaCl", "KBr", "KI", "CaCl2", "MgCl2", "AlCl3", "Na2SO4", "KNO3", "HCl", "H2SO4", "NaOH", "MgSO4", "NaF"] { assert!(dung(11, s, PEN).is_ok(), "{s}"); let q = tach(s).unwrap(); let (k, a) = cuc_dd(&q).unwrap(); for t in [&k.pt, &a.pt] { can(t); } } assert!(dung(11, "NaCl\nMàng ngăn: không", PEN).is_ok()); assert!(dung(11, "CuSO4\nAnode: Cu\nI: 2\nt: 965", PEN).is_ok());
        for s in ["NaCl", "KCl", "MgCl2", "CaCl2", "Al2O3", "NaOH", "KBr", "BaCl2"] { assert!(dung(12, s, PEN).is_ok(), "{s}"); } for s in ["AgCl", "BaSO4", "ZnSO4", "FeSO4", "Cu(OH)2", "CuI2", "HNO3"] { assert!(dung(11, s, PEN).is_err(), "{s}"); } for s in ["CuSO4", "AlCl3", "CuCl2"] { assert!(dung(12, s, PEN).is_err(), "{s}"); } }
    /// Bán phản ứng phải cân bằng nguyên tố và điện tích.
    fn can(s: &str) { let mut dem: std::collections::HashMap<String, i64> = Default::default(); let mut q = 0; for (v, k) in s.split('→').zip([1i64, -1]) { for t in v.split(" + ") { let t = t.trim(); let (h, r) = t.split_at(t.find(|c: char| !c.is_ascii_digit()).unwrap()); let h: i64 = h.parse().unwrap_or(1) * k; if r == "e" { q -= h; continue; } let c = hoa::chat(r.trim_matches(['‹', '›'])).unwrap(); q += h * c.dien; for (e, n) in c.dem { *dem.entry(e).or_default() += h * n; } } } assert!(q == 0 && dem.values().all(|v| *v == 0), "{s}: {q} {dem:?}"); }
    #[test] fn ban_phan_ung() { let n = Nhap { dau: vec![], muc: vec![] }; for c in &CAP { let q = tim(c.ox, &n).unwrap(); can(&q.oxh()); can(&q.khu()); } assert!(CAP.windows(2).all(|w| w[0].e < w[1].e)); let z = tim("Zn", &n).unwrap(); let c = tim("Cu", &n).unwrap(); assert!((c.e - z.e - 1.102).abs() < 1e-9); }
}
