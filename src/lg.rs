//! Đường tròn lượng giác: kéo điểm trên đường tròn, đọc sin, cos, tan, cot; góc đối, bù, phụ, hơn kém π; nghiệm của sin x = m.
//! Đường tròn là nút `K::Bd` loại `LG`, `i[3]` là các phần đang bật. Mỗi góc là một nút `K::Lg`: `i` = [đường tròn, góc gốc, loại, chỗ của số đã nhập + 1],
//! `f` = [số đo độ hoặc giá trị m, chỗ viết bảng giá trị].
use crate::{bieudo::{Ve, LG}, dothi, geo::{dist, Geo, Pen, K, P}, oxyz_lenh, Seg, PAGE_W};
use std::f32::consts::PI;

/// Các phần bật tắt được: hình chiếu lên hai trục, trục tang, trục côtang, bảng giá trị, các góc đặc biệt.
pub const CHIEU: u32 = 1; pub const TAN: u32 = 2; pub const COT: u32 = 4; pub const SO: u32 = 8; pub const DAC: u32 = 16;
/// Loại góc.
pub const GOC: u32 = 0; pub const DOI: u32 = 1; pub const BU: u32 = 2; pub const PHU: u32 = 3; pub const HON: u32 = 4; const PT: u32 = 5;
const HAM: [&str; 4] = ["sin", "cos", "tan", "cot"];
const TEN: [&str; 6] = ["\\alpha", "\\beta", "\\gamma", "\\varphi", "a", "b"];

/// Số đo theo độ của một góc, kể cả góc suy ra từ góc khác.
pub fn goc(g: &Geo, id: u32) -> f32 { let n = &g.n[id as usize]; match n.i[2] { GOC => n.f[0], DOI => -goc(g, n.i[1]), BU => 180.0 - goc(g, n.i[1]), PHU => 90.0 - goc(g, n.i[1]), HON => 180.0 + goc(g, n.i[1]), _ => f32::NAN } }
fn nguyen(d: f32) -> Option<i32> { let r = d.round(); ((d - r).abs() < 2e-3 && r.abs() < 1e5).then_some(r as i32) }
fn phan(p: i32, q: i32, x: &str, lon: bool) -> String { let mut a = (p.abs(), q); while a.1 != 0 { a = (a.1, a.0 % a.1); } let (p, q) = (p / a.0.max(1), q / a.0.max(1)); if p == 0 { return "0".into(); } let s = if p < 0 { "-" } else { "" }; let p = p.abs(); let t = if p == 1 && !x.is_empty() { x.to_string() } else { format!("{p}{x}") }; if q == 1 { format!("{s}{t}") } else { format!("{s}\\{}{{{t}}}{{{q}}}", if lon { "dfrac" } else { "frac" }) } }
/// Số đo theo rađian, viết theo π nếu viết gọn được.
pub fn rad(d: f32, lon: bool) -> Option<String> { let k = nguyen(d * 2.0)?; let mut a = (k.abs(), 360); while a.1 != 0 { a = (a.1, a.0 % a.1); } (360 / a.0.max(1) <= 24 || k == 0).then(|| phan(k, 360, "\\pi", lon)) }
fn tp(v: f32) -> String { let r = (v * 100.0).round() / 100.0; format!("{}", if r == 0.0 { 0.0 } else { r }).replace('.', "{,}") }
/// Giá trị lượng giác đúng ở các góc bội của 15°, chỗ khác làm tròn hai chữ số. `None` khi không xác định.
fn gia_tri(d: f32, h: usize, lon: bool) -> Option<(String, bool)> {
    let f = if lon { "\\dfrac" } else { "\\frac" }; let k = nguyen(d).map(|k| k.rem_euclid(360)); let t = d.to_radians(); let v = match h { 0 => t.sin(), 1 => t.cos(), 2 => t.tan(), _ => 1.0 / t.tan() }; let Some(k) = k.filter(|k| k % 15 == 0) else { return Some((tp(v), false)) };
    if h == 2 && k % 180 == 90 || h == 3 && k % 180 == 0 { return None; } let s = if v < 0.0 { "-" } else { "" }; // đưa về góc nhọn theo sin hoặc tan
    let q = match h { 0 => k, 1 => k + 90, 2 => k, _ => 450 - k }.rem_euclid(if h < 2 { 360 } else { 180 }); let q = if h < 2 { let q = q % 180; q.min(180 - q) } else { q.min(180 - q) };
    let x = if h < 2 { match q { 0 => "0".into(), 15 => format!("{f}{{\\sqrt{{6}}-\\sqrt{{2}}}}{{4}}"), 30 => format!("{f}{{1}}{{2}}"), 45 => format!("{f}{{\\sqrt{{2}}}}{{2}}"), 60 => format!("{f}{{\\sqrt{{3}}}}{{2}}"), 75 => format!("{f}{{\\sqrt{{6}}+\\sqrt{{2}}}}{{4}}"), _ => "1".to_string() } } else { match q { 0 => "0".into(), 15 => if s == "-" { "\\sqrt{3}-2".into() } else { "2-\\sqrt{3}".into() }, 30 => format!("{f}{{\\sqrt{{3}}}}{{3}}"), 45 => "1".to_string(), 60 => "\\sqrt{3}".into(), _ => if s == "-" { "-2-\\sqrt{3}".into() } else { "2+\\sqrt{3}".into() } } };
    Some((if q == 0 || h > 1 && matches!(q, 15 | 75) { x } else { format!("{s}{x}") }, true))
}
/// Thứ tự của góc này trên đường tròn, tính trong các góc cùng kiểu.
fn thu_tu(g: &Geo, id: u32, goc_nao: impl Fn(u32) -> bool) -> usize { let v = g.n[id as usize].i[0]; (0..id).filter(|&i| { let n = &g.n[i as usize]; n.k == K::Lg && n.i[0] == v && n.vis && goc_nao(n.i[2]) }).count() }
fn ten(g: &Geo, id: u32) -> String { let n = &g.n[id as usize]; match n.i[2] { GOC => TEN[thu_tu(g, id, |k| k == GOC) % 6].into(), DOI => format!("-{}", ten(g, n.i[1])), BU => format!("\\pi-{}", ten(g, n.i[1])), PHU => format!("\\frac{{\\pi}}{{2}}-{}", ten(g, n.i[1])), _ => format!("\\pi+{}", ten(g, n.i[1])) } }

