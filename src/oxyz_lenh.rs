//! Phép dựng và phép tính trong Oxyz, mỗi phép kèm lời giải bằng LaTeX, cùng bộ đọc lệnh gõ tay.
//! Nội dung theo chương trình Toán 12: vectơ và tọa độ, phương trình mặt phẳng, đường thẳng, mặt cầu, góc, khoảng cách, vị trí tương đối.
use crate::geo::*;
use crate::khong_gian::TOP;
use crate::oxyz::*;

type R<T> = Result<T, String>;
/// Lời giải: mỗi phần tử là một dòng LaTeX.
pub type Loi = Vec<String>;
const E: f64 = 1e-6;

// ---- viết số ----
fn frac(a: i64, b: i64) -> String { if b == 1 { a.to_string() } else if a < 0 { format!("-\\dfrac{{{}}}{{{b}}}", -a) } else { format!("\\dfrac{{{a}}}{{{b}}}") } }
/// Số đúng: nguyên, phân số, hoặc căn; không được thì làm tròn hai chữ số.
pub fn so(v: f64) -> String {
    if let Some((a, b)) = phan_so(v, 3000) { return frac(a, b); }
    if let Some((p, q)) = phan_so(v * v, 60000) { if let Some(m) = p.checked_mul(q) { let (mut k, mut r) = (1i64, m); let mut i = 2; while i * i <= r && i < 5000 { while r % (i * i) == 0 { r /= i * i; k *= i; } i += 1; } if r < 100_000 { let g = { let (mut a, mut b) = (k, q); while b != 0 { (a, b) = (b, a % b); } a }; let (k, q) = (k / g, q / g); let t = if k == 1 { format!("\\sqrt{{{r}}}") } else { format!("{k}\\sqrt{{{r}}}") }; let t = if q == 1 { t } else { format!("\\dfrac{{{t}}}{{{q}}}") }; return if v < 0.0 { format!("-{t}") } else { t }; } } }
    tron(v)
}
fn tron(v: f64) -> String { format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').replace('.', "{,}") }
fn la(v: f64) -> bool { phan_so(v, 3000).is_some() || phan_so(v * v, 60000).is_some() }
fn bang(v: f64) -> String { if la(v) { format!("= {}", so(v)) } else { format!("\\approx {}", so(v)) } }
/// Số âm nằm sau dấu nhân thì có ngoặc.
fn ng(v: f64) -> String { if v < -1e-9 { format!("({})", so(v)) } else { so(v) } }
fn bo(v: D) -> String { ba(v.map(so)) }
/// Bộ ba trong ngoặc, ngoặc cao theo phân số.
fn ba(v: [String; 3]) -> String { let t = v.join(";\\,"); if t.contains("frac") { format!("\\left({t}\\right)") } else { format!("({t})") } }
/// Phương trình mặt phẳng qua `p`, còn nguyên dạng a(x - x0) + b(y - y0) + c(z - z0) = 0.
fn pt_diem(n: D, p: D) -> String { let e: Vec<String> = (0..3).filter(|&k| n[k].abs() > E).map(|k| { let x = ["x", "y", "z"][k]; let h = if (n[k] - 1.0).abs() < E { String::new() } else if (n[k] + 1.0).abs() < E { "-".into() } else { so(n[k]) }; format!("{h}{}", if p[k].abs() < E { x.to_string() } else { format!("({})", tong(&[(1.0, x), (-p[k], "")])) }) }).collect(); format!("{} = 0", e.join(" + ").replace("+ -", "- ")) }
/// Thay tọa độ điểm trên đường (qua `o`, chỉ phương `u`) vào phương trình mặt phẳng.
fn the_vao(n: D, d: f64, o: D, u: D) -> String { let e: Vec<String> = (0..3).filter(|&k| n[k].abs() > E && (o[k].abs() > E || u[k].abs() > E)).map(|k| { let v = tong(&[(o[k], ""), (u[k], "t")]); if n[k].abs() - 1.0 < E && n[k].abs() > 1.0 - E && !v.contains([' ', '-']) { format!("{}{v}", if n[k] < 0.0 { "-" } else { "" }) } else { format!("{}({v})", if (n[k] - 1.0).abs() < E { String::new() } else if (n[k] + 1.0).abs() < E { "-".into() } else { so(n[k]) }) } }).collect(); format!("{}{} = 0", e.join(" + ").replace("+ -", "- "), if d.abs() < E { String::new() } else if d < 0.0 { format!(" - {}", so(-d)) } else { format!(" + {}", so(d)) }) }
/// Bỏ những vế đã viết ở dòng trên.
fn bo_lap(l: Loi) -> Loi { let mut co = std::collections::HashSet::new(); l.into_iter().filter_map(|t| if t.starts_with('$') && t.ends_with('$') && t.matches('$').count() == 2 { let v: Vec<&str> = t[1..t.len() - 1].split(",\\ ").filter(|q| co.insert(q.to_string())).collect(); (!v.is_empty()).then(|| m(v.join(",\\ "))) } else { co.insert(t.clone()).then_some(t) }).collect() }
fn binh(v: D) -> String { format!("{}^2+{}^2+{}^2", mu(v[0]), mu(v[1]), mu(v[2])) }
fn mu(v: f64) -> String { if v < -1e-9 || so(v).contains('\\') { format!("({})", so(v)) } else { so(v) } }
fn tich(a: D, b: D) -> String { format!("{}\\cdot {}+{}\\cdot {}+{}\\cdot {}", ng(a[0]), ng(b[0]), ng(a[1]), ng(b[1]), ng(a[2]), ng(b[2])) }
/// Tổng các hạng tử `hệ số * chữ`, bỏ số 0 và số 1 thừa.
fn tong(v: &[(f64, &str)]) -> String {
    let mut o = String::new(); for (k, x) in v { if k.abs() < 1e-9 { continue; } let a = k.abs(); let t = if x.is_empty() { so(a) } else if (a - 1.0).abs() < 1e-9 { x.to_string() } else { format!("{}{x}", so(a)) }; if o.is_empty() { if *k < 0.0 { o.push('-'); } } else { o.push_str(if *k < 0.0 { " - " } else { " + " }); } o += &t; } if o.is_empty() { "0".into() } else { o }
}
pub fn pt_mat(n: D, d: f64) -> String { format!("{} = 0", tong(&[(n[0], "x"), (n[1], "y"), (n[2], "z"), (d, "")])) }
fn pt_tham_so(m: D, u: D) -> String { let f = |k: usize, x: &str| format!("{x} = {}", tong(&[(m[k], ""), (u[k], "t")])); format!("\\begin{{cases}} {} \\\\ {} \\\\ {} \\end{{cases}}", f(0, "x"), f(1, "y"), f(2, "z")) }
fn pt_chinh_tac(m: D, u: D) -> Option<String> { if u.iter().any(|x| x.abs() < 1e-9) { return None; } let f = |k: usize, x: &str| format!("\\dfrac{{{}}}{{{}}}", tong(&[(1.0, x), (-m[k], "")]), so(u[k])); Some(format!("{} = {} = {}", f(0, "x"), f(1, "y"), f(2, "z"))) }
fn pt_cau(c: D, r: f64) -> String { let f = |k: usize, x: &str| if c[k].abs() < 1e-9 { format!("{x}^2") } else { format!("({})^2", tong(&[(1.0, x), (-c[k], "")])) }; format!("{} + {} + {} = {}", f(0, "x"), f(1, "y"), f(2, "z"), so(r * r)) }
/// Số đo góc: góc quen thì viết đúng, không thì độ và phút.
fn do_goc(cos: f64) -> String { let d = cos.clamp(-1.0, 1.0).acos().to_degrees(); if (d - d.round()).abs() < 1e-5 { format!("= {}^\\circ", d.round()) } else { let p = (d * 60.0).round() as i64; format!("\\approx {}^\\circ {}'", p / 60, p % 60) } }
fn m(s: String) -> String { format!("${s}$") }

// ---- đọc vật trong hình ----
fn he(g: &Geo, ax: u32) -> He<'_> { He::khoi_thuong(g, ax) }
fn val(g: &Geo, ax: u32, i: u32) -> R<D> { let v = he(g, ax).v(i); if v[0].is_finite() { Ok(v) } else { Err("Điểm này không dựng được".into()) } }
fn ten_diem(g: &Geo, i: u32) -> Option<String> { let s = ten(g.n[i as usize].name); (!s.is_empty()).then_some(s) }
fn chi_so(g: &Geo, i: u32) -> String { let n = &g.n[i as usize]; let s = ten(n.name); let s = match s.as_str() { "α" => "\\alpha".into(), "β" => "\\beta".into(), "γ" => "\\gamma".into(), "Δ" => "\\Delta".into(), _ => s }; if n.f[1] > 0.0 && matches!(n.k, K::Seg | K::Ln3) { format!("{s}_{}", n.f[1] as u8) } else { s } }
fn hai(g: &Geo, a: u32, b: u32) -> Option<String> { Some(format!("{}{}", ten_diem(g, a)?, ten_diem(g, b)?)) }
/// Tên để viết trong lời giải. Vật chưa có tên thì dùng chữ quen dùng.
fn goi(g: &Geo, v: Vat, khac: &str) -> String {
    let n = chi_so(g, v.nut_co().unwrap_or(0)); let co = v.nut_co().is_some() && !n.is_empty();
    match v { Vat::Diem(i) => ten_diem(g, i).unwrap_or(khac.into()), Vat::Vt(i) => if co { format!("\\vec{{{n}}}") } else { let q = &g.n[i as usize]; hai(g, q.i[0], q.i[1]).map_or(format!("\\vec{{{khac}}}"), |s| format!("\\overrightarrow{{{s}}}")) }, Vat::Dt(a, b, _) => if co { n } else { hai(g, a, b).unwrap_or(khac.into()) }, Vat::Mp(i) => if co { format!("({n})") } else { let q = &g.n[i as usize]; match (q.k == K::Pl3p).then(|| Some(format!("({}{})", hai(g, q.i[0], q.i[1])?, ten_diem(g, q.i[2])?))).flatten() { Some(s) => s, None => format!("({khac})") } }, Vat::Cau(_) => if co { format!("({n})") } else { "(S)".into() } }
}
impl Vat { fn nut_co(self) -> Option<u32> { let i = self.nut(); (i != NONE && !matches!(self, Vat::Diem(_))).then_some(i) } }
/// Vectơ của một mũi tên hay một đường.
fn huong_cua(g: &Geo, ax: u32, v: Vat) -> R<(D, D)> { let (a, b) = match v { Vat::Vt(i) => (g.n[i as usize].i[0], g.n[i as usize].i[1]), Vat::Dt(a, b, _) => (a, b), _ => return Err("Cần một vectơ hoặc một đường thẳng".into()) }; let (p, q) = (val(g, ax, a)?, val(g, ax, b)?); let u = tru(q, p).map(gon); if dai(u) < E { return Err("Hai điểm trùng nhau".into()); } Ok((p, u)) }
/// Chỉ phương viết gọn cho đường qua hai điểm không có vectơ đi kèm.
fn mp(g: &Geo, ax: u32, i: u32) -> R<(D, f64)> { he(g, ax).mat(i).ok_or("Ba điểm thẳng hàng nên không xác định mặt phẳng".into()) }
fn cau(g: &Geo, ax: u32, i: u32) -> R<(D, f64)> { let n = &g.n[i as usize]; let r = n.f[0] as f64; let r2 = gon(r * r); Ok((val(g, ax, n.i[0])?, r2.max(0.0).sqrt())) }
fn he_so(a: f64, b: D) -> D { [a * b[0], a * b[1], a * b[2]] }
fn song(a: D, b: D) -> bool { dai(huong(a, b)) < E * dai(a) * dai(b) }

/// Cây bút và cờ có tính lời giải. Mọi phép dựng đi qua đây.
pub struct Lam<'a> { pub g: &'a mut Geo, pub ax: u32, pub pen: Pen }
impl Lam<'_> {
    fn v(&self, i: u32) -> R<D> { val(self.g, self.ax, i) }
    fn an(&mut self, v: D) -> u32 { let n = self.g.n.len(); let i = diem(self.g, self.ax, v, self.pen); if i as usize >= n { self.g.n[i as usize].vis = false; } i }
    pub fn goc(&mut self) -> u32 { let i = self.an([0.0; 3]); if self.g.n[i as usize].name == 0 { self.g.n[i as usize].name = b'O'; self.g.n[i as usize].vis = false; } i }
    fn nut(&mut self, k: K, i: [u32; 4], f: [f32; 2]) -> u32 { self.g.push(k, i, f, self.pen) }
    /// Nút dựng thêm nhưng không hiện chấm.
    fn tam(&mut self, k: K, i: [u32; 4], f: [f32; 2]) -> u32 { let n = self.g.n.len(); let q = self.nut(k, i, f); if q as usize >= n { self.g.n[q as usize].vis = false; } q }
    fn doan(&mut self, a: u32, b: u32, line: u8) -> u32 { if let Some(i) = self.g.n.iter().position(|n| n.k == K::Seg && n.vis && (n.i[..2] == [a, b] || n.i[..2] == [b, a])) { return i as u32; } self.g.seg(a, b, line, self.pen) }
    pub fn vecto(&mut self, a: u32, b: u32) -> u32 { if let Some(i) = self.g.n.iter().position(|n| n.k == K::Seg && n.vis && n.i[..2] == [a, b]) { self.g.n[i].line = 2; return i as u32; } self.g.seg(a, b, 2, self.pen) }
    pub fn duong(&mut self, a: u32, b: u32) -> R<u32> { if dai(tru(self.v(a)?, self.v(b)?)) < E { return Err("Hai điểm trùng nhau".into()); } Ok(self.nut(K::Ln3, [a, b, self.ax, 0], [0.0; 2])) }
    pub fn mat3(&mut self, a: u32, b: u32, c: u32) -> R<u32> { let (p, q, r) = (self.v(a)?, self.v(b)?, self.v(c)?); if dai(huong(tru(q, p), tru(r, p))) < E { return Err("Ba điểm thẳng hàng nên không xác định mặt phẳng".into()); } Ok(self.nut(K::Pl3p, [a, b, c, self.ax], [0.0; 2])) }
    pub fn mat_he(&mut self, n: D, d: f64) -> R<u32> { if dai(n) < E { return Err("Vectơ pháp tuyến phải khác vectơ không".into()); } let b = |x: f64| (x as f32).to_bits(); Ok(self.nut(K::Pl3c, [self.ax, b(n[0]), b(n[1]), b(n[2])], [d as f32, 0.0])) }
    pub fn mat_cau(&mut self, c: u32, r: f64) -> R<u32> { if !(r > E) { return Err("Bán kính phải dương".into()); } Ok(self.nut(K::Sph, [c, self.ax, 0, 0], [r as f32, 0.0])) }
    fn vuong(&mut self, a: u32, d: u32, b: u32) { if let (Ok(x), Ok(y), Ok(z)) = (self.v(a), self.v(d), self.v(b)) { if dai(tru(x, y)) > E && dai(tru(z, y)) > E { self.nut(K::Right, [a, d, b, 0], [0.0; 2]); } } }
    fn cung(&mut self, a: u32, d: u32, b: u32) { self.nut(K::Angle, [a, d, b, 0], [1.0, 0.0]); }
    /// Một điểm khác `h` nằm trong mặt phẳng, để đánh dấu góc vuông.
    fn trong(&mut self, p: u32, h: u32) -> R<u32> { let (n, _) = mp(self.g, self.ax, p)?; let c = self.v(h)?; let q = &self.g.n[p as usize]; if q.k == K::Pl3p { for i in q.i[..3].to_vec() { if dai(tru(self.v(i)?, c)) > 0.4 { return Ok(i); } } } let u = if n[0].hypot(n[1]) < E { [1.0, 0.0, 0.0] } else { nguyen(huong([0.0, 0.0, 1.0], n)) }; let w = huong(n, u); let e = self.g.eye(self.g.n[self.ax as usize].i[0]); let f = |a: D| { let l = dai(a); let q = e.flat(a.map(|x| (x / l) as f32)); q }; let z = f(n); let lech = |a: D| { let q = f(a); (q[0] * z[1] - q[1] * z[0]).abs() }; let u = if lech(w) > lech(u) * 1.2 { he_so(1.0 / dai(w), w) } else { u }; let x = self.an(cong(c, u, 1.0)); Ok(self.tam(K::FootPl, [x, p, self.ax, 0], [0.0; 2])) }
    /// Dời gốc của vectơ thứ hai về gốc vectơ thứ nhất. Trả về gốc và hai ngọn.
    fn chung_goc(&mut self, u: Vat, v: Vat) -> R<[u32; 3]> {
        let f = |g: &Geo, v: Vat| match v { Vat::Vt(i) => (g.n[i as usize].i[0], g.n[i as usize].i[1]), Vat::Dt(a, b, _) => (a, b), _ => (0, 0) }; huong_cua(self.g, self.ax, u)?; huong_cua(self.g, self.ax, v)?; let ((a, b), (c, d)) = (f(self.g, u), f(self.g, v));
        if a == c || dai(tru(self.v(a)?, self.v(c)?)) < E { return Ok([a, b, d]); } let e = self.tam(K::Sum, [a, d, c, 0], [0.0; 2]); let s = self.vecto(a, e); self.g.n[s as usize].line = 2; Ok([a, b, e])
    }
    fn hai_vt(&self, u: Vat, v: Vat) -> R<(D, D, String, String)> { let (a, b) = (huong_cua(self.g, self.ax, u)?.1, huong_cua(self.g, self.ax, v)?.1); let t = |v: Vat, k: &str| match v { Vat::Dt(..) => format!("\\vec{{u}}_{{{}}}", goi(self.g, v, k)), _ => goi(self.g, v, k) }; Ok((a, b, t(u, "a"), t(v, "b"))) }

    // ---- vectơ ----
    pub fn cong_vt(&mut self, u: Vat, v: Vat, k: f64) -> R<(u32, Loi)> {
        let (a, b, s, t) = self.hai_vt(u, v)?; let [o, p, q] = self.chung_goc(u, v)?; let r = cong(a, b, k); if dai(r) < E { return Err("Kết quả là vectơ không".into()); }
        let w = if k > 0.0 { let e = self.tam(K::Sum, [p, q, o, 0], [0.0; 2]); if !song(a, b) { self.doan(p, e, 1); self.doan(q, e, 1); } self.vecto(o, e) } else { self.vecto(q, p) };
        let d = if k > 0.0 { "+" } else { "-" }; Ok((w, vec![m(format!("{s} {d} {t} = {} = {}", ba([0, 1, 2].map(|i| format!("{}{d}{}", so(a[i]), ng(b[i])))), bo(r)))]))
    }
    pub fn nhan_vt(&mut self, k: f64, u: Vat, tai: Option<u32>) -> R<(u32, Loi)> {
        let (p, a) = huong_cua(self.g, self.ax, u)?; if k.abs() < E { return Err("Số nhân phải khác 0".into()); } let Vat::Vt(i) = u else { return Err("Chọn một vectơ".into()) }; let (x, y) = (self.g.n[i as usize].i[0], self.g.n[i as usize].i[1]);
        // vẽ lệch sang bên để thấy hai vectơ song song
        let o = match tai { Some(o) => o, None => { let w = if a[0].hypot(a[1]) < E { [0.0, 1.0, 0.0] } else { let l = a[0].hypot(a[1]); let c = [-a[1] / l, a[0] / l, 0.0]; if c[1] < 0.0 { he_so(-1.0, c) } else { c } }; self.an(cong(p, w, 1.0).map(|x| (x * 2.0).round() / 2.0)) } };
        let e = self.tam(K::Par, [o, x, y, 0], [k as f32, 0.0]); let w = self.vecto(o, e); let s = goi(self.g, u, "a"); Ok((w, vec![m(if (k + 1.0).abs() < E { format!("-{s} = {}", bo(he_so(k, a))) } else { format!("{}{s} = {} = {}", so(k), ba(a.map(|x| format!("{}\\cdot {}", so(k), ng(x)))), bo(he_so(k, a))) })]))
    }
    pub fn vo_huong(&mut self, u: Vat, v: Vat) -> R<Loi> {
        let (a, b, s, t) = self.hai_vt(u, v)?; let [o, p, q] = self.chung_goc(u, v)?; let c = cham(a, b); let mut l = vec![m(format!("{s}\\cdot {t} = {} = {}", tich(a, b), so(c)))]; if c.abs() < E { self.vuong(p, o, q); l.push(m(format!("\\Rightarrow {s} \\perp {t}"))); } else if !song(a, b) { self.cung(p, o, q); } Ok(l)
    }
    pub fn co_huong(&mut self, u: Vat, v: Vat) -> R<(u32, Loi)> {
        let (a, b, s, t) = self.hai_vt(u, v)?; if song(a, b) { return Err("Hai vectơ cùng phương, tích có hướng là vectơ không".into()); } let [o, p, q] = self.chung_goc(u, v)?; let r = huong(a, b); let d = |i: usize, j: usize| format!("{}\\cdot {}-{}\\cdot {}", ng(a[i]), ng(b[j]), ng(a[j]), ng(b[i]));
        // tích quá dài so với hai vectơ thì vẽ ngắn lại cho vừa hình, lời giải vẫn ghi đúng
        let k = (6.0f64.max(1.5 * dai(a).max(dai(b))) / dai(r)).min(1.0); let k = if k > 0.99 { 1.0 } else { 1.0 / (1.0 / k).ceil() }; let e = self.tam(K::Cross, [o, p, q, self.ax], [k as f32, 0.0]); let w = self.vecto(o, e); let z = self.tam(K::Sum, [p, q, o, 0], [0.0; 2]); self.doan(p, z, 1); self.doan(q, z, 1); self.vuong(p, o, e); self.vuong(q, o, e);
        let mut l = vec![m(format!("[{s},\\,{t}] = ({};\\,{};\\,{})", d(1, 2), d(2, 0), d(0, 1))), m(format!("[{s},\\,{t}] = {}", bo(r)))]; if k < 1.0 { l.push(format!("Hình vẽ ngắn lại ${}$ lần", so(1.0 / k))); } l.push(m(format!("S_{{hbh}} = |[{s},\\,{t}]| {}", bang(dai(r))))); Ok((w, l))
    }
    pub fn cung_phuong(&mut self, u: Vat, v: Vat) -> R<Loi> {
        let (a, b, s, t) = self.hai_vt(u, v)?; if song(a, b) { let i = (0..3).max_by(|i, j| b[*i].abs().total_cmp(&b[*j].abs())).unwrap(); let k = a[i] / b[i]; let k = if (k - 1.0).abs() < E { String::new() } else if (k + 1.0).abs() < E { "-".into() } else { so(k) }; return Ok(vec![format!("${s} = {k}{t}$ nên ${s},\\,{t}$ cùng phương")]); }
        let f = |i: usize| if b[i].abs() < E { None } else { Some((a[i], b[i])) }; let mut l = vec![]; if let (Some(_), Some(_), Some(_)) = (f(0), f(1), f(2)) { let (x, y) = if (a[0] * b[1] - a[1] * b[0]).abs() > E { (0, 1) } else { (1, 2) }; l.push(m(format!("\\dfrac{{{}}}{{{}}} \\ne \\dfrac{{{}}}{{{}}}", so(a[x]), so(b[x]), so(a[y]), so(b[y])))); } else { l.push(m(format!("[{s},\\,{t}] = {} \\ne \\vec{{0}}", bo(huong(a, b))))); } l.push(format!("${s},\\,{t}$ không cùng phương")); Ok(l)
    }
    pub fn do_dai(&mut self, u: Vat) -> R<Loi> { let a = huong_cua(self.g, self.ax, u)?.1; Ok(vec![m(format!("|{}| = \\sqrt{{{}}} {}", goi(self.g, u, "a"), binh(a), bang(dai(a))))]) }

    // ---- điểm ----
    pub fn trung_diem(&mut self, a: u32, b: u32) -> R<(u32, Loi)> { let (p, q) = (self.v(a)?, self.v(b)?); self.doan(a, b, 0); let i = self.nut(K::Mid, [a, b, 0, 0], [0.0; 2]); Ok((i, vec![format!("$M\\left({}\\right)$ hay $M{}$", (0..3).map(|k| format!("\\dfrac{{{}+{}}}{{2}}", so(p[k]), ng(q[k]))).collect::<Vec<_>>().join(";\\,"), bo(he_so(0.5, cong(p, q, 1.0))))])) }
    pub fn trong_tam(&mut self, a: u32, b: u32, c: u32) -> R<(u32, Loi)> { let (p, q, r) = (self.v(a)?, self.v(b)?, self.v(c)?); self.doan(a, b, 0); self.doan(b, c, 0); self.doan(c, a, 0); let i = self.nut(K::Centroid, [a, b, c, 0], [0.0; 2]); Ok((i, vec![format!("$G\\left({}\\right)$ hay $G{}$", (0..3).map(|k| format!("\\dfrac{{{}+{}+{}}}{{3}}", so(p[k]), ng(q[k]), ng(r[k]))).collect::<Vec<_>>().join(";\\,"), bo(he_so(1.0 / 3.0, cong(cong(p, q, 1.0), r, 1.0))))])) }
    /// Bật tắt hộp tọa độ của một điểm.
    pub fn hop(&mut self, p: u32) -> R<Loi> {
        let v = self.v(p)?; if let Some(i) = self.g.n.iter().position(|n| n.k == K::Cbox && n.vis && n.i[0] == p) { self.g.n[i].vis = false; for n in &mut self.g.n { if n.k == K::Co3 && n.i[1] == p { n.vis = false; } } return Ok(vec![]); }
        self.nut(K::Cbox, [p, self.ax, 0, 0], [0.0; 2]); self.nut(K::Co3, [self.ax, p, 0, 0], [0.0; 2]); let s = goi(self.g, Vat::Diem(p), "M"); Ok(vec![m(format!("\\overrightarrow{{O{s}}} = {} = {}", tong(&[(v[0], "\\vec{i}"), (v[1], "\\vec{j}"), (v[2], "\\vec{k}")]), bo(v)))])
    }
    pub fn dien_tich(&mut self, a: u32, b: u32, c: u32) -> R<Loi> { let (p, q, r) = (self.v(a)?, self.v(b)?, self.v(c)?); let (x, y) = (tru(q, p), tru(r, p)); let w = huong(x, y); self.doan(a, b, 0); self.doan(b, c, 0); self.doan(c, a, 0); let t = [a, b, c].map(|i| ten_diem(self.g, i)); let n = |i: usize, k: &str| t[i].clone().unwrap_or(k.into()); let (a, b, c) = (n(0, "A"), n(1, "B"), n(2, "C")); Ok(vec![m(format!("\\overrightarrow{{{a}{b}}} = {},\\ \\overrightarrow{{{a}{c}}} = {}", bo(x), bo(y))), m(format!("[\\overrightarrow{{{a}{b}}},\\,\\overrightarrow{{{a}{c}}}] = {}", bo(w))), m(format!("S_{{{a}{b}{c}}} = \\dfrac{{1}}{{2}}|[\\overrightarrow{{{a}{b}}},\\,\\overrightarrow{{{a}{c}}}]| {}", bang(dai(w) / 2.0)))]) }
    pub fn the_tich(&mut self, p: [u32; 4]) -> R<Loi> {
        let v = [self.v(p[0])?, self.v(p[1])?, self.v(p[2])?, self.v(p[3])?]; for i in 0..4 { for j in i + 1..4 { self.doan(p[i], p[j], 0); } } let t = [0, 1, 2, 3].map(|i| ten_diem(self.g, p[i]).unwrap_or(["A", "B", "C", "D"][i].into())); let (x, y, z) = (tru(v[1], v[0]), tru(v[2], v[0]), tru(v[3], v[0])); let w = huong(x, y); let c = cham(w, z); let e = |i: usize| format!("\\overrightarrow{{{}{}}}", t[0], t[i]);
        let mut l = vec![m(format!("[{},\\,{}] = {},\\ {} = {}", e(1), e(2), bo(w), e(3), bo(z))), m(format!("[{},\\,{}]\\cdot {} = {} = {}", e(1), e(2), e(3), tich(w, z), so(c)))]; if c.abs() < E { l.push("Bốn điểm đồng phẳng".into()); } else { for i in p { if self.g.n[i as usize].line == 0 { self.g.n[i as usize].line = TOP; } } l.push(m(format!("V_{{{}}} = \\dfrac{{1}}{{6}}|{}| = {}", t.concat(), so(c), so(c.abs() / 6.0)))); } Ok(l)
    }

    // ---- chỉ phương, pháp tuyến, phương trình ----
    /// Điểm đẹp nằm trong mảnh mặt phẳng để đặt vectơ pháp tuyến.
    fn dat_phap(&mut self, i: u32) -> R<u32> {
        let n = self.g.n[i as usize].clone(); if n.k == K::Pl3p { return Ok(self.tam(K::Centroid, [n.i[0], n.i[1], n.i[2], 0], [0.0; 2])); } let (v, d) = mp(self.g, self.ax, i)?; let c: Vec<D> = (0..3).filter(|&k| v[k].abs() > E && (d / v[k]).abs() < 7.0 && d.abs() > E).map(|k| { let mut e = [0.0; 3]; e[k] = -d / v[k]; e }).collect();
        let p = if c.is_empty() { let u = if v[0].hypot(v[1]) < E { [1.0, 0.0, 0.0] } else { nguyen(huong([0.0, 0.0, 1.0], v)) }; let w = huong(v, u); let f = |a: D| he_so(1.2 / dai(a), a); cong(f(u), f(w), 1.0) } else { he_so(1.0 / c.len() as f64, c.iter().fold([0.0; 3], |s, x| cong(s, *x, 1.0))) }; let q = self.an(p); Ok(self.tam(K::FootPl, [q, i, self.ax, 0], [0.0; 2]))
    }
    /// Điểm có tọa độ nguyên nhỏ nhất trên mặt phẳng, để viết lời giải cho gọn.
    fn dep(&mut self, i: u32) -> R<D> {
        let (n, d) = mp(self.g, self.ax, i)?; let mut best: Option<(f64, D)> = None; for x in -6..=6 { for y in -6..=6 { for z in -6..=6 { let p = [x as f64, y as f64, z as f64]; if (cham(n, p) + d).abs() > E { continue; } let c = p.iter().map(|v| v.abs() + if *v != 0.0 { 3.0 } else { 0.0 } + if *v < 0.0 { 0.5 } else { 0.0 }).sum(); if best.is_none_or(|b| c < b.0) { best = Some((c, p)); } } } }
        match best { Some(b) => Ok(b.1), None => { let k = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap(); let mut p = [0.0; 3]; p[k] = gon(-d / n[k]); Ok(p) } }
    }
    /// Vẽ và ghi vectơ chỉ phương của đường, vectơ pháp tuyến của mặt phẳng.
    pub fn phuong(&mut self, v: Vat) -> R<Loi> {
        match v {
            Vat::Dt(a, b, _) => { let (_, u) = huong_cua(self.g, self.ax, v)?; let s = goi(self.g, v, "d"); let w = self.vecto(a, b); if self.g.n[w as usize].name == 0 { self.g.n[w as usize].name = b'u'; } Ok(vec![self.chi_phuong(v, &s, u)]) }
            Vat::Mp(i) => { let (n, _) = mp(self.g, self.ax, i)?; let p = self.dat_phap(i)?; let k = (4.5 / dai(n)).min(1.0); let k = if k < 0.99 { 1.0 / (1.0 / k).ceil() } else { 1.0 }; let e = self.tam(K::Nrm, [p, i, self.ax, 0], [k as f32, 0.0]); let w = self.vecto(p, e); self.g.n[w as usize].name = b'n'; let q = self.trong(i, p)?; self.vuong(e, p, q); let s = goi(self.g, v, "P"); Ok(vec![format!("${s}$ có vectơ pháp tuyến $\\vec{{n}} = {}$", bo(n))]) }
            Vat::Cau(i) => { let (c, r) = cau(self.g, self.ax, i)?; Ok(vec![format!("${}$ có tâm ${}{}$, bán kính $R = {}$", goi(self.g, v, "S"), self.tam_cau(i), bo(c), so(r))]) }
            _ => Err("Chọn đường thẳng, mặt phẳng hoặc mặt cầu".into()),
        }
    }
    /// Câu nêu vectơ chỉ phương, kèm lý do nếu đường dựng từ hai điểm hay từ mặt phẳng vuông góc.
    fn chi_phuong(&self, v: Vat, s: &str, u: D) -> String {
        if let Vat::Dt(a, b, _) = v { let q = &self.g.n[b as usize]; if q.k == K::Nrm { return format!("$d \\perp {}$ nên ${s}$ có vectơ chỉ phương $\\vec{{u}} = \\vec{{n}} = {}$", goi(self.g, Vat::Mp(q.i[1]), "P"), bo(u)).replacen("$d ", &format!("${s} "), 1); } if let Some(t) = hai(self.g, a, b) { return format!("${s}$ có vectơ chỉ phương $\\vec{{u}} = \\overrightarrow{{{t}}} = {}$", bo(u)); } }
        format!("${s}$ có vectơ chỉ phương $\\vec{{u}} = {}$", bo(u))
    }
    /// Một điểm và vectơ chỉ phương của hai đường. Trả về hai dòng đầu lời giải và tên hai điểm.
    fn hai_duong(&self, a: Vat, b: Vat, s: &str, t: &str) -> R<(Loi, String)> {
        let dau = |v: Vat| self.hai_dau(v).map(|q| q.0).and_then(|i| ten_diem(self.g, i)); let (x, y) = (dau(a), dau(b)); let rieng = x != y || x.is_none();
        let f = |v: Vat, s: &str, k: u8, x: &Option<String>| -> R<(String, String)> { let (o, u) = huong_cua(self.g, self.ax, v)?; let x = x.clone().filter(|_| rieng); let n = x.clone().unwrap_or(format!("M_{k}")); let co = match v { Vat::Dt(_, _, i) => i != NONE && self.g.n[i as usize].name != 0, _ => true }; Ok((match self.hai_dau(v).and_then(|q| hai(self.g, q.0, q.1)).filter(|_| x.is_some() && !co) { Some(h) => m(format!("\\vec{{u}}_{k} = \\overrightarrow{{{h}}} = {}", bo(u))), None => m(format!("{n}{} \\in {s},\\ \\vec{{u}}_{k} = {}", bo(o), bo(u))) }, n)) };
        let ((l, p), (k, q)) = (f(a, s, 1, &x)?, f(b, t, 2, &y)?); Ok((vec![l, k], format!("\\overrightarrow{{{p}{q}}}")))
    }
    pub fn phuong_trinh(&mut self, v: Vat) -> R<Loi> {
        match v {
            Vat::Dt(..) => { let (p, u) = huong_cua(self.g, self.ax, v)?; let s = goi(self.g, v, "d"); let mut l = vec![self.chi_phuong(v, &s, u), m(format!("{s}: {}", pt_tham_so(p, u)))]; if let Some(t) = pt_chinh_tac(p, u) { l.push(m(format!("{s}: {t}"))); } Ok(l) }
            Vat::Mp(i) => { let (n, d) = mp(self.g, self.ax, i)?; let s = goi(self.g, v, "P"); let q = self.g.n[i as usize].clone(); let mut l = vec![];
                if q.k == K::Pl3p { let p = [self.v(q.i[0])?, self.v(q.i[1])?, self.v(q.i[2])?]; let t = [0, 1, 2].map(|k| ten_diem(self.g, q.i[k]).unwrap_or(["A", "B", "C"][k].into())); let (x, y) = (tru(p[1], p[0]), tru(p[2], p[0])); let w = huong(x, y); let (a, b) = (format!("\\overrightarrow{{{}{}}}", t[0], t[1]), format!("\\overrightarrow{{{}{}}}", t[0], t[2])); l.push(m(format!("{a} = {},\\ {b} = {}", bo(x), bo(y)))); l.push(if dai(tru(w, n)) > E { format!("$[{a},\\,{b}] = {}$, chọn $\\vec{{n}} = {}$", bo(w), bo(n)) } else { m(format!("\\vec{{n}} = [{a},\\,{b}] = {}", bo(w))) }); l.push(m(format!("{s}: {}", pt_diem(n, p[0])))); }
                let le = n.iter().any(|x| (x - x.round()).abs() > E); let e = if le { let k = nguyen(n); let h = cham(k, n) / cham(n, n); m(format!("{s}: {}", pt_mat(k, gon(h * d)))) } else { m(format!("{s}: {}", pt_mat(n, d))) }; if !le { l.push(e.clone()); } if d.abs() > E && n.iter().all(|x| x.abs() > E) { let f = |k: usize, x: &str| { let a = -d / n[k]; if (a - 1.0).abs() < E { x.to_string() } else { format!("\\dfrac{{{x}}}{{{}}}", so_thuong(a)) } }; if q.k == K::Pl3c && n.iter().all(|x| ((d / x) - (d / x).round()).abs() < E) { l.push(m(format!("{s}: {} + {} + {} = 1", f(0, "x"), f(1, "y"), f(2, "z")))); } } if le { l.push(e); } Ok(l) }
            Vat::Cau(i) => { let (c, r) = cau(self.g, self.ax, i)?; let s = goi(self.g, v, "S"); Ok(vec![m(format!("{s}: {}", pt_cau(c, r))), m(format!("x^2 + y^2 + z^2 {} = 0", { let t = tong(&[(-2.0 * c[0], "x"), (-2.0 * c[1], "y"), (-2.0 * c[2], "z"), (gon(cham(c, c) - r * r), "")]); if t == "0" { String::new() } else if let Some(t) = t.strip_prefix('-') { format!("- {t}") } else { format!("+ {t}") } }))]) }
            _ => Err("Chọn đường thẳng, mặt phẳng hoặc mặt cầu".into()),
        }
    }

    // ---- khoảng cách ----
    fn hinh_chieu(&mut self, p: u32, v: Vat) -> R<u32> { match v { Vat::Mp(i) => Ok(self.nut(K::FootPl, [p, i, self.ax, 0], [0.0; 2])), Vat::Dt(a, b, _) => Ok(self.nut(K::Foot, [p, a, b, 0], [0.0; 2])), _ => Err("Cần một đường thẳng hoặc mặt phẳng".into()) } }
    fn cach_mat(&self, p: u32, i: u32) -> R<(String, f64)> { let (n, d) = mp(self.g, self.ax, i)?; let x = self.v(p)?; let s = cham(n, x) + d; let r = s.abs() / dai(n); let c = if d.abs() < E { String::new() } else if d < 0.0 { format!("-{}", so(-d)) } else { format!("+{}", so(d)) }; if (dai(n) - 1.0).abs() < E { return Ok((format!("\\dfrac{{|{}{c}|}}{{\\sqrt{{{}}}}} {}", tich(n, x), binh(n), bang(r)), r)); } Ok((format!("\\dfrac{{|{}{c}|}}{{\\sqrt{{{}}}}} = \\dfrac{{{}}}{{{}}}{}", tich(n, x), binh(n), so(s.abs()), so(dai(n)), if (dai(n) - 1.0).abs() < E || phan_so(dai(n), 3000).is_some() && phan_so(r, 1).is_none() && so(r) == format!("\\dfrac{{{}}}{{{}}}", so(s.abs()), so(dai(n))) { String::new() } else { format!(" {}", bang(r)) }), r)) }
    pub fn khoang_cach(&mut self, a: Vat, b: Vat) -> R<Loi> {
        let (a, b) = xep(a, b); let (s, t) = (goi(self.g, a, "M"), goi(self.g, b, match b { Vat::Mp(_) => "P", Vat::Dt(..) => "d", _ => "N" })); let ten = format!("d({s},\\,{t})");
        match (a, b) {
            (Vat::Diem(p), Vat::Diem(q)) => { let w = tru(self.v(q)?, self.v(p)?); if dai(w) < E { return Err("Hai điểm trùng nhau".into()); } self.doan(p, q, 0); Ok(vec![m(format!("{s}{t} = \\sqrt{{{}}} {}", binh(w), bang(dai(w))))]) }
            (Vat::Diem(p), Vat::Mp(i)) => { let (c, r) = self.cach_mat(p, i)?; if r > E { let h = self.hinh_chieu(p, b)?; self.doan(p, h, 0); let q = self.trong(i, h)?; self.vuong(p, h, q); } let mut l = vec![m(format!("{ten} = {c}"))]; if r < E { l.push(m(format!("\\Rightarrow {s} \\in {t}"))); } Ok(l) }
            (Vat::Diem(p), Vat::Dt(x, y, _)) => {
                let (o, u) = huong_cua(self.g, self.ax, b)?; let w = tru(self.v(p)?, o); let c = huong(w, u); let r = dai(c) / dai(u); if r > E { let h = self.hinh_chieu(p, b)?; self.doan(p, h, 0); let e = if dai(tru(self.v(h)?, self.v(x)?)) > 0.3 { x } else { y }; self.vuong(p, h, e); }
                let n = ten_diem(self.g, x).filter(|n| *n != s); let z = n.clone().unwrap_or("M_0".into()); let mut l = vec![]; if n.is_none() { l.push(m(format!("{z}{} \\in {t},\\ \\vec{{u}} = {}", bo(o), bo(u)))); } else { l.push(m(format!("\\vec{{u}} = {}", bo(u)))); } l.push(m(format!("\\overrightarrow{{{z}{s}}} = {},\\ [\\overrightarrow{{{z}{s}}},\\,\\vec{{u}}] = {}", bo(w), bo(c)))); l.push(m(format!("{ten} = \\dfrac{{|[\\overrightarrow{{{z}{s}}},\\,\\vec{{u}}]|}}{{|\\vec{{u}}|}} = {}", chia_gon(dai(c), dai(u))))); Ok(l)
            }
            (Vat::Dt(p, q, _), Vat::Dt(x, y, _)) => {
                let ((o, u), (e, v)) = (huong_cua(self.g, self.ax, a)?, huong_cua(self.g, self.ax, b)?); let t1 = goi(self.g, b, "d_2"); let s1 = goi(self.g, a, "d_1"); if song(u, v) { let mut l = vec![m(format!("{s1} \\parallel {t1}"))]; if dai(huong(tru(o, e), v)) < E { return Ok(vec![m(format!("{s1} \\equiv {t1}"))]); } l.extend(self.khoang_cach(Vat::Diem(p), b)?); return Ok(l); }
                let w = tru(e, o); let c = huong(u, v); let k = cham(c, w); let r = k.abs() / dai(c); let (i, j) = (self.nut(K::NearL, [p, q, x, y], [0.0; 2]), self.nut(K::NearL, [x, y, p, q], [0.0; 2])); if r > E { self.doan(i, j, 0); for (i, j, a, b) in [(j, i, p, q), (i, j, x, y)] { let e = if dai(tru(self.v(j)?, self.v(a)?)) > 0.3 { a } else { b }; self.vuong(i, j, e); } }
                let (mut l, mn) = self.hai_duong(a, b, &s1, &t1)?; l.extend([m(format!("[\\vec{{u}}_1,\\,\\vec{{u}}_2] = {},\\ {mn} = {}", bo(c), bo(w))), m(format!("d({s1},\\,{t1}) = \\dfrac{{|[\\vec{{u}}_1,\\,\\vec{{u}}_2]\\cdot {mn}|}}{{|[\\vec{{u}}_1,\\,\\vec{{u}}_2]|}} = {}", chia_gon(k.abs(), dai(c))))]); Ok(l)
            }
            (Vat::Dt(p, _, _), Vat::Mp(i)) => { let (n, _) = mp(self.g, self.ax, i)?; let (o, u) = huong_cua(self.g, self.ax, a)?; if cham(n, u).abs() > E * dai(n) * dai(u) { return Err("Đường thẳng cắt mặt phẳng nên khoảng cách bằng 0".into()); } let s = goi(self.g, a, "d"); let mut l = vec![m(format!("\\vec{{n}}\\cdot \\vec{{u}} = 0,\\ {s} \\parallel {t}"))]; let (c, r) = self.cach_mat(p, i)?; if r < E { return Ok(vec![m(format!("{s} \\subset {t}"))]); } let h = self.hinh_chieu(p, b)?; self.doan(p, h, 0); let q = self.trong(i, h)?; self.vuong(p, h, q); l.push(m(format!("{}{} \\in {s}", ten_diem(self.g, p).unwrap_or("M".into()), bo(o)))); l.push(m(format!("d({s},\\,{t}) = {c}"))); Ok(l) }
            (Vat::Mp(i), Vat::Mp(j)) => { let ((n, _), (k, _)) = (mp(self.g, self.ax, i)?, mp(self.g, self.ax, j)?); if !song(n, k) { return Err("Hai mặt phẳng cắt nhau nên khoảng cách bằng 0".into()); } let p = self.dat_phap(i)?; let o = self.dep(i)?; let e = self.an(o); let (c, r) = self.cach_mat(e, j)?; let (s, t) = (goi(self.g, a, "P"), goi(self.g, b, "Q")); if r < E { return Ok(vec![m(format!("{s} \\equiv {t}"))]); } let h = self.hinh_chieu(p, b)?; self.doan(p, h, 0); let q = self.trong(j, h)?; self.vuong(p, h, q); Ok(vec![m(format!("{s} \\parallel {t},\\ M{} \\in {s}", bo(o))), m(format!("d({s},\\,{t}) = d(M,\\,{t}) = {c}"))]) }
            _ => Err("Khoảng cách tính giữa điểm, đường thẳng và mặt phẳng".into()),
        }
    }

    // ---- góc ----
    pub fn goc_giua(&mut self, a: Vat, b: Vat) -> R<Loi> {
        let (a, b) = xep(a, b); let chia = |x: f64, y: D, z: D, tri: bool| { let c = x / (dai(y) * dai(z)); (format!("\\dfrac{{{}}}{{{}\\cdot {}}} {}", if tri { format!("|{}|", so(x)) } else { so(x) }, so(dai(y)), so(dai(z)), bang(if tri { c.abs() } else { c })), c) };
        match (a, b) {
            (Vat::Vt(_), Vat::Vt(_)) => { let (u, v, s, t) = self.hai_vt(a, b)?; let [o, p, q] = self.chung_goc(a, b)?; let (l, c) = chia(cham(u, v), u, v, false); if c.abs() < E { self.vuong(p, o, q); } else if !song(u, v) { self.cung(p, o, q); } Ok(vec![m(format!("\\cos({s},\\,{t}) = \\dfrac{{{s}\\cdot {t}}}{{|{s}|\\cdot |{t}|}} = {l}")), m(format!("({s},\\,{t}) {}", do_goc(c)))]) }
            (Vat::Dt(p, q, _) , Vat::Dt(x, y, _)) => {
                let ((o, u), (e, v)) = (huong_cua(self.g, self.ax, a)?, huong_cua(self.g, self.ax, b)?); let (s, t) = (goi(self.g, a, "d_1"), goi(self.g, b, "d_2")); let (l, c) = chia(cham(u, v), u, v, true); let k = if c < 0.0 { -1.0 } else { 1.0 };
                if !song(u, v) { let w = huong(u, v); let cat = (cham(w, tru(e, o)) / dai(w)).abs() < E; let i = if cat { self.nut(K::Inter, [p, q, x, y], [0.0; 2]) } else { p }; let f = |u: D| (2.2 / dai(u)) as f32; let g = self.tam(K::Par, [i, p, q, 0], [f(u), 0.0]); let h = self.tam(K::Par, [i, x, y, 0], [f(v) * k, 0.0]); if !cat { let far = self.tam(K::Par, [i, x, y, 0], [f(v) * k * 1.8, 0.0]); self.doan(i, far, 1); } if c.abs() < E { self.vuong(g, i, h); } else { self.cung(g, i, h); } }
                Ok(vec![m(format!("\\vec{{u}}_1 = {},\\ \\vec{{u}}_2 = {}", bo(u), bo(v))), m(format!("\\cos({s},\\,{t}) = \\dfrac{{|\\vec{{u}}_1\\cdot \\vec{{u}}_2|}}{{|\\vec{{u}}_1|\\cdot |\\vec{{u}}_2|}} = {l}")), m(format!("({s},\\,{t}) {}", do_goc(c.abs())))])
            }
            (Vat::Dt(..) | Vat::Vt(_), Vat::Mp(i)) => {
                let (n, _) = mp(self.g, self.ax, i)?; let (_, u) = huong_cua(self.g, self.ax, a)?; let (x, y) = match a { Vat::Dt(x, y, _) => (x, y), Vat::Vt(k) => (self.g.n[k as usize].i[0], self.g.n[k as usize].i[1]), _ => unreachable!() }; let (s, t) = (goi(self.g, a, "d"), goi(self.g, b, "P")); let (l, c) = chia(cham(u, n), u, n, true); let mut o = vec![m(format!("\\vec{{u}} = {},\\ \\vec{{n}} = {}", bo(u), bo(n))), m(format!("\\sin({s},\\,{t}) = \\dfrac{{|\\vec{{u}}\\cdot \\vec{{n}}|}}{{|\\vec{{u}}|\\cdot |\\vec{{n}}|}} = {l}")), m(format!("({s},\\,{t}) {}", do_goc((1.0 - c * c).max(0.0).sqrt())))];
                if c.abs() > E { let p = self.nut(K::MeetPl, [x, y, i, self.ax], [0.0; 2]); let z = self.v(p)?; let e = if dai(tru(self.v(x)?, z)) > dai(tru(self.v(y)?, z)) { x } else { y }; let e = if dai(tru(self.v(e)?, z)) < 1.0 { self.tam(K::Par, [p, x, y, 0], [(3.0 / dai(u)) as f32, 0.0]) } else { e }; if c.abs() < 1.0 - E { let h = self.hinh_chieu(e, b)?; self.doan(e, h, 1); self.doan(p, h, 0); self.doan(e, p, 0); self.vuong(e, h, p); self.cung(e, p, h); } } else { o.truncate(1); o.push(m(format!("\\vec{{u}}\\cdot \\vec{{n}} = 0 \\Rightarrow ({s},\\,{t}) = 0^\\circ"))); } Ok(o)
            }
            (Vat::Mp(i), Vat::Mp(j)) => {
                let ((n, _), (k, _)) = (mp(self.g, self.ax, i)?, mp(self.g, self.ax, j)?); let (s, t) = (goi(self.g, a, "P"), goi(self.g, b, "Q")); let (l, c) = chia(cham(n, k), n, k, true); let o = vec![m(format!("\\vec{{n}}_1 = {},\\ \\vec{{n}}_2 = {}", bo(n), bo(k))), m(format!("\\cos({s},\\,{t}) = \\dfrac{{|\\vec{{n}}_1\\cdot \\vec{{n}}_2|}}{{|\\vec{{n}}_1|\\cdot |\\vec{{n}}_2|}} = {l}")), m(format!("({s},\\,{t}) {}", do_goc(c.abs())))];
                if !song(n, k) { let (p, q) = self.giao_mat(i, j)?; self.duong(p, q)?; let u = tru(self.v(q)?, self.v(p)?); let w = self.tam(K::Mid, [p, q, 0, 0], [0.0; 2]); let sgn = if c < 0.0 { -1.0 } else { 1.0 }; let mut v = vec![]; for (x, n, g) in [(i, n, 1.0), (j, k, sgn)] { let e = self.tam(K::Nrm, [w, x, self.ax, 0], [1.0, 0.0]); let h = self.tam(K::Cross, [w, q, e, self.ax], [(2.4 * g / (dai(u) / 2.0 * dai(n))) as f32, 0.0]); self.doan(w, h, 0); self.vuong(q, w, h); v.push(h); } if c.abs() < E { self.vuong(v[0], w, v[1]); } else { self.cung(v[0], w, v[1]); } } Ok(o)
            }
            _ => Err("Góc tính giữa vectơ, đường thẳng và mặt phẳng".into()),
        }
    }

    // ---- hình chiếu, đối xứng, giao ----
    fn chieu_diem(&mut self, p: u32, v: Vat, loi: bool) -> R<(u32, Loi)> {
        let o = self.v(p)?; let h = self.hinh_chieu(p, v)?; let z = self.v(h)?; let s = goi(self.g, Vat::Diem(p), "M"); let t = goi(self.g, v, if matches!(v, Vat::Mp(_)) { "P" } else { "d" }); if dai(tru(o, z)) < E { return Err(format!("Điểm đã nằm trên {t}")); } self.doan(p, h, 1); let mut l = vec![];
        match v { Vat::Mp(i) => { let q = self.trong(i, h)?; self.vuong(p, h, q); let (n, d) = mp(self.g, self.ax, i)?; if loi { let k = -(cham(n, o) + d) / cham(n, n); l.push(m(format!("{s}H \\perp {t} \\Rightarrow {s}H: {}", pt_tham_so(o, n)))); l.push(m(format!("H \\in {t}: {} \\Rightarrow t = {}", the_vao(n, d, o, n), so(k)))); } }
            Vat::Dt(x, y, _) => { let e = if dai(tru(self.v(x)?, z)) > 0.3 { x } else { y }; self.vuong(p, h, e); if loi { let (a, u) = huong_cua(self.g, self.ax, v)?; let k = cham(tru(o, a), u) / cham(u, u); l.push(m(format!("H({};\\,{};\\,{}) \\in {t}", tong(&[(a[0], ""), (u[0], "t")]), tong(&[(a[1], ""), (u[1], "t")]), tong(&[(a[2], ""), (u[2], "t")])))); l.push(m(format!("\\overrightarrow{{{s}H}}\\cdot \\vec{{u}} = 0 \\Rightarrow t = {}", so(k)))); } } _ => {} }
        if loi { l.push(m(format!("H{}", bo(z)))); } Ok((h, l))
    }
    pub fn chieu(&mut self, a: Vat, b: Vat) -> R<(Vat, Loi)> {
        let (a, b) = xep(a, b); match (a, b) { (Vat::Diem(p), Vat::Mp(_) | Vat::Dt(..)) => { let (h, l) = self.chieu_diem(p, b, true)?; Ok((Vat::Diem(h), l)) }
            (Vat::Dt(x, y, _), Vat::Mp(i)) => { let (n, _) = mp(self.g, self.ax, i)?; let u = huong_cua(self.g, self.ax, a)?.1; if song(n, u) { return Err("Đường vuông góc với mặt phẳng, hình chiếu chỉ là một điểm".into()); } let (p, q) = (self.hinh_chieu(x, b)?, self.hinh_chieu(y, b)?); self.doan(x, p, 1); self.doan(y, q, 1); let l = self.duong(p, q)?; let (c, w) = (self.v(p)?, nguyen(tru(self.v(q)?, self.v(p)?).map(gon))); Ok((Vat::Dt(p, q, l), vec![m(format!("d': {}", pt_tham_so(c, w)))])) }
            _ => Err("Chọn một điểm hay đường thẳng, rồi chọn mặt phẳng hay đường thẳng".into()) }
    }
    pub fn doi_xung(&mut self, a: Vat, b: Vat) -> R<(u32, Loi)> {
        let (a, b) = if let (Vat::Diem(_), Vat::Diem(_)) = (a, b) { (a, b) } else { xep(a, b) }; let Vat::Diem(p) = a else { return Err("Chọn một điểm trước".into()) }; let s = goi(self.g, a, "M"); let (h, mut l, z) = match b { Vat::Diem(q) => (q, vec![], goi(self.g, b, "I")), Vat::Mp(_) | Vat::Dt(..) => { let (h, l) = self.chieu_diem(p, b, true)?; (h, l, "H".into()) } _ => return Err("Đối xứng qua điểm, đường thẳng hoặc mặt phẳng".into()) };
        let e = self.nut(K::Sum, [h, h, p, 0], [0.0; 2]); self.doan(p, h, 1); self.doan(h, e, 1); let v = self.v(e)?; l.push(format!("${z}$ là trung điểm ${s}{s}' \\Rightarrow {s}'{}$", bo(v))); Ok((e, l))
    }
    fn giao_mat(&mut self, i: u32, j: u32) -> R<(u32, u32)> { let (a, b) = (mp(self.g, self.ax, i)?, mp(self.g, self.ax, j)?); let Some((_, u)) = giao_tuyen(a, b) else { return Err(if song(a.0, b.0) { "Hai mặt phẳng song song hoặc trùng nhau".into() } else { "Không tìm được giao tuyến".into() }) }; let k = (2.0 / dai(u)).ceil().max(1.0) as f32; let ax = self.ax; Ok((self.tam(K::TwoPl, [i, j, ax, 0], [0.0; 2]), self.tam(K::TwoPl, [i, j, ax, 0], [k, 0.0]))) }
    /// Tên tâm của một mặt cầu.
    fn tam_cau(&self, s: u32) -> String { goi(self.g, Vat::Diem(self.g.n[s as usize].i[0]), "I") }
    pub fn giao(&mut self, a: Vat, b: Vat) -> R<(Vat, Loi)> {
        let (a, b) = xep(a, b); match (a, b) {
            (Vat::Dt(x, y, _), Vat::Mp(i)) => { let ((n, d), (o, u)) = (mp(self.g, self.ax, i)?, huong_cua(self.g, self.ax, a)?); let (s, t) = (goi(self.g, a, "d"), goi(self.g, b, "P")); let q = cham(n, u); if q.abs() < E * dai(n) * dai(u) { return Err(if (cham(n, o) + d).abs() < E { "Đường thẳng nằm trong mặt phẳng".into() } else { "Đường thẳng song song với mặt phẳng".into() }); } let p = self.nut(K::MeetPl, [x, y, i, self.ax], [0.0; 2]); let e = self.v(p)?;
                Ok((Vat::Diem(p), vec![m(format!("{s}: {}", pt_tham_so(o, u))), m(format!("{} \\Rightarrow t = {}", the_vao(n, d, o, u), so(-(cham(n, o) + d) / q))), m(format!("{s} \\cap {t} = I{}", bo(e)))])) }
            (Vat::Mp(i), Vat::Mp(j)) => { let (p, q) = self.giao_mat(i, j)?; let ((n, _), (k, _)) = (mp(self.g, self.ax, i)?, mp(self.g, self.ax, j)?); let l = self.duong(p, q)?; let (o, w) = (self.v(p)?, huong(n, k)); let u = nguyen(w); Ok((Vat::Dt(p, q, l), vec![m(format!("\\vec{{n}}_1 = {},\\ \\vec{{n}}_2 = {}", bo(n), bo(k))), if dai(tru(u, w)) > E { format!("$[\\vec{{n}}_1,\\,\\vec{{n}}_2] = {}$, chọn $\\vec{{u}} = {}$", bo(w), bo(u)) } else { m(format!("\\vec{{u}} = [\\vec{{n}}_1,\\,\\vec{{n}}_2] = {}", bo(w))) }, m(format!("M{} \\in {} \\cap {}", bo(o), goi(self.g, a, "P"), goi(self.g, b, "Q"))), m(format!("\\Delta: {}", pt_tham_so(o, u)))])) }
            (Vat::Dt(x, y, _), Vat::Dt(z, w, _)) => { let ((o, u), (e, v)) = (huong_cua(self.g, self.ax, a)?, huong_cua(self.g, self.ax, b)?); let c = huong(u, v); if song(u, v) { return Err("Hai đường thẳng song song hoặc trùng nhau".into()); } if (cham(c, tru(e, o)) / dai(c)).abs() > E { return Err("Hai đường thẳng chéo nhau, không có giao điểm".into()); } let p = self.nut(K::Inter, [x, y, z, w], [0.0; 2]); let q = self.v(p)?; let k = |x: D, y: D| gon(cham(tru(q, x), y) / cham(y, y)); let ve = |i: usize| format!("{} = {}", tong(&[(o[i], ""), (u[i], "t")]), tong(&[(e[i], ""), (v[i], "t'")])); Ok((Vat::Diem(p), vec![m(format!("\\begin{{cases}} {} \\\\ {} \\\\ {} \\end{{cases}} \\Rightarrow t = {},\\,t' = {}", ve(0), ve(1), ve(2), so(k(o, u)), so(k(e, v)))), m(format!("{} \\cap {} = I{}", goi(self.g, a, "d_1"), goi(self.g, b, "d_2"), bo(q)))])) }
            (Vat::Mp(i), Vat::Cau(j)) => { let (c, r) = cau(self.g, self.ax, j)?; let k = self.g.n[j as usize].i[0]; let (l, d) = self.cach_mat(k, i)?; let ten = self.tam_cau(j); let (s, t) = (goi(self.g, b, "S"), goi(self.g, a, "P")); let mut o = vec![format!("Tâm ${ten}{}$, bán kính $R = {}$", bo(c), so(r)), m(format!("d({ten},\\,{t}) = {l}"))]; if d > r + E { o.push(format!("$d > R$ nên ${t}$ không cắt ${s}$")); return Ok((a, o)); }
                let h = if d > E { let h = self.hinh_chieu(k, a)?; self.doan(k, h, 1); h } else { k }; if (d - r).abs() < E { o.push(format!("$d = R$ nên ${t}$ tiếp xúc ${s}$ tại $H{}$", bo(self.v(h)?))); return Ok((Vat::Diem(h), o)); } self.nut(K::Ring, [j, i, self.ax, 0], [0.0; 2]); let r2 = gon(r * r - d * d); o.push(format!("$d < R$ nên ${t}$ cắt ${s}$ theo đường tròn tâm $H{}$", bo(self.v(h)?))); o.push(m(format!("r = \\sqrt{{R^2 - d^2}} = \\sqrt{{{} - {}}} {}", so(r * r), so(gon(d * d)), bang(r2.sqrt())))); Ok((Vat::Diem(h), o)) }
            (Vat::Dt(x, y, _), Vat::Cau(j)) => { let (c, r) = cau(self.g, self.ax, j)?; let (p, u) = huong_cua(self.g, self.ax, a)?; let d = dai(huong(tru(c, p), u)) / dai(u); let (s, t) = (goi(self.g, a, "d"), goi(self.g, b, "S")); let mut o = vec![m(format!("d({},\\,{s}) {},\\ R = {}", self.tam_cau(j), bang(d), so(r)))]; if d > r + E { o.push(format!("$d > R$ nên ${s}$ không cắt ${t}$")); return Ok((a, o)); } let k = |z: f32, q: &mut Self| -> R<(u32, D)> { let i = q.nut(K::SphCut, [x, y, j, q.ax], [z, 0.0]); Ok((i, q.v(i)?)) }; if (d - r).abs() < E { let f = self.nut(K::Foot, [self.g.n[j as usize].i[0], x, y, 0], [0.0; 2]); o.push(format!("$d = R$ nên ${s}$ tiếp xúc ${t}$ tại $H{}$", bo(self.v(f)?))); return Ok((Vat::Diem(f), o)); }
                let ((i1, v1), (_, v2)) = (k(-1.0, self)?, k(1.0, self)?); o.push(format!("$d < R$ nên ${s}$ cắt ${t}$ tại hai điểm")); if v1.iter().chain(&v2).all(|x| la(*x)) { o.push(m(format!("{},\\ {}", bo(v1), bo(v2)))); } Ok((Vat::Diem(i1), o)) }
            _ => Err("Giao của đường thẳng, mặt phẳng, mặt cầu".into()),
        }
    }
    /// Vị trí tương đối của hai vật, kèm lý do.
    pub fn vi_tri(&mut self, a: Vat, b: Vat) -> R<Loi> {
        let (a, b) = xep(a, b); let (s, t) = (goi(self.g, a, match a { Vat::Diem(_) => "M", Vat::Mp(_) => "P", _ => "d_1" }), goi(self.g, b, match b { Vat::Mp(_) => "Q", _ => "d_2" }));
        match (a, b) {
            (Vat::Dt(..), Vat::Dt(..)) => { let ((o, u), (e, v)) = (huong_cua(self.g, self.ax, a)?, huong_cua(self.g, self.ax, b)?); let w = tru(e, o); let c = huong(u, v); let (mut l, mn) = self.hai_duong(a, b, &s, &t)?;
                if song(u, v) { let trung = dai(huong(u, w)) < E; l = vec![m(format!("\\vec{{u}}_1 = {},\\ \\vec{{u}}_2 = {}", bo(u), bo(v))), format!("$\\vec{{u}}_1,\\,\\vec{{u}}_2$ cùng phương, $M{} \\in {t}$, $M {} {s}$ nên ${s} {} {t}$", bo(e), if trung { "\\in" } else { "\\notin" }, if trung { "\\equiv" } else { "\\parallel" })]; return Ok(l); }
                let k = cham(c, w); let cat = k.abs() / dai(c) < E; l.push(m(format!("[\\vec{{u}}_1,\\,\\vec{{u}}_2] = {},\\ {mn} = {}", bo(c), bo(w)))); l.push(format!("$[\\vec{{u}}_1,\\,\\vec{{u}}_2]\\cdot {mn} = {} = {}$", tich(c, w), if cat { "0".into() } else { format!("{} \\ne 0", so(k)) }));
                l.push(if cat { format!("$\\vec{{u}}_1,\\,\\vec{{u}}_2$ không cùng phương nên ${s}$ và ${t}$ cắt nhau") } else { format!("Vậy ${s}$ và ${t}$ chéo nhau") }); if cat { if let Ok((_, g)) = self.giao(a, b) { l.extend(g); } } if cham(u, v).abs() < E { l.push(m(format!("\\vec{{u}}_1\\cdot \\vec{{u}}_2 = 0 \\Rightarrow {s} \\perp {t}"))); } Ok(l) }
            (Vat::Dt(..), Vat::Mp(i)) => { let ((n, d), (o, u)) = (mp(self.g, self.ax, i)?, huong_cua(self.g, self.ax, a)?); let s = goi(self.g, a, "d"); let t = goi(self.g, b, "P"); let k = cham(n, u); let mut l = vec![m(format!("\\vec{{u}} = {},\\ \\vec{{n}} = {}", bo(u), bo(n))), m(format!("\\vec{{u}}\\cdot \\vec{{n}} = {} = {}", tich(u, n), so(k)))]; if k.abs() < E { l.push(if (cham(n, o) + d).abs() < E { m(format!("M{} \\in {t} \\Rightarrow {s} \\subset {t}", bo(o))) } else { m(format!("M{} \\notin {t} \\Rightarrow {s} \\parallel {t}", bo(o))) }); } else if song(n, u) { l.push(format!("$\\vec{{u}},\\,\\vec{{n}}$ cùng phương nên ${s} \\perp {t}$")); } else { l.push(format!("$\\vec{{u}}\\cdot \\vec{{n}} \\ne 0$ nên ${s}$ cắt ${t}$")); } if k.abs() > E { l.extend(self.giao(a, b)?.1); } Ok(l) }
            (Vat::Mp(i), Vat::Mp(j)) => { let ((n, d), (k, e)) = (mp(self.g, self.ax, i)?, mp(self.g, self.ax, j)?); let mut l = vec![m(format!("\\vec{{n}}_1 = {},\\ \\vec{{n}}_2 = {}", bo(n), bo(k)))]; if song(n, k) { let r = cham(n, k) / cham(k, k); l.push(if (d - r * e).abs() < E { m(format!("{s} \\equiv {t}")) } else { m(format!("\\vec{{n}}_1 = {}\\vec{{n}}_2,\\ D_1 \\ne {}D_2 \\Rightarrow {s} \\parallel {t}", if (r - 1.0).abs() < E { String::new() } else { so(r) }, if (r - 1.0).abs() < E { String::new() } else { so(r) })) }); } else { let c = cham(n, k); l.push(if c.abs() < E { m(format!("\\vec{{n}}_1\\cdot \\vec{{n}}_2 = {} = 0 \\Rightarrow {s} \\perp {t}", tich(n, k))) } else { format!("$\\vec{{n}}_1,\\,\\vec{{n}}_2$ không cùng phương nên ${s}$ cắt ${t}$") }); let (p, q) = self.giao_mat(i, j)?; self.duong(p, q)?; } Ok(l) }
            (Vat::Mp(_) | Vat::Dt(..), Vat::Cau(_)) => Ok(self.giao(a, b)?.1),
            (Vat::Diem(p), Vat::Mp(i)) => { let (n, d) = mp(self.g, self.ax, i)?; let v = self.v(p)?; let k = cham(n, v) + d; Ok(vec![m(format!("{}{} = {} {}", tich(n, v), if d < 0.0 { format!("-{}", so(-d)) } else { format!("+{}", so(d)) }, so(k), if k.abs() < E { format!("\\Rightarrow {s} \\in {t}") } else { format!("\\ne 0 \\Rightarrow {s} \\notin {t}") }))]) }
            (Vat::Diem(p), Vat::Cau(j)) => { let (c, r) = cau(self.g, self.ax, j)?; let d = dai(tru(self.v(p)?, c)); self.doan(p, self.g.n[j as usize].i[0], 0); let t = goi(self.g, b, "S"); let ten = self.tam_cau(j); Ok(vec![m(format!("{ten}{s} {},\\ R = {}", bang(d), so(r))), format!("${s}$ nằm {} ${t}$", if (d - r).abs() < E { "trên" } else if d < r { "trong" } else { "ngoài" })]) }
            (Vat::Cau(i), Vat::Cau(j)) => { let ((c, r), (e, q)) = (cau(self.g, self.ax, i)?, cau(self.g, self.ax, j)?); let d = dai(tru(c, e)); self.doan(self.g.n[i as usize].i[0], self.g.n[j as usize].i[0], 0); Ok(vec![m(format!("I_1I_2 {},\\ R_1+R_2 {},\\ |R_1-R_2| {}", bang(d), bang(r + q), bang((r - q).abs()))), if d > r + q + E { "Hai mặt cầu ở ngoài nhau".into() } else if (d - r - q).abs() < E { "Hai mặt cầu tiếp xúc ngoài".into() } else if (d - (r - q).abs()).abs() < E { "Hai mặt cầu tiếp xúc trong".into() } else if d < (r - q).abs() { "Một mặt cầu nằm trong mặt cầu kia".into() } else { "Hai mặt cầu cắt nhau theo một đường tròn".into() }]) }
            _ => Err("Chọn hai trong số: đường thẳng, mặt phẳng, mặt cầu".into()),
        }
    }

    // ---- lập phương trình theo điều kiện ----
    pub fn trung_truc(&mut self, a: u32, b: u32) -> R<(u32, Loi)> { let (p, q) = (self.v(a)?, self.v(b)?); let n = tru(q, p); if dai(n) < E { return Err("Hai điểm trùng nhau".into()); } self.doan(a, b, 0); let i = self.nut(K::Mid, [a, b, 0, 0], [0.0; 2]); let c = self.v(i)?; let n1 = nguyen(n); let k = self.mat_he(n1, -cham(n1, c))?; let e = self.trong(k, i)?; self.vuong(a, i, e); let t = hai(self.g, a, b).unwrap_or("AB".into()); Ok((k, vec![format!("$I{}$ là trung điểm ${t}$", bo(c)), m(format!("\\vec{{n}} = \\overrightarrow{{{t}}} = {}", bo(n))), m(pt_diem(n, c)), m(pt_mat(n1, -cham(n1, c)))])) }
    pub fn mat_qua(&mut self, p: u32, n: D) -> R<(u32, Loi)> { let c = self.v(p)?; let d = gon(-cham(n, c)); let k = self.mat_he(n, d)?; let mut l = vec![m(format!("\\vec{{n}} = {}", bo(n))), m(pt_diem(n, c)), m(pt_mat(n, d))]; l.dedup(); Ok((k, l)) }
    pub fn cau_4(&mut self, p: [u32; 4]) -> R<(u32, Loi)> {
        let v = [self.v(p[0])?, self.v(p[1])?, self.v(p[2])?, self.v(p[3])?]; let r: Vec<(D, f64)> = (1..4).map(|i| (tru(v[i], v[0]), (cham(v[i], v[i]) - cham(v[0], v[0])) / 2.0)).collect(); let k = cham(huong(r[0].0, r[1].0), r[2].0); if k.abs() < E { return Err("Bốn điểm đồng phẳng nên không có mặt cầu duy nhất".into()); }
        let c = he_so(1.0 / k, cong(cong(he_so(r[0].1, huong(r[1].0, r[2].0)), huong(r[2].0, r[0].0), r[1].1), huong(r[0].0, r[1].0), r[2].1)); let i = diem(self.g, self.ax, c, self.pen); let s = self.mat_cau(i, dai(tru(v[0], c)))?; Ok((s, vec![m("IA^2 = IB^2 = IC^2 = ID^2".into()), m(format!("I{},\\ R {}", bo(c), bang(dai(tru(v[0], c))))), m(pt_cau(c, dai(tru(v[0], c))))]))
    }
    /// Dựng khối từ các đỉnh đã có, cạnh khuất tự thành nét đứt.
    pub fn khoi(&mut self, day: &[u32], tren: &[u32]) -> R<Loi> { for i in day.iter().chain(tren) { self.g.n[*i as usize].line = TOP; } let n = day.len(); for i in 0..n { self.doan(day[i], day[(i + 1) % n], 0); if tren.len() == 1 { self.doan(tren[0], day[i], 0); } else if tren.len() == n { self.doan(day[i], tren[i], 0); self.doan(tren[i], tren[(i + 1) % n], 0); } } Ok(vec![]) }
}
/// Xếp điểm trước, rồi vectơ, đường, mặt phẳng, mặt cầu, để mỗi cặp chỉ phải xét một chiều.
fn xep(a: Vat, b: Vat) -> (Vat, Vat) { let r = |v: Vat| match v { Vat::Diem(_) => 0, Vat::Vt(_) => 1, Vat::Dt(..) => 2, Vat::Mp(_) => 3, Vat::Cau(_) => 4 }; let (a, b) = if r(a) <= r(b) { (a, b) } else { (b, a) }; (a, b) }