/// Các dòng viết cạnh đường tròn.
pub fn loi(g: &Geo, id: u32) -> Vec<String> {
    let n = &g.n[id as usize]; let k = n.i[2]; if k >= PT { return nghiem((k - PT) as usize, n.f[0], g.tx.get((n.i[3] as usize).wrapping_sub(1)).map(|t| &t[..])); } let t = ten(g, id);
    if k != GOC { let a = ten(g, n.i[1]); let v = match k { DOI => ["-\\sin", "\\cos", "-\\tan", "-\\cot"], BU => ["\\sin", "-\\cos", "-\\tan", "-\\cot"], PHU => ["\\cos", "\\sin", "\\cot", "\\tan"], _ => ["-\\sin", "-\\cos", "\\tan", "\\cot"] }; return (0..4).map(|h| format!("$\\{}\\left({t}\\right)={} {a}$", HAM[h], v[h])).collect(); }
    let d = n.f[0]; let so = match nguyen(d) { Some(k) => format!("{k}^\\circ "), None => format!("{}^\\circ ", tp(d)) }; let mut o = vec![match (rad(d, true), nguyen(d)) { (Some(r), Some(_)) => format!("${t}={r}={so}$"), (Some(r), None) => format!("${t}={r}$"), _ => format!("${t}{}{so}$", if nguyen(d).is_some() { "=" } else { "\\approx " }) }];
    for h in 0..4 { o.push(match gia_tri(d, h, true) { Some((s, true)) => format!("$\\{} {t}={s}$", HAM[h]), Some((s, _)) => format!("$\\{} {t}\\approx {s}$", HAM[h]), None => format!("$\\{} {t}$ không xác định", HAM[h]) }); } o
}
/// Góc của các điểm biểu diễn nghiệm, theo độ.
fn diem(h: usize, m: f32) -> Vec<f32> { let m = if (m.abs() - 1.0).abs() < 1e-6 { m.signum() } else { m }; match h { 0 | 1 if m.abs() > 1.0 => vec![], 0 => { let a = m.asin().to_degrees(); if m.abs() == 1.0 { vec![a] } else { vec![a, 180.0 - a] } } 1 => { let a = m.acos().to_degrees(); if m.abs() == 1.0 { vec![a] } else { vec![a, -a] } } 2 => { let a = m.atan().to_degrees(); vec![a, a + 180.0] } _ => { let a = 90.0 - m.atan().to_degrees(); vec![a, a + 180.0] } } }
fn nghiem(h: usize, m: f32, viet: Option<&str>) -> Vec<String> {
    let s = so_m(h, m, viet); let dau = format!("$\\{} x={s}$", HAM[h]); let d = diem(h, m); if d.is_empty() { return vec![dau, "Phương trình vô nghiệm".into()]; }
    let dep = nguyen(d[0]).filter(|k| k % 15 == 0); let r = |k: i32| phan(k, 180, "\\pi", true); let ham = |a: String, k: &str| if a == "0" { format!("$x={k}\\ (k\\in\\mathbb{{Z}})$") } else { format!("$x={a}+{k}\\ (k\\in\\mathbb{{Z}})$") };
    let Some(a) = dep else { let k = format!("$\\{}\\alpha={s}$", HAM[h]); return match h { 0 => vec![dau, k, ham("\\alpha".into(), "k2\\pi"), ham("\\pi-\\alpha".into(), "k2\\pi")], 1 => vec![dau, k, ham("\\pm\\alpha".into(), "k2\\pi")], _ => vec![dau, k, ham("\\alpha".into(), "k\\pi")] } };
    match (h, a) { (0, 0) => vec![dau, ham("0".into(), "k\\pi")], (1, 90) => vec![dau, ham(r(90), "k\\pi")], (0, _) if d.len() == 1 => vec![dau, ham(r(a), "k2\\pi")], (0, _) => vec![dau, ham(r(a), "k2\\pi"), ham(r(180 - a), "k2\\pi")], (1, _) if d.len() == 1 => vec![dau, ham(r(a), "k2\\pi")], (1, _) => vec![dau, ham(format!("\\pm {}", r(a)), "k2\\pi")], _ => vec![dau, ham(r(a), "k\\pi")] }
}
/// Số m: giá trị đẹp thì viết đúng, không thì như đã nhập.
fn so_m(h: usize, m: f32, viet: Option<&str>) -> String { if let Some(a) = diem(h, m).first().and_then(|a| nguyen(*a)).filter(|a| a % 15 == 0) { if let Some((s, true)) = gia_tri(a as f32, h, true) { return s; } } viet.and_then(|t| dothi::doc(t).ok()).map_or_else(|| tp(m), |h| h.tex()) }

// ---- dựng ----
pub fn vong(g: &mut Geo, c: P, r: f32, pen: Pen) -> u32 { let a = g.push(K::Free, [0; 4], c, pen); g.n[a as usize].vis = false; g.push(K::Bd, [a, 0, LG, CHIEU | SO], [r, 0.0], pen) }
fn cao(g: &Geo, id: u32) -> f32 { let z = co_chu(g.n[g.n[id as usize].i[0] as usize].f[0]); oxyz_lenh::viet(&loi(g, id), z, g.n[id as usize].pen).1[1] / g.n[g.n[id as usize].i[0] as usize].f[0] }
fn co_chu(r: f32) -> f32 { (r * 0.135).clamp(12.0, 60.0) }
/// Thêm một góc, bảng giá trị viết nối dưới những bảng đang có.
pub fn them(g: &mut Geo, v: u32, goc: u32, loai: u32, x: f32, viet: Option<&str>, pen: Pen) -> u32 {
    if let Some(i) = (0..g.n.len()).find(|&i| { let n = &g.n[i]; n.k == K::Lg && n.vis && n.i[0] == v && n.i[1] == goc && n.i[2] == loai && (n.f[0] - x).abs() < 1e-4 }) { return i as u32; }
    let y = (0..g.n.len() as u32).filter(|&i| { let n = &g.n[i as usize]; n.k == K::Lg && n.vis && n.i[0] == v }).map(|i| g.n[i as usize].f[1] + cao(g, i) + 0.1).fold(0.0, f32::max); let t = viet.map_or(0, |t| g.tx.iter().position(|q| q == t).unwrap_or_else(|| { g.tx.push(t.into()); g.tx.len() - 1 }) as u32 + 1); g.push(K::Lg, [v, goc, loai, t], [x, y], pen)
}
/// Đọc ô nhập: mỗi dòng một góc (30°, π/6) hoặc một phương trình (sin x = 1/2). Trả về loại, số đo hoặc giá trị m, chữ đã nhập.
pub fn doc(t: &str) -> Result<Vec<(u32, f32, String)>, String> {
    let mut o = vec![]; let l: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect(); if l.is_empty() { return Err("Nhập góc, ví dụ 30° hoặc π/6".into()); } if l.len() > 6 { return Err("Tối đa 6 dòng".into()); }
    for (i, l) in l.iter().enumerate() {
        let e = |m: &str| Err(format!("Dòng {}: {m}", i + 1)); let s: String = l.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect(); let so = |t: &str| dothi::doc(t).ok().filter(|h| !t.contains(['x', '[']) && h.doan.is_none()).map(|h| h.tai(0.0)).filter(|v| v.is_finite());
        let (a, b) = s.split_once('=').map_or(("", &s[..]), |q| q); if let Some(h) = HAM.iter().position(|h| *h == a.trim_end_matches('x').trim_end_matches("()") && a.contains('x') || format!("{h}(x)") == a) { let Some(m) = so(b) else { return e("vế phải phải là một số") }; o.push((PT + h as u32, m as f32, b.to_string())); continue; }
        if a.contains(['x']) || HAM.iter().any(|h| a.contains(h)) { return e("cần dạng sin x = 1/2"); } let (c, do_) = match b.strip_suffix('°').or_else(|| b.strip_suffix("độ")) { Some(q) => (q, true), None => (b, false) }; let Some(v) = so(c) else { return e("góc chưa đúng, ví dụ 30° hoặc π/6") }; if !do_ && !b.contains('π') && !b.contains("pi") && v != 0.0 { return e("thêm ° hoặc π, ví dụ 30°, π/6"); }
        let d = if do_ { v } else { v.to_degrees() }; if d.abs() > 1080.0 + 1e-6 { return e("góc quá 3 vòng"); } let r = d.round(); o.push((GOC, if (d - r).abs() < 1e-9 { r } else { d } as f32, b.to_string()));
    }
    Ok(o)
}
/// Kéo điểm trên đường tròn. Quay quá một vòng thì số đo cộng dồn; gần góc đặc biệt thì bắt vào.
pub fn keo(g: &mut Geo, id: u32, to: P) -> u32 {
    let n = g.n[id as usize].clone(); let pos = g.eval(); let (c, r) = (pos[n.i[0] as usize], g.n[n.i[0] as usize].f[0]); let d = [to[0] - c[0], c[1] - to[1]];
    if n.i[2] >= PT { let h = n.i[2] - PT; let m = match h { 0 => d[1] / r, 1 => d[0] / r, _ => { if d[0].hypot(d[1]) < 4.0 { return id; } let v = if h == 2 { d[1] / d[0] } else { d[0] / d[1] }; if !v.is_finite() { return id; } v.clamp(-20.0, 20.0) } }; let dep = if h < 2 { vec![0.0, 0.5, 0.5f32.sqrt(), 0.75f32.sqrt(), 1.0] } else { vec![0.0, 1.0 / 3f32.sqrt(), 1.0, 3f32.sqrt()] }; let m = if h < 2 { m.clamp(-1.3, 1.3) } else { m }; let q = dep.iter().find(|q| (m.abs() - **q).abs() < 0.035).map_or((m * 10.0).round() / 10.0, |q| q * m.signum()); let k = &mut g.n[id as usize]; if (k.f[0] - q).abs() > 1e-6 { k.f[0] = q; k.i[3] = 0; } return id; }
    if d[0].hypot(d[1]) < 6.0 { return id; } let mut a = d[1].atan2(d[0]).to_degrees(); // góc suy ra: kéo nó là kéo góc gốc
    let mut me = id; while g.n[me as usize].i[2] != GOC { a = match g.n[me as usize].i[2] { DOI => -a, BU => 180.0 - a, PHU => 90.0 - a, _ => a - 180.0 }; me = g.n[me as usize].i[1]; }
    let cu = g.n[me as usize].f[0]; let mut m = cu + (a - cu + 180.0).rem_euclid(360.0) - 180.0; let dac = [30.0, 45.0].iter().map(|k: &f32| (m / k).round() * k).min_by(|x, y| (x - m).abs().total_cmp(&(y - m).abs())).unwrap(); m = if (dac - m).abs() < 3.5 { dac } else { m.round() }; if m.abs() <= 1080.0 { let k = &mut g.n[me as usize]; if k.f[0] != m { k.f[0] = m; k.i[3] = 0; } } me
}
fn cho(c: P, r: f32, d: f32) -> P { let t = d.to_radians(); [c[0] + r * t.cos(), c[1] - r * t.sin()] }
/// Các chỗ kéo được trên một đường tròn.
pub fn tay_cam(g: &Geo, pos: &[P]) -> Vec<(u32, P)> { let mut o = vec![]; for (i, n) in g.n.iter().enumerate() { if n.k != K::Lg || !n.vis { continue; } let (c, r) = (pos[n.i[0] as usize], g.n[n.i[0] as usize].f[0]); if n.i[2] < PT { o.push((i as u32, cho(c, r, goc(g, i as u32)))); } else { for d in diem((n.i[2] - PT) as usize, n.f[0]) { o.push((i as u32, cho(c, r, d))); } } } o }
/// Đường tròn chứa điểm này.
pub fn tai(g: &Geo, pos: &[P], p: P) -> Option<u32> { (0..g.n.len()).rev().find(|&i| g.n[i].k == K::Bd && g.n[i].i[2] == LG && g.n[i].vis && dist(pos[i], p) < g.n[i].f[0] * 1.3).map(|i| i as u32) }
/// Điểm trên đường tròn thì kéo riêng, chỗ khác trong đường tròn thì dời cả hình.
pub fn cam(g: &Geo, pos: &[P], p: P, rad: f32) -> Option<(u32, bool)> { tay_cam(g, pos).into_iter().map(|(i, q)| (dist(q, p), i)).filter(|q| q.0 < rad * 1.5).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, false)).or_else(|| tai(g, pos, p).map(|i| (i, true))) }