/// Thương a/b kèm kết quả, bỏ bước thừa khi mẫu bằng 1 hay phân số đã gọn sẵn.
fn chia_gon(a: f64, b: f64) -> String { let r = a / b; let f = format!("\\dfrac{{{}}}{{{}}}", so(a), so(b)); if (b - 1.0).abs() < E || so(r) == f { so(r) } else { format!("{f} {}", bang(r)) } }
/// Các phép làm bằng cách bấm chọn vật trên hình.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phep { Khong, Vecto, Doan, Duong, Mat, Cau, Cong, Tru, VoHuong, CoHuong, CungPhuong, Phuong, PhuongTrinh, KhoangCach, Goc, Giao, Chieu, DoiXung, ViTri, ToaDo }
impl Lam<'_> {
    /// Hai đầu của đường thẳng hay vectơ.
    fn hai_dau(&self, v: Vat) -> Option<(u32, u32)> { match v { Vat::Vt(i) => Some((self.g.n[i as usize].i[0], self.g.n[i as usize].i[1])), Vat::Dt(a, b, _) => Some((a, b)), _ => None } }
    pub fn bam(&mut self, p: Phep, v: &[Vat]) -> R<Loi> {
        let (a, b) = (*v.first().ok_or("Chưa chọn gì")?, v.get(1).copied()); if matches!(p, Phep::Phuong | Phep::PhuongTrinh | Phep::ToaDo) { return match (p, a) { (Phep::Phuong, _) => self.phuong(a), (Phep::PhuongTrinh, _) => self.phuong_trinh(a), (_, Vat::Diem(i)) => self.hop(i), (_, Vat::Vt(_)) => { let u = huong_cua(self.g, self.ax, a)?.1; let mut l = vec![m(format!("{} = {}", goi(self.g, a, "u"), bo(u)))]; l.extend(self.do_dai(a)?); Ok(l) } _ => Err("Chọn điểm hoặc vectơ".into()) }; }
        let b = b.ok_or("Cần chọn hai đối tượng")?; let diem = |v: Vat| if let Vat::Diem(i) = v { Ok(i) } else { Err("Cần chọn điểm trước".to_string()) }; let nul = |_: u32| -> Loi { vec![] };
        Ok(match p {
            Phep::Vecto => { let (x, y) = (diem(a)?, diem(b)?); if dai(tru(self.v(x)?, self.v(y)?)) < E { return Err("Hai điểm trùng nhau".into()); } nul(self.vecto(x, y)) } Phep::Doan => nul(self.doan(diem(a)?, diem(b)?, 0)),
            Phep::Duong => { let x = diem(a)?; match b { Vat::Diem(y) => nul(self.duong(x, y)?), Vat::Mp(i) => { let e = self.tam(K::Nrm, [x, i, self.ax, 0], [1.0, 0.0]); nul(self.duong(x, e)?) } _ => { let (s, t) = self.hai_dau(b).ok_or("Chọn điểm, đường thẳng hoặc mặt phẳng")?; let e = self.tam(K::Sum, [x, t, s, 0], [0.0; 2]); nul(self.duong(x, e)?) } } }
            Phep::Mat => { let x = diem(a)?; match b { Vat::Diem(y) => nul(self.mat3(x, y, diem(*v.get(2).ok_or("Cần chọn ba điểm")?)?)?), Vat::Mp(i) => { let n = mp(self.g, self.ax, i)?.0; self.mat_qua(x, n)?.1 } Vat::Vt(_) => { let n = huong_cua(self.g, self.ax, b)?.1; self.mat_qua(x, n)?.1 } Vat::Dt(s, t, _) => nul(self.mat3(x, s, t)?), _ => return Err("Chọn điểm, vectơ, đường thẳng hoặc mặt phẳng".into()) } }
            Phep::Cau => { let x = diem(a)?; let c = self.v(x)?; let r = match b { Vat::Diem(y) => dai(tru(self.v(y)?, c)), Vat::Mp(i) => { let r = self.cach_mat(x, i)?.1; if r > E { let h = self.hinh_chieu(x, b)?; self.doan(x, h, 0); let q = self.trong(i, h)?; self.vuong(x, h, q); } r } _ => return Err("Chọn điểm hoặc mặt phẳng".into()) }; self.mat_cau(x, r)?; vec![m(format!("{}{},\\ R = {}", goi(self.g, a, "I"), bo(c), so(r))), m(pt_cau(c, r))] }
            Phep::Cong => self.cong_vt(a, b, 1.0)?.1, Phep::Tru => self.cong_vt(a, b, -1.0)?.1, Phep::VoHuong => self.vo_huong(a, b)?, Phep::CoHuong => self.co_huong(a, b)?.1, Phep::CungPhuong => self.cung_phuong(a, b)?,
            Phep::KhoangCach => self.khoang_cach(a, b)?, Phep::Goc => self.goc_giua(a, b)?, Phep::Giao => self.giao(a, b)?.1, Phep::Chieu => self.chieu(a, b)?.1, Phep::DoiXung => self.doi_xung(a, b)?.1, Phep::ViTri => self.vi_tri(a, b)?, _ => vec![],
        })
    }
}