/// Đường tròn, hai trục, trục tang, trục côtang, các góc đặc biệt.
pub fn ve_vong(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; let r = n.f[0]; let co = n.i[3]; let mut v = Ve::new(n.pen, 1.0, pos[id as usize]); let z = co_chu(r) * 0.8; let dai = r * if co & (TAN | COT) != 0 { 1.5 } else { 1.32 };
    v.tron([0.0; 2], [r; 2], [0.0, 2.0 * PI], 1.0, 0); v.mui([-dai, 0.0], [dai, 0.0], 0.62); v.mui([0.0, dai], [0.0, -dai], 0.62); let e = z * 0.75; v.chu("$x$", [dai - 4.0, e + 2.0], z, 0.5); v.chu("$y$", [-e, -dai + 4.0], z, 0.5); v.chu("$O$", [-e * 0.95, e], z, 0.5);
    let e = z * 0.68; for (t, p) in [("$1$", [r + e * 0.8, e]), ("$-1$", [-r - e * 1.2, e]), ("$1$", [e * 0.8, -r - e]), ("$-1$", [e * 1.2, r + e])] { v.chu(t, p, z * 0.85, 0.5); }
    if co & TAN != 0 { v.mui([r, dai * 1.12], [r, -dai * 1.12], 0.62); v.chu("$\\tan$", [r + 10.0, -dai * 1.1], z * 0.9, 0.0); } if co & COT != 0 { v.mui([-dai * 1.12, -r], [dai * 1.12, -r], 0.62); v.chu("$\\cot$", [dai * 1.12 + 8.0, -r], z * 0.9, 0.0); }
    if co & DAC != 0 { for k in 0..24 { let d = k * 15; if d % 30 != 0 && d % 45 != 0 { continue; } let p = |q: f32| cho([0.0; 2], q, d as f32); if d % 90 != 0 { v.ke(&[p(r - 7.0), p(r + 7.0)], 0.7, 0); v.chu(&format!("${}$", rad(d as f32, true).unwrap_or_default()), p(r + z * 1.55), z * 0.8, 0.5); } } } out.extend(v.o);
}
/// Một góc: bán kính, cung có hướng, hình chiếu, giá trị trên các trục và bảng bên cạnh.
pub fn ve_goc(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; let w = &g.n[n.i[0] as usize]; if w.k != K::Bd { return; } let (c, r, co) = (pos[n.i[0] as usize], w.f[0], w.i[3]); let mut v = Ve::new(n.pen, 1.0, c); let z = co_chu(r) * 0.8; let o = [0.0f32; 2]; let nho = |s: &str| format!("${s}$"); let cl = |s: &str| if s.contains("frac") { 0.8 } else { 0.85 };
    if n.i[2] >= PT { let h = (n.i[2] - PT) as usize; let m = n.f[0]; let d = diem(h, m); let y = m * r; match h { 0 => v.ke(&[[-r * 1.15, -y], [r * 1.15, -y]], 0.8, 1), 1 => v.ke(&[[y, -r * 1.15], [y, r * 1.15]], 0.8, 1), _ => {} } for a in &d { v.ke(&[o, cho(o, r, *a)], 0.95, 0); } let s = nho(&so_m(h, m, g.tx.get((n.i[3] as usize).wrapping_sub(1)).map(|t| &t[..])));
        match h { 0 if m.abs() > 1e-3 && (m.abs() - 1.0).abs() > 0.02 => v.chu(&s, [-8.0, -y - z * if s.contains("frac") { 1.15 } else { 0.7 }], cl(&s) * z, 1.0), 1 if m.abs() > 1e-3 && (m.abs() - 1.0).abs() > 0.02 => v.chu(&s, [y + 7.0 * m.signum(), z * if s.contains("frac") { 1.1 } else { 0.7 }], cl(&s) * z, if m > 0.0 { 0.0 } else { 1.0 }), 2 if co & TAN != 0 && m.abs() < 1.6 => { v.ke(&[o, [r, -y]], 0.7, 1); v.ke(&[[r, 0.0], [r, -y]], 1.4, 0); v.chu(&s, [r + 10.0, -y], cl(&s) * z, 0.0); } 3 if co & COT != 0 && m.abs() < 1.6 => { v.ke(&[o, [y, -r]], 0.7, 1); v.ke(&[[0.0, -r], [y, -r]], 1.4, 0); v.chu(&s, [y, -r - z * 0.9], cl(&s) * z, 0.5); } _ => {} } }
    else {
        let d = goc(g, id); let m = cho(o, r, d); let (cs, sn) = (m[0] / r, -m[1] / r); let k = thu_tu(g, id, |k| k < PT); v.ke(&[o, m], 1.0, 0);
        // cung có hướng, quá một vòng thì xoắn dần ra
        if d.abs() > 1.0 { let r0 = r * (0.17 + 0.07 * (k % 4) as f32); let e = (d.abs() / 6.0).ceil().max(6.0) as i32; let q: Vec<P> = (0..=e).map(|i| { let a = d * i as f32 / e as f32; cho(o, r0 + r * 0.05 * a.abs() / 360.0, a) }).collect(); v.ke(&q, 0.6, 0); let l = q.len(); if r0 * d.abs().to_radians() > 16.0 { let b = q[l - 1]; let a = q[l.saturating_sub(3)]; v.dau(a, b, 0.6); } }
        let phu = z * 0.72; if co & CHIEU != 0 { if cs.abs() > 0.01 && sn.abs() > 0.01 { v.ke(&[m, [m[0], 0.0]], 0.7, 1); v.ke(&[m, [0.0, m[1]]], 0.7, 1); } if cs.abs() > 0.01 { v.ke(&[o, [m[0], 0.0]], 1.5, 0); } if sn.abs() > 0.01 { v.ke(&[o, [0.0, m[1]]], 1.5, 0); }
            let vua = |x: f32| x.abs() > 0.14 && x.abs() < 0.985; if let (true, Some((s, _))) = (vua(cs), gia_tri(d, 1, true)) { v.chu(&nho(&s), [m[0], if sn >= 0.0 { phu * 1.35 } else { -phu * 1.35 }], cl(&s) * z, 0.5); } if let (true, Some((s, _))) = (vua(sn), gia_tri(d, 0, true)) { v.chu(&nho(&s), [if cs >= 0.0 { -9.0 } else { 9.0 }, m[1]], cl(&s) * z, if cs >= 0.0 { 1.0 } else { 0.0 }); } }
        for (bat, t, h) in [(TAN, sn / cs, 2), (COT, cs / sn, 3)] { if co & bat == 0 { continue; } if let Some((s, _)) = gia_tri(d, h, true).filter(|_| t.is_finite() && t.abs() < 1.6) { let q = if h == 2 { [r, -t * r] } else { [t * r, -r] }; let a = if h == 2 { [r, 0.0] } else { [0.0, -r] }; v.ke(&[o, q], 0.7, 1); if t.abs() > 0.01 { v.ke(&[a, q], 1.5, 0); if h == 2 { v.chu(&nho(&s), [r + 10.0, q[1]], cl(&s) * z, 0.0); } else { v.chu(&nho(&s), [q[0], -r - phu * 1.3], cl(&s) * z, 0.5); } } } }
        // số đo hoặc biểu thức của góc ở phía ngoài đường tròn
        if n.i[2] != GOC || co & DAC == 0 { let s = if n.i[2] == GOC { rad(d, true).unwrap_or_else(|| nguyen(d).map_or(ten(g, id), |k| format!("{k}^\\circ "))) } else { ten(g, id) }; let lech = if d.rem_euclid(90.0).min(90.0 - d.rem_euclid(90.0)) < 7.0 { 11.0 } else { 0.0 }; let w = crate::bieudo::rong(&nho(&s), z) / 2.0; let mut t = (d + lech).to_radians(); let xa = r + z * if co & DAC != 0 { 2.5 } else { 0.8 } + w * t.cos().abs(); // không đè lên trục tang, trục côtang
            let (mx, my) = ((r - w - 5.0) / xa, (r - z * 0.95) / xa); if co & COT != 0 && t.sin() > my { t = if t.cos() < 0.0 { PI - my.asin() } else { my.asin() }; } if co & TAN != 0 && t.cos() > mx { t = if t.sin() < 0.0 { -mx.acos() } else { mx.acos() }; }
            v.chu(&nho(&s), cho(o, xa, t.to_degrees()), z * if s.contains("frac") { 0.85 } else { 0.9 }, 0.5); }
    }
    out.extend(v.o); if co & SO == 0 { return; }
    let l = loi(g, id); let (s, k) = oxyz_lenh::viet(&l, co_chu(r), n.pen); let ra = r * if co & COT != 0 { 1.95 } else if co & TAN != 0 { 1.62 } else { 1.5 } + 20.0; let x = if c[0] + ra + k[0] > PAGE_W - 10.0 && c[0] - ra - k[0] > 0.0 { c[0] - ra - k[0] } else { (c[0] + ra).min((PAGE_W - 10.0 - k[0]).max(c[0] + r * 1.4)) }; let y = c[1] - r * 1.3 + n.f[1] * r; for mut q in s.into_iter().flatten() { for p in [&mut q.a, &mut q.b] { p[0] += x; p[1] += y; } out.push(q); }
}

#[cfg(test)]
mod tests {
    use super::*; use crate::Feel;
    const PEN: Pen = Pen { color: 1, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    /// Tính lại số từ chuỗi LaTeX để so với giá trị thật.
    fn tinh(s: &str) -> f64 { let t = s.replace("\\dfrac", "").replace("\\frac", "").replace("}{", ")/(").replace("\\sqrt{", "√(").replace(['{'], "(").replace('}', ")").replace("\\pi", "π"); dothi::doc(&t).unwrap_or_else(|_| panic!("{s} {t}")).tai(0.0) }
    #[test] fn special_angles_are_exact() { for k in -48..=48 { let d = k as f32 * 15.0; for h in 0..4 { let t = (d as f64).to_radians(); let v = match h { 0 => t.sin(), 1 => t.cos(), 2 => t.tan(), _ => 1.0 / t.tan() }; match gia_tri(d, h, true) { Some((s, true)) => assert!((tinh(&s) - v).abs() < 1e-6, "{} {d}: {s} khác {v}", HAM[h]), None => assert!(v.abs() > 1e6), q => panic!("{q:?}") } } } }
    #[test] fn reads_angles_and_equations() {
        let d = |t: &str| doc(t).unwrap()[0].1; assert_eq!(d("30°"), 30.0); assert_eq!(d("((π)/(6))"), 30.0); assert_eq!(d("-((3π)/(4))"), -135.0); assert_eq!(d("α = ((13π)/(6))"), 390.0); assert_eq!(d("0"), 0.0); let v = doc("sin x = ((1)/(2))\ncosx=-1\ntan(x)=√(3)").unwrap(); assert_eq!(v.iter().map(|q| q.0).collect::<Vec<_>>(), [5, 6, 7]); assert_eq!(v[0].1, 0.5); for b in ["", "30", "abc", "sin x = x", "sin x", "9000°"] { assert!(doc(b).is_err(), "{b}"); }
    }
    #[test] fn solutions_read_like_the_textbook() {
        let n = |h, m| nghiem(h, m, None)[1..].join(" "); assert!(n(0, 0.5).contains("\\dfrac{\\pi}{6}+k2\\pi") && n(0, 0.5).contains("\\dfrac{5\\pi}{6}+k2\\pi")); assert!(n(0, 0.0).contains("x=k\\pi")); assert!(n(1, 0.0).contains("\\dfrac{\\pi}{2}+k\\pi")); assert!(n(1, 1.0).contains("x=k2\\pi")); assert!(n(1, -1.0).contains("x=\\pi+k2\\pi")); assert!(n(0, 1.5).contains("vô nghiệm")); assert!(n(2, 1.0).contains("\\dfrac{\\pi}{4}+k\\pi")); assert!(n(1, -0.5).contains("\\pm \\dfrac{2\\pi}{3}")); assert!(n(0, 0.3).contains("\\pi-\\alpha"));
    }
    #[test] fn dragging_counts_turns_and_moves_related_angles() {
        let mut g = Geo::default(); let v = vong(&mut g, [600.0, 500.0], 200.0, PEN); let a = them(&mut g, v, v, GOC, 30.0, None, PEN); let b = them(&mut g, v, a, BU, 0.0, None, PEN); assert_eq!(goc(&g, b), 150.0);
        for d in (30..=430).step_by(20) { keo(&mut g, a, cho([600.0, 500.0], 260.0, d as f32)); } assert_eq!(g.n[a as usize].f[0], 430.0 - 10.0 + 10.0); assert_eq!(goc(&g, b), 180.0 - 430.0); keo(&mut g, a, cho([600.0, 500.0], 200.0, 46.0)); assert_eq!(g.n[a as usize].f[0], 405.0);
        keo(&mut g, b, cho([600.0, 500.0], 200.0, 121.0)); assert_eq!(goc(&g, b).rem_euclid(360.0), 120.0); let r = g.affected(&[a]); assert!(r[b as usize]);
        g.n[v as usize].i[3] = 31; let p = g.eval(); for d in 0..=72 { g.n[a as usize].f[0] = d as f32 * 15.0 - 540.0; let mut o = vec![]; for i in 0..g.n.len() { g.build(i as u32, &p, &mut o); } assert!(o.len() < 20000 && o.iter().all(|s| s.a[0].is_finite() && s.b[1].is_finite())); }
        g.n[v as usize].vis = false; g.orphan(); assert!(!g.n[a as usize].vis && !g.n[b as usize].vis);
    }
}