// ---- đọc lệnh gõ tay ----
/// Đa thức theo x, y, z, t: đủ cho phương trình đường, mặt phẳng và mặt cầu.
#[derive(Clone, Debug, Default)]
struct Da(Vec<([u8; 4], f64)>);
impl Da {
    fn so(v: f64) -> Da { Da(vec![([0; 4], v)]) }
    fn he(&self, m: [u8; 4]) -> f64 { self.0.iter().find(|q| q.0 == m).map_or(0.0, |q| q.1) }
    fn cong(mut self, o: &Da, k: f64) -> Da { for (m, v) in &o.0 { match self.0.iter_mut().find(|q| q.0 == *m) { Some(q) => q.1 += v * k, None => self.0.push((*m, v * k)) } } self }
    fn nhan(&self, o: &Da) -> Da { let mut r = Da::default(); for (a, x) in &self.0 { for (b, y) in &o.0 { let mut m = *a; for i in 0..4 { m[i] = m[i].saturating_add(b[i]); } r = r.cong(&Da(vec![(m, x * y)]), 1.0); } } r }
    fn bac(&self) -> u8 { self.0.iter().filter(|q| q.1.abs() > 1e-9).map(|q| q.0.iter().fold(0u8, |a, b| a.saturating_add(*b))).max().unwrap_or(0) }
    fn hang(&self) -> f64 { self.he([0; 4]) }
    fn bien(&self, k: usize) -> f64 { let mut m = [0; 4]; m[k] = 1; self.he(m) }
}
struct Doc<'a> { c: &'a [char], i: usize, sau: u32 }
impl Doc<'_> {
    fn xem(&self) -> Option<char> { self.c.get(self.i).copied() }
    fn tong(&mut self) -> R<Da> { self.sau += 1; if self.sau > 40 { return Err("Biểu thức lồng quá sâu".into()); } let mut o = Da::default(); let mut k = 1.0; if let Some(c @ ('+' | '-')) = self.xem() { self.i += 1; if c == '-' { k = -1.0; } } loop { let t = self.tich()?; o = o.cong(&t, k); match self.xem() { Some('+') => k = 1.0, Some('-') => k = -1.0, _ => break } self.i += 1; } self.sau -= 1; Ok(o) }
    fn tich(&mut self) -> R<Da> { let mut o = self.mu()?; loop { match self.xem() { Some('*' | '·' | '×') => { self.i += 1; o = o.nhan(&self.mu()?); } Some('/' | ':') => { self.i += 1; let d = self.mu()?; let v = d.hang(); if d.bac() > 0 || v.abs() < 1e-12 { return Err("Mẫu phải là một số khác 0".into()); } o = o.nhan(&Da::so(1.0 / v)); } Some(c) if c.is_ascii_digit() || matches!(c, '(' | '√' | 'x' | 'y' | 'z' | 't') => { o = o.nhan(&self.mu()?); } _ => return Ok(o) } } }
    fn mu(&mut self) -> R<Da> { let a = self.goc()?; let n = match self.xem() { Some('²') => { self.i += 1; 2 } Some('^') => { self.i += 1; let n = self.goc()?; if n.bac() > 0 { return Err("Số mũ phải là 0, 1 hoặc 2".into()); } let n = n.hang(); if n.fract() != 0.0 { return Err("Số mũ phải là 0, 1 hoặc 2".into()); } n as u32 } _ => return Ok(a) }; match n { 0 => Ok(Da::so(1.0)), 1 => Ok(a), 2 => Ok(a.nhan(&a)), _ => Err("Phương trình chỉ có bậc 1 hoặc 2".into()) } }
    fn goc(&mut self) -> R<Da> {
        match self.xem() {
            Some('(') => { self.i += 1; let v = self.tong()?; if self.xem() != Some(')') { return Err("Thiếu dấu )".into()); } self.i += 1; Ok(v) }
            Some('√') => { self.i += 1; let v = self.goc()?; if v.bac() > 0 || v.hang() < 0.0 { return Err("Trong căn phải là số không âm".into()); } Ok(Da::so(v.hang().sqrt())) }
            Some('-') => { self.i += 1; Ok(Da::so(-1.0).nhan(&self.mu()?)) }
            Some(c) if c.is_ascii_digit() => { let mut s = String::new(); while let Some(c) = self.xem() { let so = c.is_ascii_digit() || matches!(c, ',' | '.') && self.c.get(self.i + 1).is_some_and(|c| c.is_ascii_digit()) && !s.contains('.'); if !so { break; } s.push(if c == ',' { '.' } else { c }); self.i += 1; } let v: f64 = s.parse().map_err(|_| "Số chưa đúng".to_string())?; if v > 1e6 { return Err("Số quá lớn".into()); } Ok(Da::so(v)) }
            Some(c) if "xyzt".contains(c) => { self.i += 1; let mut m = [0; 4]; m["xyzt".find(c).unwrap()] = 1; Ok(Da(vec![(m, 1.0)])) }
            Some(c) => Err(format!("Chưa hiểu chữ {c}")), None => Err("Biểu thức còn thiếu".into()),
        }
    }
}
fn bieu(s: &str) -> R<Da> { let c: Vec<char> = s.chars().collect(); let mut d = Doc { c: &c, i: 0, sau: 0 }; let v = d.tong()?; if d.i < c.len() { return Err(format!("Chưa hiểu từ chỗ {}", c[d.i..].iter().take(6).collect::<String>())); } Ok(v) }
fn mot_so(s: &str) -> R<f64> { let v = bieu(s)?; if v.bac() > 0 { return Err(format!("{s} phải là một số")); } Ok(v.hang()) }
/// Cắt theo dấu ngăn ở mức ngoài cùng, không cắt trong ngoặc.
fn cat(s: &str, d: char) -> Vec<String> { let mut o = vec![String::new()]; let mut k = 0; for c in s.chars() { if "([".contains(c) { k += 1; } if ")]".contains(c) { k -= 1; } if c == d && k == 0 { o.push(String::new()); } else { o.last_mut().unwrap().push(c); } } o }
/// Bộ ba số `(a;b;c)`; chấp nhận dấu phẩy nếu không có dấu chấm phẩy.
fn bo_ba(s: &str) -> Option<R<D>> { let t = s.strip_prefix('(')?.strip_suffix(')')?; let v = if t.contains(';') { cat(t, ';') } else { cat(t, ',') }; if v.len() != 3 { return None; } Some((|| { let mut o = [0.0; 3]; for k in 0..3 { o[k] = mot_so(&v[k])?; if o[k].abs() > 200.0 { return Err("Tọa độ lớn quá, hình không vừa bảng".into()); } } Ok(o) })()) }
/// Tách chuỗi tên điểm liền nhau, ví dụ `ABA'`.
fn cac_diem(s: &str) -> Option<Vec<u8>> { let mut o: Vec<u8> = vec![]; for c in s.chars() { if c.is_ascii_uppercase() { o.push(c as u8); } else if matches!(c, '\'' | '’' | '′') { let l = o.last_mut()?; if *l & 0x80 != 0 { return None; } *l |= 0x80; } else { return None; } } (!o.is_empty()).then_some(o) }
/// Tên đường hay vectơ: một chữ, có thể kèm một chữ số.
fn ten_nho(s: &str) -> Option<(u8, u8)> { let mut c = s.chars(); let a = c.next()?; if !(a.is_ascii_lowercase() || a == 'Δ') { return None; } let n = ma(a)?; match c.next() { None => Some((n, 0)), Some('\'' | '’' | '′') => c.next().is_none().then_some((n | 0x80, 0)), Some(d) => { let d = d.to_digit(10)?; (c.next().is_none() && d > 0).then_some((n, d as u8)) } } }

impl Lam<'_> {
    fn thuoc(&self, i: usize) -> bool { let g = &self.g; let b = g.n[self.ax as usize].i[0]; let s = g.space(); let n = &g.n[i]; if n.k == K::Seg { crate::khong_gian::owner(n, &s.base) == b } else { s.base[i] == b } }
    fn diem_ten(&mut self, n: u8) -> R<u32> { if let Some(i) = (0..self.g.n.len()).rev().find(|&i| self.g.n[i].k.is_point() && self.g.n[i].name == n && (self.g.n[i].vis || n == b'O') && self.thuoc(i)) { return Ok(i as u32); } if n == b'O' { return Ok(self.goc()); } Err(format!("Chưa có điểm {}", ten(n))) }
    fn nho_ten(&self, n: (u8, u8)) -> Option<Vat> { (0..self.g.n.len()).rev().find(|&i| { let q = &self.g.n[i]; q.vis && matches!(q.k, K::Seg | K::Ln3) && q.name == n.0 && (q.f[1] as u8) == n.1 && self.thuoc(i) }).map(|i| { let q = &self.g.n[i]; if q.k == K::Seg && q.line == 2 { Vat::Vt(i as u32) } else { Vat::Dt(q.i[0], q.i[1], i as u32) } }) }
    fn mat_ten(&self, n: u8) -> Option<Vat> { (0..self.g.n.len()).rev().find(|&i| { let q = &self.g.n[i]; q.vis && matches!(q.k, K::Pl3c | K::Pl3p | K::Sph) && q.name == n && self.thuoc(i) }).map(|i| if self.g.n[i].k == K::Sph { Vat::Cau(i as u32) } else { Vat::Mp(i as u32) }) }
    /// Vật theo tên. Tên chưa có mà dựng được ngay (Oxy, ABC, AB) thì dựng.
    fn vat(&mut self, s: &str) -> R<Vat> {
        let t = s.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(s); let ngoac = t.len() != s.len();
        match t { "Oxy" | "Oyx" => return Ok(Vat::Mp(self.mat_he([0.0, 0.0, 1.0], 0.0)?)), "Oxz" | "Ozx" => return Ok(Vat::Mp(self.mat_he([0.0, 1.0, 0.0], 0.0)?)), "Oyz" | "Ozy" => return Ok(Vat::Mp(self.mat_he([1.0, 0.0, 0.0], 0.0)?)), "Ox" | "Oy" | "Oz" => { let mut v = [0.0; 3]; v[t.bytes().last().unwrap() as usize - b'x' as usize] = 1.0; let (a, b) = (self.goc(), self.an(v)); return Ok(Vat::Dt(a, b, NONE)); } _ => {} }
        if let Some(v) = bo_ba(s) { let v = v?; let (o, e) = (self.goc(), self.an(v)); return Ok(Vat::Vt(self.vecto(o, e))); } if let Some(t) = s.strip_prefix("vt") { return self.vat_vt(t); }
        let mut c = t.chars(); if let (Some(a), None) = (c.next(), c.next()) { if ngoac || a.is_lowercase() && "αβγ".contains(a) { return ma(a).and_then(|n| self.mat_ten(n)).ok_or(format!("Chưa có mặt ({a})")); } }
        if let Some(v) = cac_diem(t) { return match v.len() { 1 => match self.diem_ten(v[0]) { Ok(i) => Ok(Vat::Diem(i)), Err(e) => self.mat_ten(v[0]).ok_or(e) }, 2 => { let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); let i = self.doan(a, b, 0); Ok(Vat::Dt(a, b, i)) } 3 => { let (a, b, c) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?, self.diem_ten(v[2])?); Ok(Vat::Mp(self.mat3(a, b, c)?)) } _ => Err(format!("Chưa hiểu {s}")) }; }
        if let Some(n) = ten_nho(t) { return self.nho_ten(n).ok_or(format!("Chưa có {t}")); } Err(format!("Chưa hiểu {s}"))
    }
    /// Vectơ: tên, hai điểm, hoặc bộ ba số.
    fn vat_vt(&mut self, s: &str) -> R<Vat> { let s = s.strip_prefix("vt").unwrap_or(s); if let Some(v) = cac_diem(s).filter(|v| v.len() == 2) { let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); if dai(tru(self.v(a)?, self.v(b)?)) < E { return Err("Hai điểm trùng nhau".into()); } return Ok(Vat::Vt(self.vecto(a, b))); } match self.vat(s)? { v @ Vat::Vt(_) => Ok(v), _ => Err(format!("{s} không phải vectơ")) } }
    /// Giá trị một vectơ mà không vẽ thêm gì.
    fn gia(&mut self, s: &str) -> R<D> { let s = s.strip_prefix("vt").unwrap_or(s); if let Some(v) = bo_ba(s) { return v; } if let Some(t) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) { let v = cat(t, ','); if v.len() == 2 { return Ok(huong(self.gia(&v[0])?, self.gia(&v[1])?)); } } if let Some(v) = cac_diem(s).filter(|v| v.len() == 2) { let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); return Ok(tru(self.v(b)?, self.v(a)?).map(gon)); } let v = self.vat(s)?; Ok(huong_cua(self.g, self.ax, v)?.1) }
    fn dat_ten(&mut self, i: u32, n: (u8, u8)) { self.g.n[i as usize].name = n.0; if n.1 > 0 { self.g.n[i as usize].f[1] = n.1 as f32; } }
    fn qua(&mut self, s: &str) -> R<u32> { if let Some(v) = bo_ba(s) { let v = v?; return Ok(self.an(v)); } match self.vat(s)? { Vat::Diem(i) => Ok(i), _ => Err(format!("{s} phải là một điểm")) } }

    fn dong_duong(&mut self, s: &str) -> R<u32> { let s = &loi_van(s);
        if s.matches('=').count() >= 2 {
            let (mut o, mut u) = ([0.0; 3], [0.0; 3]);
            if s.contains('t') { let v = if s.contains(';') { cat(s, ';') } else { let mut v: Vec<String> = vec![]; for p in cat(s, ',') { if p.contains('=') || v.is_empty() { v.push(p); } else { let l = v.last_mut().unwrap(); l.push(','); l.push_str(&p); } } v }; if v.len() != 3 { return Err("Cần đủ ba dòng x, y, z, ví dụ x=1+2t; y=t; z=3".into()); } let mut co = [false; 3];
                for p in v { let (a, b) = p.split_once('=').ok_or("Thiếu dấu =")?; let k = "xyz".find(a).filter(|_| a.len() == 1).ok_or("Mỗi phần phải bắt đầu bằng x=, y= hoặc z=")?; let b = bieu(b)?; if b.bac() > 1 || (0..3).any(|k| b.bien(k) != 0.0) { return Err("Vế phải chỉ có số và t".into()); } co[k] = true; o[k] = b.hang(); u[k] = b.bien(3); } if co != [true; 3] { return Err("Cần đủ x, y và z".into()); } }
            else { let v = cat(s, '='); if v.len() != 3 { return Err("Phương trình chính tắc có đúng hai dấu =".into()); } let mut co = [false; 3]; for p in v { let b = bieu(&p).map_err(|e| if e.starts_with("Mẫu") { "Mẫu bằng 0 thì đường không có phương trình chính tắc. Nhập dạng tham số".to_string() } else { e })?; let k = (0..3).find(|k| b.bien(*k).abs() > 1e-9).ok_or("Mỗi phân số phải có một trong x, y, z")?; if b.bac() > 1 || co[k] || (0..3).any(|j| j != k && b.bien(j).abs() > 1e-9) { return Err("Mỗi phân số chỉ có một trong x, y, z".into()); } co[k] = true; u[k] = 1.0 / b.bien(k); o[k] = -b.hang() / b.bien(k); } }
            if dai(u) < E { return Err("Vectơ chỉ phương phải khác vectơ không".into()); } let u = u.map(gon); let (a, b) = (self.an(o), self.an(cong(o, u, 1.0))); return self.duong(a, b);
        }
        if let Some(v) = cac_diem(s).filter(|v| v.len() == 2) { let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); return self.duong(a, b); }
        let v = if s.contains(';') && cat(s, ';').len() == 2 { cat(s, ';') } else { cat(s, ',') }; if v.len() != 2 { return Err("Đường thẳng: nhập điểm và vectơ, ví dụ d: A, u; hoặc d: AB; hoặc phương trình".into()); } let p = self.qua(&v[0])?; let w = v[1].as_str();
        if let Some(t) = w.strip_prefix('⊥') { return match self.vat(t)? { Vat::Mp(i) => { let e = self.tam(K::Nrm, [p, i, self.ax, 0], [1.0, 0.0]); self.duong(p, e) } _ => Err("Sau dấu ⊥ phải là mặt phẳng".into()) }; }
        let w = w.strip_prefix("//").or(w.strip_prefix("u=")).unwrap_or(w); if let Some(x) = bo_ba(w) { let x = x?; if dai(x) < E { return Err("Vectơ chỉ phương phải khác vectơ không".into()); } let e = self.v(p)?; let b = self.an(cong(e, x, 1.0)); return self.duong(p, b); }
        if w.starts_with('[') { let x = self.gia(w)?; if dai(x) < E { return Err("Hai vectơ cùng phương".into()); } let e = self.v(p)?; let b = self.an(cong(e, nguyen(x), 1.0)); return self.duong(p, b); }
        let x = if cac_diem(w).is_some() { self.vat_vt(w)? } else { self.vat(w)? }; let (a, b) = match x { Vat::Vt(i) => (self.g.n[i as usize].i[0], self.g.n[i as usize].i[1]), Vat::Dt(a, b, _) => (a, b), _ => return Err(format!("{w} phải là vectơ hoặc đường thẳng")) }; let e = self.tam(K::Sum, [p, b, a, 0], [0.0; 2]); self.duong(p, e)
    }
    fn dong_mat(&mut self, s: &str, l: &mut Loi) -> R<u32> { let s = &loi_van(s);
        if let Some((a, b)) = s.split_once('=').filter(|(a, _)| !a.contains(',')) { let d = bieu(a)?.cong(&bieu(b)?, -1.0); let q = |k: usize| { let mut m = [0; 4]; m[k] = 2; d.he(m) }; if d.bien(3) != 0.0 { return Err("Phương trình mặt không có t".into()); }
            if d.bac() == 2 { let a = q(0); if a.abs() < 1e-9 || (q(1) - a).abs() > 1e-9 || (q(2) - a).abs() > 1e-9 || d.0.iter().any(|(m, v)| v.abs() > 1e-9 && m.iter().sum::<u8>() == 2 && !m.contains(&2)) { return Err("Đây không phải phương trình mặt cầu: hệ số của x², y², z² phải bằng nhau".into()); } let c = [0, 1, 2].map(|k| gon(-d.bien(k) / a / 2.0)); let r = cham(c, c) - d.hang() / a; if r <= 1e-9 { return Err(format!("Không phải mặt cầu vì R² = {}", so_thuong(r))); } l.push(format!("Tâm $I{}$, bán kính $R = {}$", bo(c), so(r.sqrt()))); let i = diem(self.g, self.ax, c, self.pen); return self.mat_cau(i, r.sqrt()); }
            return self.mat_he([d.bien(0), d.bien(1), d.bien(2)], d.hang()); }
        if let Some(t) = s.strip_prefix("trungtrực").or(s.strip_prefix("trungtruc")) { let v = cac_diem(t).filter(|v| v.len() == 2).ok_or("Nhập trung trực AB")?; let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); let (i, o) = self.trung_truc(a, b)?; l.extend(o); return Ok(i); }
        if let Some(t) = s.strip_prefix("đườngkính").or(s.strip_prefix("duongkinh")) { let v = cac_diem(t).filter(|v| v.len() == 2).ok_or("Nhập đường kính AB")?; let (a, b) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?); let r = dai(tru(self.v(a)?, self.v(b)?)) / 2.0; if r < E { return Err("Hai điểm trùng nhau".into()); } self.doan(a, b, 0); let i = self.nut(K::Mid, [a, b, 0, 0], [0.0; 2]); let c = self.v(i)?; l.push(m(format!("I{},\\ R = \\dfrac{{1}}{{2}}{} {}", bo(c), hai(self.g, a, b).unwrap(), bang(r)))); l.push(m(pt_cau(c, r))); return self.mat_cau(i, r); }
        if let Some(v) = cac_diem(s) { return match v.len() { 3 => { let (a, b, c) = (self.diem_ten(v[0])?, self.diem_ten(v[1])?, self.diem_ten(v[2])?); let i = self.mat3(a, b, c)?; Ok(i) } 4 => { let mut p = [0; 4]; for k in 0..4 { p[k] = self.diem_ten(v[k])?; } let (i, o) = self.cau_4(p)?; l.extend(o); Ok(i) } _ => Err("Mặt phẳng cần ba điểm, mặt cầu cần bốn điểm".into()) }; }
        let v = cat(s, ','); if v.len() < 2 || v.len() > 3 { return Err("Nhập phương trình, ba điểm, hoặc điểm và vectơ pháp tuyến, ví dụ (P): A, (1;2;3)".into()); } let p = self.qua(&v[0])?; let w = v[1].clone();
        if let Some(r) = w.strip_prefix("R=").or(w.strip_prefix("r=")) { self.g.n[p as usize].vis = true; return self.mat_cau(p, mot_so(r)?).inspect(|_| {}); }
        if let Some(t) = w.strip_prefix("quađiểm").or(w.strip_prefix("qua")) { let q = self.qua(t)?; let r = dai(tru(self.v(q)?, self.v(p)?)); self.doan(p, q, 0); let c = self.v(p)?; l.push(m(format!("R = {}{} {}", goi(self.g, Vat::Diem(p), "I"), ten_diem(self.g, q).unwrap_or("A".into()), bang(r)))); l.push(m(pt_cau(c, r))); return self.mat_cau(p, r); }
        if let Some(t) = w.strip_prefix("tiếpxúc").or(w.strip_prefix("tiepxuc")) { let Vat::Mp(i) = self.vat(t)? else { return Err("Sau chữ tiếp xúc phải là mặt phẳng".into()) }; let (o, r) = self.cach_mat(p, i)?; if r < E { return Err("Tâm nằm trên mặt phẳng".into()); } let h = self.hinh_chieu(p, Vat::Mp(i))?; self.doan(p, h, 0); let q = self.trong(i, h)?; self.vuong(p, h, q); let c = self.v(p)?; l.push(m(format!("R = d(I,\\,{}) = {o}", goi(self.g, Vat::Mp(i), "P")))); l.push(m(pt_cau(c, r))); return self.mat_cau(p, r); }
        if v.len() == 3 { let (a, b) = (self.gia(&v[1])?, self.gia(&v[2])?); let n = huong(a, b); if dai(n) < E { return Err("Hai vectơ chỉ phương cùng phương".into()); } l.push(m(format!("\\vec{{n}} = [{},\\,{}] = {}", bo(a), bo(b), bo(n)))); let k = nguyen(n); if dai(tru(k, n)) > E { let t = l.pop().unwrap().replace("\\vec{n} = ", ""); l.push(format!("{t}, chọn $\\vec{{n}} = {}$", bo(k))); } let (i, o) = self.mat_qua(p, k)?; l.extend(o.into_iter().skip(1)); return Ok(i); }
        if let Some(t) = w.strip_prefix("//") { let Vat::Mp(i) = self.vat(t)? else { return Err("Sau dấu // phải là mặt phẳng".into()) }; let n = mp(self.g, self.ax, i)?.0; let (i, o) = self.mat_qua(p, n)?; l.extend(o); return Ok(i); }
        let w = w.strip_prefix('⊥').or(w.strip_prefix("n=")).unwrap_or(&w).to_string(); let n = match self.vat(&w) { Ok(Vat::Dt(x, y, _)) if ten_nho(&w).is_some() => { let (o, u) = huong_cua(self.g, self.ax, Vat::Dt(x, y, NONE))?; let _ = o; if v[1].starts_with('⊥') { u } else { let c = tru(self.v(p)?, o); let n = huong(u, c); if dai(n) < E { return Err("Điểm nằm trên đường thẳng".into()); } nguyen(n) } } _ => self.gia(&w)? }; if dai(n) < E { return Err("Vectơ pháp tuyến phải khác vectơ không".into()); } let (i, o) = self.mat_qua(p, n)?; l.extend(o); Ok(i)
    }
    /// Một dòng lệnh. Trả về lời giải.
    pub fn dong(&mut self, s: &str) -> R<Loi> {
        let mut l: Loi = vec![]; let goi_ham = |t: &[&str]| t.iter().find_map(|h| s.strip_prefix(*h)).and_then(|r| r.strip_prefix('(')).and_then(|r| r.strip_suffix(')')).map(|r| r.to_string());
        // (P): ... và (S): ...
        if let Some((a, b)) = s.split_once(':').filter(|(a, _)| a.starts_with('(') && a.ends_with(')')) { let t: Vec<char> = a[1..a.len() - 1].chars().collect(); let n = match t[..] { [c] => ma(c), [c, '\'' | '’' | '′'] => ma(c).map(|n| n | 0x80), _ => None }.ok_or("Tên mặt là một chữ, ví dụ (P) hoặc (α)")?; let i = self.dong_mat(b, &mut l)?; self.dat_ten(i, (n, 0)); for t in l.iter_mut() { if t.starts_with('$') && t.contains('=') && t.contains('x') && t.contains('z') && !t.contains(':') { *t = format!("$({}): {}", ten(n), &t[1..]); } } if l.is_empty() { let v = if self.g.n[i as usize].k == K::Sph { Vat::Cau(i) } else { Vat::Mp(i) }; if self.g.n[i as usize].k != K::Pl3c { l = self.phuong_trinh(v)?; } } return Ok(l); }
        if let Some((a, b)) = s.split_once(':').filter(|(a, _)| ten_nho(a).is_some()) { let i = self.dong_duong(b)?; self.dat_ten(i, ten_nho(a).unwrap()); let q = self.g.n[i as usize].i; return if b.matches('=').count() >= 2 { Ok(l) } else { self.phuong_trinh(Vat::Dt(q[0], q[1], i)) }; }
        if let Some((a, b)) = s.split_once('=').or_else(|| s.find('(').map(|i| s.split_at(i))) {
            if let Some(v) = cac_diem(a).filter(|v| v.len() == 1) { if let Some(p) = bo_ba(b) { let p = p?; if let Ok(i) = self.diem_ten(v[0]) { if self.g.n[i as usize].k == K::P3 && self.g.n[i as usize].vis { let u = self.g.n[self.ax as usize].f[0]; let n = &mut self.g.n[i as usize]; n.f = [p[0] as f32 * u, p[1] as f32 * u]; n.i[1] = (p[2] as f32 * u).to_bits(); return Ok(l); } } let i = diem(self.g, self.ax, p, self.pen); self.g.n[i as usize].name = v[0]; return Ok(l); }
                if s.contains('=') { let i = match self.dong_diem(b)? { Some((i, o)) => { l = dat_lai(o, b, &ten(v[0])); i } None => return Err(format!("Chưa hiểu {b}")) }; self.g.n[i as usize].name = v[0]; self.g.n[i as usize].vis = true; return Ok(l); } }
            if let Some(n) = ten_nho(a) { let (b, tai) = match b.split_once("tại").or(b.split_once('@')) { Some((b, t)) => (b, Some(t)), None => (b, None) };
                if let Some(v) = bo_ba(b) { let v = v?; if dai(v) < E { return Err("Vectơ không thì không vẽ được mũi tên".into()); } let o = match tai { Some(t) => self.qua(t)?, None => self.goc() }; let c = self.v(o)?; let e = self.an(cong(c, v, 1.0)); let w = self.vecto(o, e); self.dat_ten(w, n); return Ok(l); }
                if s.contains('=') { let (w, o) = self.bieu_vt(b)?; self.dat_ten(w, n); if o.is_empty() { let q = self.g.n[w as usize].i; if let Some(t) = hai(self.g, q[0], q[1]) { let (x, y) = (self.v(q[0])?, self.v(q[1])?); return Ok(vec![m(format!("{} = \\overrightarrow{{{t}}} = {} = {}", goi(self.g, Vat::Vt(w), "u"), ba([0, 1, 2].map(|k| format!("{}-{}", so(y[k]), ng(x[k])))), bo(tru(y, x).map(gon))))]); } } return Ok(o); } }
        }
        if let Some(t) = goi_ham(&["d", "k/c", "khoảngcách"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return self.khoang_cach(a, b); } }
        if let Some(t) = goi_ham(&["góc", "goc"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return self.goc_giua(a, b); } }
        if let Some(t) = goi_ham(&["giao"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return Ok(self.giao(a, b)?.1); } }
        if let Some(t) = goi_ham(&["vịtrí", "vitri"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return self.vi_tri(a, b); } }
        if let Some(t) = goi_ham(&["chiếu", "chieu"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return Ok(self.chieu(a, b)?.1); } }
        if let Some(t) = goi_ham(&["đốixứng", "doixung"]) { let v = cat(&t, ','); if v.len() == 2 { let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); return Ok(self.doi_xung(a, b)?.1); } }
        if let Some(v) = goi_ham(&["V"]).and_then(|t| cac_diem(&t.replace('.', ""))) { if v.len() != 4 { return Err("Thể tích tứ diện cần bốn điểm, ví dụ V(ABCD)".into()); } let mut p = [0; 4]; for k in 0..4 { p[k] = self.diem_ten(v[k])?; } return self.the_tich(p); }
        if let Some(v) = goi_ham(&["S"]).and_then(|t| cac_diem(&t)) { if v.len() != 3 { return Err("Diện tích tam giác cần ba điểm, ví dụ S(ABC)".into()); } let p = [self.diem_ten(v[0])?, self.diem_ten(v[1])?, self.diem_ten(v[2])?]; return self.dien_tich(p[0], p[1], p[2]); }
        for h in ["trungđiểm", "trungdiem", "trọngtâm", "trongtam"] { if s.starts_with(h) { return Ok(self.dong_diem(s)?.map(|q| q.1).unwrap_or_default()); } }
        for h in ["hộp", "hop"] { if let Some(t) = s.strip_prefix(h) { let i = self.qua(t)?; return self.hop(i); } }
        for h in ["vtpt", "vtcp"] { if let Some(t) = s.strip_prefix(h) { let v = self.vat(t)?; return self.phuong(v); } }
        if let Some(t) = s.strip_prefix("pt") { let v = self.vat(t)?; return self.phuong_trinh(v); }
        for h in ["khối", "khoi"] { if let Some(t) = s.strip_prefix(h) { let (a, b) = t.split_once('.').ok_or("Nhập khối S.ABCD hoặc khối ABC.A'B'C'")?; let (a, b) = cac_diem(a).zip(cac_diem(b)).ok_or("Tên đỉnh là chữ in hoa")?; let (d, t) = if a.len() == 1 { (b, a) } else { (a, b) }; if d.len() < 3 || t.len() != 1 && t.len() != d.len() { return Err("Hai đáy phải cùng số đỉnh".into()); } let f = |v: Vec<u8>, q: &mut Self| v.into_iter().map(|n| q.diem_ten(n)).collect::<R<Vec<u32>>>(); let (d, t) = (f(d, self)?, f(t, self)?); return self.khoi(&d, &t); } }
        if let Some(t) = s.strip_prefix('|').and_then(|t| t.strip_suffix('|')) { let v = self.vat_vt(t)?; return self.do_dai(v); }
        if let Some((a, b)) = s.split_once("//") { let (a, b) = (self.vat_vt(a)?, self.vat_vt(b)?); return self.cung_phuong(a, b); }
        if s.starts_with('[') && s.ends_with(']') { let v = cat(&s[1..s.len() - 1], ','); if v.len() == 2 { let (a, b) = (self.vat_vt(&v[0])?, self.vat_vt(&v[1])?); return Ok(self.co_huong(a, b)?.1); } }
        if let Some((a, b)) = s.split_once(['·', '*']).or_else(|| s.split_once('.')) { if ten_nho(a).is_some() || a.starts_with("vt") || cac_diem(a).is_some_and(|v| v.len() == 2) { let (a, b) = (self.vat_vt(a)?, self.vat_vt(b)?); return self.vo_huong(a, b); } }
        if let Some(t) = s.strip_prefix("vt") { if t.find(['+', '-']).is_none() { self.vat_vt(t)?; return Ok(l); } }
        if let Some(v) = cac_diem(s) { let p = v.iter().map(|n| self.diem_ten(*n)).collect::<R<Vec<u32>>>()?; for i in 0..p.len() { for j in i + 1..p.len() { self.doan(p[i], p[j], 0); } } if p.len() == 4 { for i in &p { self.g.n[*i as usize].line = TOP; } } return Ok(l); }
        if s == "Oxy" || s == "Oxz" || s == "Oyz" || s == "(Oxy)" || s == "(Oxz)" || s == "(Oyz)" { self.vat(s)?; return Ok(l); }
        match self.bieu_vt(s) { Ok(q) => Ok(q.1), Err(e) if e.starts_with("Chưa hiểu") => Err(format!("Chưa hiểu: {s}")), Err(e) => Err(e) }
    }
    /// Vế phải là một điểm dựng được: trung điểm, trọng tâm, hình chiếu, giao, đối xứng.
    fn dong_diem(&mut self, s: &str) -> R<Option<(u32, Loi)>> {
        for (h, n) in [("trungđiểm", 2), ("trungdiem", 2), ("trọngtâm", 3), ("trongtam", 3)] { if let Some(t) = s.strip_prefix(h) { let v = cac_diem(t.trim_matches(['(', ')'])).filter(|v| v.len() == n).ok_or(format!("Cần {n} điểm, ví dụ {}", if n == 2 { "trung điểm AB" } else { "trọng tâm ABC" }))?; let p = v.iter().map(|n| self.diem_ten(*n)).collect::<R<Vec<u32>>>()?; return Ok(Some(if n == 2 { self.trung_diem(p[0], p[1])? } else { self.trong_tam(p[0], p[1], p[2])? })); } }
        for h in ["chiếu", "chieu", "giao", "đốixứng", "doixung"] { if let Some(t) = s.strip_prefix(h).and_then(|t| t.strip_prefix('(')).and_then(|t| t.strip_suffix(')')) { let v = cat(t, ','); if v.len() != 2 { return Err("Cần hai vật, cách nhau bằng dấu phẩy".into()); } let (a, b) = (self.vat(&v[0])?, self.vat(&v[1])?); if h.starts_with('đ') || h.starts_with("do") { return Ok(Some(self.doi_xung(a, b)?)); } let (r, l) = if h == "giao" { self.giao(a, b)? } else { self.chieu(a, b)? }; return match r { Vat::Diem(i) => Ok(Some((i, l))), _ => Err("Kết quả không phải một điểm".into()) }; } } Ok(None)
    }
    /// Tổng, hiệu, tích với số, tích có hướng.
    fn bieu_vt(&mut self, s: &str) -> R<(u32, Loi)> {
        if let Some(t) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) { let v = cat(t, ','); if v.len() == 2 { let (a, b) = (self.vat_vt(&v[0])?, self.vat_vt(&v[1])?); return self.co_huong(a, b); } }
        let mut k = 0; let mut chia = None; for (i, c) in s.char_indices() { if "([".contains(c) { k += 1; } if ")]".contains(c) { k -= 1; } if k == 0 && i > 0 && (c == '+' || c == '-') { chia = Some((i, if c == '+' { 1.0 } else { -1.0 })); } }
        if let Some((i, d)) = chia { let (a, b) = (&s[..i], &s[i + 1..]); let f = |s: &str, q: &mut Self| -> R<Vat> { match q.vat_vt(s) { Ok(v) => Ok(v), Err(e) => match q.bieu_vt(s) { Ok((i, _)) => Ok(Vat::Vt(i)), Err(_) => Err(e) } } }; let (a, b) = (f(a, self)?, f(b, self)?); return self.cong_vt(a, b, d); }
        let i = s.char_indices().find(|(_, c)| c.is_alphabetic() || *c == '[').map(|q| q.0).ok_or(format!("Chưa hiểu {s}"))?; if i > 0 { let k = match &s[..i] { "-" => -1.0, t => mot_so(t.trim_end_matches(['*', '·', '.']))? }; let v = self.vat_vt(&s[i..])?; return self.nhan_vt(k, v, None); }
        match self.vat_vt(s)? { Vat::Vt(i) => Ok((i, vec![])), _ => Err(format!("Chưa hiểu {s}")) }
    }
}
/// Lời giải viết sẵn chữ quen dùng (M, G, I, H, M'); người dùng đặt tên khác thì thay vào.
fn dat_lai(l: Loi, b: &str, n: &str) -> Loi {
    let f = |a: &str| b.starts_with(a); l.into_iter().map(|t| if f("trung") { t.replace("$M\\left(", &format!("${n}\\left(")).replace("$M(", &format!("${n}(")) } else if f("tr") { t.replace("$G\\left(", &format!("${n}\\left(")).replace("$G(", &format!("${n}(")) } else if f("giao") { t.replace("= I(", &format!("= {n}(")).replace("= I\\left(", &format!("= {n}\\left(")) } else if f("ch") { t.replace('H', n) } else if let Some(i) = t.find("\\Rightarrow ").filter(|_| t.contains("là trung điểm")) { let (a, c) = t.split_at(i + 12); let old = c.split('(').next().unwrap().trim_end_matches("\\left").to_string(); format!("{a}{c}").replace(&old, n) } else { t }).collect()
}
/// Đưa cách nói trong đề bài về dạng ngắn: "qua A, B" thành "AB", "qua A, vtcp u" thành "A,u", "tâm I, bán kính 3" thành "I,3".
fn loi_van(s: &str) -> String {
    let mut t = s.to_string(); for h in ["điqua", "qua", "tâm"] { if let Some(r) = t.strip_prefix(h) { t = r.to_string(); } }
    for (a, b) in [("bánkínhR=", ",R="), ("bánkính", ",R="), ("tiếpxúcvới", ",tiếpxúc"), ("vuônggócvới", "⊥"), ("⊥với", "⊥"), ("//với", "//"), ("vtcp", ","), ("vtpt", ","), ("và", ","), ("⊥", ",⊥"), ("//", ",//")] { t = t.replace(a, b); } while t.contains(",,") { t = t.replace(",,", ","); }
    let v = cat(&t, ','); if v.len() > 1 && v.iter().all(|x| cac_diem(x).is_some_and(|d| d.len() == 1)) { v.concat() } else { t }
}
/// Bỏ khoảng trắng, đổi các dấu cùng nghĩa về một dạng.
fn sach(s: &str) -> String { crate::chu::compose(s).chars().filter(|c| !c.is_whitespace()).map(|c| match c { '−' | '–' => '-', '∆' => 'Δ', '∥' | '‖' => 'ǁ', 'Đ' => 'đ', c => c }).collect::<String>().replace('ǁ', "//").replace("_(1)", "1").replace("_(2)", "2").replace("_", "").replace("abs(", "|(").replace("sqrt", "√").replace("vuônggóc", "⊥").replace("songsong", "//").replace("mp(", "(").replace("⃗", "") }

/// Chạy nhiều dòng lệnh. Chưa có hệ trục thì đặt mới ở `at`. Sai một dòng thì báo dòng đó và không giữ gì.
pub fn chay(g: &mut Geo, ax: Option<u32>, at: P, text: &str, pen: Pen) -> R<(u32, Loi)> {
    let d: Vec<String> = text.lines().map(sach).filter(|l| !l.is_empty()).flat_map(|l| { let v = cat(&l, ','); let la = |s: &String| { let mut c = s.trim_start_matches(|c: char| c.is_ascii_uppercase()).chars(); s.starts_with(|c: char| c.is_ascii_uppercase()) && s.ends_with(')') && c.find(|c| *c != '\'') == Some('(') }; if v.len() > 1 && v.iter().all(la) { v } else { vec![l] } }).collect(); if d.is_empty() { return Err("Nhập một điểm, ví dụ A(1; 2; 3)".into()); }
    let ax = ax.unwrap_or_else(|| he_truc(g, at, 60.0, pen)); let mut o = vec![]; let mut l = Lam { g, ax, pen }; for (i, s) in d.iter().enumerate() { o.extend(l.dong(s).map_err(|e| if d.len() > 1 { format!("Dòng {}: {e}", i + 1) } else { e })?); } Ok((ax, bo_lap(o)))
}
/// Thu nhỏ hoặc phóng to để cả hệ vừa trong khung `z`; chỉ phóng khi `lon`.
pub fn vua(g: &mut Geo, ax: u32, z: P, lon: bool) { for _ in 0..3 { let r = khung(g, ax); let k = (z[0] / (r[2] - r[0]).max(1.0)).min(z[1] / (r[3] - r[1]).max(1.0)); let k = if lon { k.min(1.6) } else { k.min(1.0) }; if (k - 1.0).abs() < 0.02 { break; } doi_co(g, ax, k); } }

/// Lời giải viết bằng nét phấn, gốc ở góc trên trái: từng dòng một vật, kèm bề rộng và cao.
pub fn viet(l: &[String], z: f32, pen: Pen) -> (Vec<Vec<crate::Seg>>, P) {
    let (mut y, mut w, mut o) = (0.0f32, 0.0f32, vec![]); let base = (pen.base * 0.8).clamp(1.4, 2.6); for t in l { let (n, r, a, d) = crate::de::dong_tex(t, z); let mut v = vec![]; for q in &n { let q: Vec<P> = q.iter().map(|p| [p[0], p[1] + y + a]).collect(); crate::de::ink(&q, base, pen.feel, &mut v); } if !v.is_empty() { o.push(v); } y += a + d + z * 0.45; w = w.max(r); } (o, [w, y])
}

/// Bài mẫu: tên và các dòng lệnh. Sửa số rồi bấm Xong là có hình mới.
pub const BAI: [(&str, &str); 30] = [
    ("Tọa độ của điểm", "M(2; 3; 4)\nhộp M"),
    ("Tọa độ vectơ", "A(1; 1; 1)\nB(2; 4; 3)\nu = AB\n|u|"),
    ("Cộng hai vectơ", "a = (3; 0; 1)\nb = (0; 3; 2)\na + b"),
    ("Trừ hai vectơ", "a = (3; 0; 1)\nb = (0; 3; 2)\na - b"),
    ("Nhân số với vectơ", "a = (1; 2; 1)\n2a"),
    ("Vectơ cùng phương", "a = (1; 2; 1)\nb = (2; 4; 2) tại (2; 0; 0)\na ∥ b"),
    ("Tích vô hướng, góc", "a = (3; 0; 3)\nb = (0; 3; 3)\na . b\ngóc(a, b)"),
    ("Tích có hướng", "a = (2; 0; 1)\nb = (0; 2; 1)\n[a, b]"),
    ("Trung điểm, trọng tâm", "A(3; 0; 0)\nB(0; 4; 1)\nC(1; 1; 4)\nG = trọng tâm ABC\nM = trung điểm AB"),
    ("Diện tích, thể tích", "A(0; 0; 0)\nB(3; 0; 0)\nC(1; 4; 0)\nD(1; 2; 4)\nS(ABC)\nV(ABCD)"),
    ("Mặt phẳng, pháp tuyến", "(P): 2x - y + 2z - 4 = 0\nvtpt (P)"),
    ("Mặt phẳng qua 3 điểm", "A(3; 0; 0)\nB(0; 3; 1)\nC(1; 1; 3)\n(P): ABC"),
    ("Mặt phẳng, cặp chỉ phương", "A(1; 1; 1)\n(P): A, (2; 1; 0), (0; 2; 1)\nvtpt (P)"),
    ("Mặt phẳng đoạn chắn", "A(2; 0; 0)\nB(0; 3; 0)\nC(0; 0; 4)\nABC\n(P): x/2 + y/3 + z/4 = 1\npt (P)"),
    ("Mặt phẳng trung trực", "A(1; 0; 1)\nB(3; 4; 3)\n(P): trung trực AB"),
    ("Hai mặt phẳng song song", "(P): 2x - y + 2z - 2 = 0\n(Q): 2x - y + 2z - 8 = 0\nvị trí((P), (Q))\nd((P), (Q))"),
    ("Đường thẳng, chỉ phương", "d: x = 1 + t; y = 1 + 2t; z = 1 + t\nvtcp d\npt d"),
    ("Đường thẳng qua 2 điểm", "A(2; 0; 1)\nB(1; 3; 3)\nd: AB"),
    ("Đường ⊥ mặt phẳng", "A(2; 2; 4)\n(P): 2x - y + 2z - 1 = 0\nd: A, ⊥(P)"),
    ("Hai đường cắt nhau", "a: x = 1 + t; y = 2 - t; z = 1 + t\nb: x = 3 - t; y = t; z = 1 + t\nvị trí(a, b)"),
    ("Hai đường chéo nhau", "a: x = 3; y = t; z = 0\nb: x = t; y = 2; z = 3\nvị trí(a, b)\nd(a, b)"),
    ("Đường cắt mặt phẳng", "d: x = 1 + t; y = 1; z = 3 - t\n(P): z - 1 = 0\ngiao(d, (P))"),
    ("Khoảng cách tới mặt", "M(2; 3; 4)\n(P): 2x - y + 2z - 3 = 0\nd(M, (P))"),
    ("Khoảng cách tới đường", "M(1; 4; 3)\nd: x = 3; y = t; z = t\nd(M, d)"),
    ("Góc đường và mặt", "d: x = 2 - t; y = 1 + t; z = 1 + t\n(P): z - 1 = 0\ngóc(d, (P))"),
    ("Góc hai mặt phẳng", "(P): z - 1 = 0\n(Q): y + z - 3 = 0\ngóc((P), (Q))"),
    ("Hình chiếu, đối xứng", "M(2; 1; 4)\n(P): x - y + z - 2 = 0\nH = chiếu(M, (P))\nM' = đối xứng(M, (P))"),
    ("Mặt cầu", "(S): (x - 2)^2 + (y - 2)^2 + (z - 2)^2 = 4\npt (S)"),
    ("Mặt cầu cắt mặt phẳng", "(S): (x - 2)^2 + (y - 2)^2 + (z - 2)^2 = 9\n(P): z - 3 = 0\nvị trí((S), (P))"),
    ("Hình lập phương", "A(0; 0; 0), B(3; 0; 0), C(3; 3; 0), D(0; 3; 0)\nE(0; 0; 3), F(3; 0; 3), G(3; 3; 3), H(0; 3; 3)\nkhối ABCD.EFGH\nd(BG, AC)"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 2.6, feel: Feel { contrast: 0.3, direction: false, kind: 0 } };
    fn lam(t: &str) -> R<(Geo, u32, String)> { let mut g = Geo::default(); let (ax, l) = chay(&mut g, None, [600.0, 600.0], t, PEN)?; Ok((g, ax, l.join("\n"))) }
    fn co(t: &str, s: &str) { let l = lam(t).unwrap_or_else(|e| panic!("{t}: {e}")).2; assert!(l.contains(s), "{t}\nthiếu {s}\n{l}"); }
    #[test] fn every_sample_lesson_draws_and_stays_put_when_scaled() {
        for (n, t) in BAI { let (mut g, ax, l) = lam(t).unwrap_or_else(|e| panic!("{n}: {e}")); vua(&mut g, ax, [900.0, 800.0], true); let pos = g.eval(); let mut v = vec![]; for i in 0..g.n.len() { g.build(i as u32, &pos, &mut v); } assert!(v.len() > 40 && v.iter().all(|s| s.a[0].is_finite() && s.b[1].is_finite()), "{n}"); let r = khung(&g, ax); assert!(r[2] - r[0] < 960.0 && r[3] - r[1] < 860.0, "{n} {r:?}");
            for s in l.lines() { assert_eq!(s.matches('$').count() % 2, 0, "{s}"); let d = crate::tex::parse(s); assert!(d.unknown.is_empty(), "{s} {:?}", d.unknown); let q = crate::de::dong_tex(s, 40.0); assert!(q.1 > 10.0 && q.1 < 1500.0, "{s} {}", q.1); } }
    }
    #[test] fn sample_lessons_survive_the_math_box() { for (n, t) in BAI { let c = crate::congthuc::Soan::co_chu(t, 14).chuoi(); let (a, b) = (lam(t).unwrap(), lam(&c).unwrap_or_else(|e| panic!("{n}: {e}\n{c}"))); assert_eq!(a.2, b.2, "{n}"); assert_eq!(a.0.n.len(), b.0.n.len(), "{n}"); } }
    /// Mọi cách nhập ghi trong hướng dẫn sử dụng đều phải vẽ được.
    #[test] fn huong_dan_su_dung() {
        for t in ["d: qua A, B", "d: qua A, vtcp (1; 0; 2)", "d: x = 1 + t; y = 2t; z = 3", "(R): qua A, B, C", "(R): qua A, vtpt (1; 2; 3)", "(S): tâm I, bán kính 3", "(S): tâm I tiếp xúc với (P)", "d(M, (P))", "góc((P), (Q))", "vị trí(e, (P))", "H = chiếu(M, (P))", "N = đối xứng(M, (P))", "u = (1; 0; 2)"] {
            for t in [t.to_string(), crate::congthuc::Soan::co_chu(t, 3).chuoi()] { lam(&format!("A(1; 2; 3)\nB(4; 1; 2)\nC(0; 5; 1)\nI(6; 1; 1)\nM(2; 2; 2)\n(P): x + y + z - 4 = 0\n(Q): x + 2y - z = 1\ne: x = 1 + t; y = 2t; z = 3\n{t}")).unwrap_or_else(|e| panic!("{t}: {e}")); } }
    }
    #[test] fn sphere_keeps_the_name_of_its_centre() {
        let (g, ax, _) = lam("A(3;0;0)\nC(1;2;4)\n(P): z=3").unwrap(); let id = |c: u8| Vat::Diem(g.n.iter().position(|n| n.vis && n.name == c).unwrap() as u32); let mut t = g.clone();
        let l = Lam { g: &mut t, ax, pen: PEN }.bam(Phep::Cau, &[id(b'C'), id(b'A')]).unwrap(); assert!(l[0].contains("C(1;"), "{l:?}"); let (s, p) = (t.n.iter().position(|n| n.k == K::Sph).unwrap() as u32, t.n.iter().position(|n| n.k == K::Pl3c).unwrap() as u32);
        let l = Lam { g: &mut t, ax, pen: PEN }.bam(Phep::Giao, &[Vat::Cau(s), Vat::Mp(p)]).unwrap(); assert!(l[0].contains("$C(1;") && l[1].contains("d(C,"), "{l:?}");
    }
    #[test] fn tap_on_a_shared_tip_takes_the_named_vector() {
        let (g, ax, _) = lam("a=(1;3;0)\nb=(3;0;2)").unwrap(); let v: Vec<Vat> = [b'a', b'b'].iter().map(|c| Vat::Vt(g.n.iter().position(|n| n.vis && n.name == *c).unwrap() as u32)).collect(); let mut t = g.clone(); Lam { g: &mut t, ax, pen: PEN }.bam(Phep::Tru, &v).unwrap();
        let at = t.eval(); for q in &v { assert_eq!(cham_vao(&t, ax, at[t.n[q.nut() as usize].i[1] as usize], 20.0, Some(false)), Some(*q)); }
    }
    /// Lời giải phải nêu đủ bước như trong sách, và dùng đúng tên người dạy đặt.
    #[test] fn loi_giai_du_buoc() {
        co("A(1;2;3)\nB(3;0;1)\nN = trung điểm AB", "hay $N(2"); co("A(1;2;3)\n(P): x+y+z-3=0\nK = chiếu(A,(P))", "K \\in (P): (1 + t) + (2 + t) + (3 + t) - 3 = 0"); co("A(1;2;3)\nB(3;0;1)\nd: AB\n(P): x-1=0\nF = giao(d,(P))", "= F(1"); co("M(1;2;4)\n(P): x+y+z-4=0\nN = đối xứng(M,(P))", "MN \\Rightarrow N(");
        co("A(1;0;1)\nB(3;4;3)\n(P): trung trực AB", "(P): 2(x - 2) + 4(y - 2) + 2(z - 2) = 0"); co("A(2;2;4)\n(P): 2x-y+2z-1=0\nd: A, ⊥(P)", "$d \\perp (P)$ nên $d$"); co("A(1;2;3)\nu=(2;0;4)\nd: A, u\n(Q): x+2z=0\ngóc(d,(Q))", "= 90^\\circ"); co("(P): x/2+y/3+z/4=1\npt (P)", "6x + 4y + 3z - 12 = 0");
        co("a: x=1+t; y=2-t; z=1+t\nb: x=3-t; y=t; z=1+t\nvị trí(a,b)", "t = 1,\\,t' = 1");
    }
    #[test] fn figure_steps_aside_for_the_writing() {
        let r = [100.0, 100.0, 500.0, 500.0]; let c = [[480.8, 120.0, 900.0, 160.0], [480.0, 200.0, 700.0, 240.0]]; assert_eq!(tranh(r, &[], 2500.0), Some([0.0; 2])); let d = tranh(r, &c, 2500.0).unwrap(); assert!((-36.0..=-34.0).contains(&d[0]) && d[1] == 0.0, "{d:?}");
        // sát mép trái thì xuống dưới; kẹt cả bốn phía thì chịu
        let d = tranh([20.0, 100.0, 420.0, 500.0], &[[400.0, 100.0, 900.0, 260.0]], 2500.0).unwrap(); assert!(d[0] == 0.0 && d[1] > 170.0, "{d:?}"); assert_eq!(tranh(r, &[[90.0, 0.0, 510.0, 110.0], [90.0, 490.0, 510.0, 900.0], [0.0, 0.0, 95.0, 900.0], [505.0, 0.0, 900.0, 900.0]], 2500.0), None);
    }
    #[test] fn every_button_gives_a_result() {
        use Phep::*; let t = "A(1;1;3)\nB(3;0;1)\nC(0;3;1)\na=(1;2;0)\nb=(2;0;1)\nd: x=1+t; y=t; z=2\nk: x=3; y=t; z=t\n(P): x+y+z-4=0\n(Q): x-y+2=0\n(S): x^2+y^2+z^2=9"; let (g, ax, _) = lam(t).unwrap(); let id = |c: u8| g.n.iter().position(|n| n.vis && n.name == c).unwrap() as u32; let dt = |c: u8| { let i = id(c); Vat::Dt(g.n[i as usize].i[0], g.n[i as usize].i[1], i) };
        let (a, b, c, u, v, d, k, p, q, s) = (Vat::Diem(id(b'A')), Vat::Diem(id(b'B')), Vat::Diem(id(b'C')), Vat::Vt(id(b'a')), Vat::Vt(id(b'b')), dt(b'd'), dt(b'k'), Vat::Mp(id(b'P')), Vat::Mp(id(b'Q')), Vat::Cau(id(b'S')));
        for (f, w, loi) in [(Vecto, vec![a, b], false), (Doan, vec![a, b], false), (Duong, vec![a, b], false), (Duong, vec![a, u], false), (Duong, vec![a, d], false), (Duong, vec![a, p], false), (Mat, vec![a, b, c], false), (Mat, vec![a, u], true), (Mat, vec![a, p], true), (Mat, vec![a, d], false), (Cau, vec![a, b], true), (Cau, vec![a, p], true), (Cong, vec![u, v], true), (Tru, vec![u, v], true), (VoHuong, vec![u, v], true), (CoHuong, vec![u, v], true), (CungPhuong, vec![u, v], true), (Phuong, vec![d], true), (Phuong, vec![p], true), (PhuongTrinh, vec![d], true), (PhuongTrinh, vec![p], true), (PhuongTrinh, vec![s], true), (ToaDo, vec![a], true), (ToaDo, vec![u], true),
            (KhoangCach, vec![a, b], true), (KhoangCach, vec![p, a], true), (KhoangCach, vec![a, d], true), (KhoangCach, vec![d, k], true), (Goc, vec![u, v], true), (Goc, vec![d, k], true), (Goc, vec![p, d], true), (Goc, vec![p, q], true), (Giao, vec![p, q], true), (Giao, vec![k, p], true), (Giao, vec![s, p], true), (Giao, vec![d, s], true), (Chieu, vec![a, p], true), (Chieu, vec![a, d], true), (Chieu, vec![d, p], true), (DoiXung, vec![a, p], true), (DoiXung, vec![a, d], true), (DoiXung, vec![a, b], true), (ViTri, vec![d, k], true), (ViTri, vec![d, p], true), (ViTri, vec![p, q], true), (ViTri, vec![p, s], true)] {
            let mut t = g.clone(); let l = Lam { g: &mut t, ax, pen: PEN }.bam(f, &w).unwrap_or_else(|e| panic!("{f:?} {w:?}: {e}")); assert!(t.n.len() > g.n.len() || loi, "{f:?}"); assert_eq!(!l.is_empty(), loi, "{f:?} {w:?} {l:?}"); let h = khung(&t, ax); assert!(h.iter().all(|x| x.is_finite()) && h[2] - h[0] < 3000.0); for (i, n) in t.n.iter().enumerate().skip(g.n.len()) { assert!(n.name == 0 || matches!(n.name, b'n' | b'u' | b'O'), "{f:?} tự đặt tên {}", n.name); assert!((n.i[0] as usize) < i || n.k == K::Free, "{f:?}"); } }
    }
    #[test] fn distances_are_exact() {
        co("A(1;2;3)\n(P): 2x-y+2z-3=0\nd(A,(P))", "= 1"); co("M(2;3;4)\n(P): x+y+z-1=0\nd(M,(P))", "\\dfrac{8\\sqrt{3}}{3}"); co("A(1;0;0)\nB(0;1;0)\nd(A,B)", "\\sqrt{2}");
        co("a: x=3; y=t; z=0\nb: x=t; y=2; z=3\nd(a,b)", "= 3$"); co("M(1;4;3)\nd: x=3; y=t; z=t\nd(M,d)", "\\dfrac{3\\sqrt{2}}{2}"); co("(P): x+2y+2z-2=0\n(Q): x+2y+2z-8=0\nd((P),(Q))", "= 2$");
    }
    #[test] fn angles_products_and_positions() {
        co("a=(1;0;1)\nb=(0;1;1)\ngóc(a,b)", "60^\\circ"); co("(P): z=1\n(Q): y+z-3=0\ngóc((P),(Q))", "45^\\circ"); co("a=(1;2;3)\nb=(2;0;1)\n[a,b]", "(2;\\,5;\\,-4)"); co("a=(1;2;3)\nb=(3;0;-1)\na.b", "\\perp"); co("a=(1;2;1)\nb=(-2;-4;-2)\na//b", "-\\dfrac{1}{2}");
        for (a, b) in [("d: qua A, B", "d: AB"), ("d: A, B", "d: AB"), ("d: đi qua A và B", "d: AB"), ("d: qua A, vtcp (1; 0; 2)", "d: A, (1; 0; 2)"), ("d: qua A vuông góc với (Q)", "d: A, ⊥(Q)"), ("d: qua A song song với e", "d: A, //e"), ("(P): qua A, B, C", "(P): ABC"), ("(P): qua A, vtpt (1; 2; 3)", "(P): A, (1; 2; 3)"), ("(P): qua A song song với (Q)", "(P): A, //(Q)"), ("(P): qua A vuông góc với e", "(P): A, ⊥e"), ("(S): tâm A, bán kính 3", "(S): A, R=3"), ("(S): tâm A, bán kính R = 3", "(S): A, R=3"), ("(S): tâm A tiếp xúc với (Q)", "(S): A, tiếp xúc (Q)")] {
            let f = |t: &str| { let ten = t.split(':').next().unwrap(); lam(&format!("A(1; 2; 3)\nB(4; 1; 2)\nC(0; 5; 1)\nI(6; 1; 1)\n(Q): x + 2y - z = 1\ne: x = 1 + t; y = 2t; z = 3\n{t}{}", if ten == "(S)" { String::new() } else { format!("\nd(I, {ten})") })).unwrap_or_else(|e| panic!("{t}: {e}")) };
            for a in [a.to_string(), crate::congthuc::Soan::co_chu(a, 3).chuoi()] { let (x, y) = (f(&a), f(b)); assert_eq!(x.2, y.2, "{a}"); assert_eq!(x.0.n.len(), y.0.n.len(), "{a}"); } }
        co("a: x=1+t; y=2-t; z=1+t\nb: x=1-t; y=2+t; z=1+t\nvị trí(a,b)", "cắt nhau"); co("a: x=t; y=0; z=0\nb: x=t; y=1; z=0\nvị trí(a,b)", "\\parallel d_2".replace("d_2", "b").as_str()); co("a: x=t; y=0; z=0\nb: x=0; y=t; z=2\nvị trí(a,b)", "chéo nhau");
        co("d: x=t; y=t; z=1\n(P): x-y+3=0\nvị trí(d,(P))", "\\parallel (P)"); co("d: x=t; y=t; z=t\n(P): x+y+z-3=0\nvị trí(d,(P))", "\\perp (P)"); co("(S): x^2+y^2+z^2-2x-4y-6z+5=0", "R = 3"); co("(S): x²+y²+z²=25\n(P): z=3\nvị trí((S),(P))", "= 4$");
    }
    #[test] fn equations_from_conditions() {
        co("A(1;0;0)\nB(0;2;0)\nC(0;0;3)\n(P): ABC", "6x + 3y + 2z - 6 = 0"); co("A(1;0;1)\nB(3;4;3)\n(P): trung trực AB", "x + 2y + z - 8 = 0"); co("A(1;2;3)\n(Q): x-y+2z-1=0\n(P): A, //(Q)", "x - y + 2z - 5 = 0"); co("A(1;1;1)\n(P): A,(2;1;0),(0;2;1)", "x - 2y + 4z - 3 = 0");
        co("A(2;0;0)\nB(0;2;0)\nC(0;0;2)\nD(2;2;2)\n(S): ABCD", "I(1;\\,1;\\,1)"); co("I(1;1;1)\n(P): x+2y+2z+4=0\n(S): I, tiếp xúc (P)", "= 9"); co("A(1;2;3)\nB(3;2;1)\n(S): đường kính AB", "= 2$"); co("A(1;2;3)\nd: A, (2;-1;0)", "x = 1 + 2t"); co("A(1;2;3)\nB(2;4;6)\nd: AB", "\\dfrac{x - 1}{1} = \\dfrac{y - 2}{2} = \\dfrac{z - 3}{3}");
        co("(P): x+y+z-3=0\n(Q): x-y+1=0\ngiao((P),(Q))", "(1;\\,1;\\,-2)"); co("M(1;2;4)\n(P): x+y+z-4=0\nN = đối xứng(M,(P))", "(-1;\\,0;\\,2)"); co("d: (x-1)/2 = (y+1)/3 = z\npt d", "y = -1 + 3t"); co("A(1;-2;((1)/(2)))\nB(0;√(3);0)\nd(A,Oxy)", "\\dfrac{1}{2}"); co("(S): x^(2)+y^(2)+z^(2)=4", "R = 2"); co("d: ((x-1)/(2))=((y)/(3))=z\npt d", "y = 3t"); co("d: x=1+0,5t; y=t; z=2\npt d", "\\dfrac{1}{2}t");
    }
    #[test] fn wrong_input_is_explained_not_kept() {
        for t in ["A(1;2)", "(P): x+y", "d(A,(P))", "(P): 0x=3", "d: x=1; y=2; z=3", "(S): x^2+y^2+z^2+5=0", "(S): x^2+2y^2+z^2=5", "abc", "[u,v]", "(", "((((", "(P): ((x", "A(1;2;3)\nB(1;2;3)\nAB\nd: AB", "góc(,)", "d(,)", "u=", "=", ":", "()", "():", "(P):", "d:", "2", "-", "|", "||", "[]", "khối", "vt", "hộp", "pt", "A(1;2;x)", "A(9999;0;0)", "^", "(P): x^9=1", "(P): x^(1/2)=1", "(P): x^(y)=1", "é(ớ)"] { assert!(lam(t).is_err(), "{t}"); }
        assert!(lam("A(1;2;3)\nB(").err().unwrap().starts_with("Dòng 2"));
    }
    #[test] fn random_text_never_panics() {
        let bits = ["A", "B", "(P)", "(S)", ":", "=", "(1;2;3)", "(", ")", "[", "]", ",", ";", "x", "y", "+", "-", "2", "/", "^2", "d", "u", "góc", "giao", "\n", "⊥", "//", "|", "'", "√", "t", "vt", "A(1;0;2)\n", "B(0;1;1)\n", "(P): x+y+z=1\n", "(S): x^2+y^2+z^2=4\n", "d: x=t; y=1; z=t\n", "vị trí", "chiếu", "đối xứng", "khối", ".", "trung trực"];
        let mut x = 9u64; for _ in 0..6000 { let mut s = String::new(); for _ in 0..9 { x ^= x << 13; x ^= x >> 7; x ^= x << 17; s += bits[(x >> 24) as usize % bits.len()]; } let _ = lam(&s); }
    }
    #[test] fn moving_a_point_updates_the_plane_and_its_foot() {
        let (mut g, ax, _) = lam("A(3;0;0)\nB(0;3;0)\nC(0;0;3)\nM(3;3;3)\n(P): ABC\nd(M,(P))").unwrap(); let u = g.n[ax as usize].f[0]; let a = g.n.iter().position(|n| n.name == b'A').unwrap() as u32; let e = g.eye(g.n[ax as usize].i[0]).flat([0.0, 0.0, u]); let d = g.drag(a, [0.0; 2], e); assert_eq!(f32::from_bits(g.n[a as usize].i[1]), u); assert!(g.affected(&d).iter().filter(|m| **m).count() > 8);
        let f = g.n.iter().position(|n| n.k == K::FootPl).unwrap() as u32; let h = He::khoi_thuong(&g, ax); let p = g.n.iter().position(|n| n.k == K::Pl3p).unwrap() as u32; let (n, c) = h.mat(p).unwrap(); assert!((cham(n, h.v(f)) + c).abs() < 1e-3);
    }
    #[test] fn taps_find_things() {
        let (g, ax, _) = lam("A(3;1;2)\nu=(0;3;0)\n(P): z=0\n(S): (x-1)^2+(y-6)^2+z^2=1").unwrap(); let h = He::khoi_thuong(&g, ax); let u = h.u; let s = |v: V3| h.len(v.map(|x| x * u)); type V3 = [f32; 3]; assert!(matches!(cham_vao(&g, ax, s([3.0, 1.0, 2.0]), 18.0, None), Some(Vat::Diem(_)))); assert!(matches!(cham_vao(&g, ax, s([0.0, 1.5, 0.0]), 12.0, None), Some(Vat::Vt(_)))); assert!(matches!(cham_vao(&g, ax, s([2.0, 2.0, 0.0]), 8.0, None), Some(Vat::Mp(_)))); assert!(matches!(cham_vao(&g, ax, s([1.0, 6.0, 0.3]), 8.0, None), Some(Vat::Cau(_)))); assert!(matches!(cham_vao(&g, ax, s([0.0, 3.0, 0.0]), 12.0, Some(false)), Some(Vat::Vt(_))));
        let p = s([2.0, 3.0, 0.0]); assert_eq!(toa_do_cham(&g, ax, p, p), [2.0, 3.0, 0.0]); assert_eq!(toa_do_cham(&g, ax, p, s([2.0, 3.0, 2.0])), [2.0, 3.0, 2.0]);
    }
}
