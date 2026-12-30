//! Đường chuẩn độ acid – base: tính pH theo cân bằng điện tích, vẽ điểm tương đương và khoảng đổi màu của chất chỉ thị.
use crate::{geo::Pen, hoa, phanung::*};

/// Tên, số H+ hoặc OH−, là acid, hằng số pKa hoặc pKb (None: mạnh).
const CHAT: [(&str, f64, bool, Option<f64>); 13] = [("HCl", 1.0, true, None), ("HBr", 1.0, true, None), ("HI", 1.0, true, None), ("HNO3", 1.0, true, None), ("H2SO4", 2.0, true, None), ("HClO4", 1.0, true, None), ("CH3COOH", 1.0, true, Some(4.76)), ("HCOOH", 1.0, true, Some(3.75)),
    ("NaOH", 1.0, false, None), ("KOH", 1.0, false, None), ("Ba(OH)2", 2.0, false, None), ("Ca(OH)2", 2.0, false, None), ("NH3", 1.0, false, Some(4.75))];
struct Dd { ten: &'static str, h: f64, acid: bool, pk: Option<f64>, c: f64, v: f64 }
fn doc(m: &(String, String), binh: bool) -> Result<Dd, String> {
    let t = hoa::chat(&m.0)?.thuan; let k = CHAT.iter().find(|c| c.0 == t).ok_or_else(|| format!("Chưa có {t}. Có: {}", CHAT.iter().map(|c| c.0).collect::<Vec<_>>().join(", ")))?;
    let s = m.1.replace("mL", " ").replace("ml", " ").replace('M', " ").replace([';'], " "); let v = day_so(&s)?; if v.len() != if binh { 2 } else { 1 } { return Err(if binh { format!("{t}: cần nồng độ và thể tích, ví dụ 0,1 M 20 mL") } else { format!("{t}: chỉ cần nồng độ, ví dụ 0,1 M") }); }
    if !(1e-3..=5.0).contains(&v[0]) { return Err("Nồng độ từ 0,001 M đến 5 M".into()); } if binh && !(0.1..=5000.0).contains(&v[1]) { return Err("Thể tích phải dương, tính bằng mL".into()); } Ok(Dd { ten: k.0, h: k.1, acid: k.2, pk: k.3, c: v[0], v: *v.get(1).unwrap_or(&0.0) })
}
/// pH khi đã trộn: `a`, `b` là nồng độ chung của acid và base (tính theo H+, OH−).
pub fn ph(a: f64, pka: Option<f64>, b: f64, pkb: Option<f64>) -> f64 {
    let du = |p: f64| { let h = 10f64.powf(-p); let oh = 1e-14 / h; let am = a * pka.map_or(1.0, |k| { let k = 10f64.powf(-k); k / (k + h) }); let duong = b * pkb.map_or(1.0, |k| { let k = 10f64.powf(-k); k / (k + oh) }); h + duong - oh - am };
    let (mut l, mut r) = (-1.0, 15.0); for _ in 0..70 { let m = (l + r) / 2.0; if du(m) > 0.0 { l = m; } else { r = m; } } (l + r) / 2.0
}

pub fn ve(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    if let Some(d) = n.dau.first() { return Err(format!("Dòng \"{d}\" thiếu dấu hai chấm")); } const K: [&str; 2] = ["chithi", "chatchithi"]; let v: Vec<_> = n.khac(&K).collect(); if v.len() != 2 { return Err("Cần hai dòng: dung dịch trong bình và dung dịch trên buret".into()); }
    let (x, y) = (doc(v[0], true)?, doc(v[1], false)?); if x.acid == y.acid { return Err("Cần một acid và một base".into()); } if y.pk.is_some() { return Err("Dung dịch trên buret phải là acid mạnh hoặc base mạnh".into()); }
    if (x.ten, y.ten) == ("Ba(OH)2", "H2SO4") || (x.ten, y.ten) == ("H2SO4", "Ba(OH)2") || (x.ten, y.ten) == ("Ca(OH)2", "H2SO4") || (x.ten, y.ten) == ("H2SO4", "Ca(OH)2") { return Err("Phản ứng tạo kết tủa, chưa có trong bài".into()); }
    let vt = x.c * x.h * x.v / (y.c * y.h); let tinh = |v: f64| { let t = x.v + v; let (p, q) = (x.c * x.h * x.v / t, y.c * y.h * v / t); if x.acid { ph(p, x.pk, q, y.pk) } else { ph(q, y.pk, p, x.pk) } }; let ptd = tinh(vt); if vt > 1e5 || vt < 1e-2 { return Err("Nồng độ hai dung dịch chênh nhau quá nhiều".into()); }
    let ct: Vec<(&str, f64, f64)> = match gon(n.lay(&K).unwrap_or("")).as_str() { "" | "khong" => vec![], "phenolphthalein" | "phenolphtalein" | "pp" => vec![("phenolphthalein", 8.3, 10.0)], "methyldacam" | "metyldacam" | "methylorange" => vec![("methyl da cam", 3.1, 4.4)], "cahai" => vec![("phenolphthalein", 8.3, 10.0), ("methyl da cam", 3.1, 4.4)], _ => return Err("Chỉ thị: phenolphthalein, methyl da cam, cả hai hoặc không".into()) };
    let mut b = Ban::moi(pen); let (w, h) = (640.0f32, 460.0f32); let vm = vt * 2.0; let at = |v: f64, p: f64| [(v / vm) as f32 * w, -(p / 14.0) as f32 * h]; b.truc([0.0, 0.0], w + 50.0, h + 50.0, &format!("V_{{‹{}›}} (mL)", y.ten), "pH"); b.ghi([-14.0, 24.0], 24.0, "0", 1);
    for p in (2..=14).step_by(2) { b.vach(at(0.0, p as f64), false, &p.to_string()); } let st = buoc(vm, 8.0); let mut i = 1; while st * i as f64 <= vm * 1.0001 { let v = st * i as f64; if (v - vt).abs() > st * 0.45 || (v - vt).abs() < 1e-9 * vt { b.vach([at(v, 0.0)[0], 0.0], true, &so(v, 3)); } i += 1; }
    // dày điểm quanh bước nhảy
    let mut q: Vec<f64> = (0..=80).map(|i| vm * i as f64 / 80.0).collect(); for i in 0..60 { let d = vt * 0.2 * 0.82f64.powi(i); q.extend([vt - d, vt + d]); } q.push(vt); q.sort_by(f64::total_cmp); let d: Vec<_> = q.iter().map(|v| at(*v, tinh(*v).clamp(0.0, 14.0))).collect(); b.ke(&d);
    let e = at(vt, ptd); b.dut(&[[e[0], 0.0], e, [0.0, e[1]]]); b.net.cham(e, 6.0 + pen.base * 0.5); if (vt / st - (vt / st).round()).abs() > 1e-6 { b.ghi([e[0], 28.0], 24.0, &so(vt, 2), 0); } // tên đặt tránh các đường của chất chỉ thị
    let ke: Vec<f32> = ct.iter().flat_map(|c| [c.1, c.2]).map(|p| at(0.0, p)[1]).collect(); let dy = [10.0f32, -14.0, 24.0, -28.0, 42.0, -44.0, 60.0, -60.0, 80.0].into_iter().find(|d| ke.iter().all(|k| (e[1] + d - k).abs() > 20.0)).unwrap_or(10.0); b.ghi([e[0] + 22.0, e[1] + dy], 27.0, "điểm tương đương", -1);
    for (t, a, c) in &ct { for p in [a, c] { let g = at(0.0, *p); b.dut(&[[0.0, g[1]], [w, g[1]]]); b.ghi([w + 10.0, g[1]], 22.0, &so(*p, 1), -1); } let g = at(0.0, (a + c) / 2.0); b.ghi([w + 66.0, g[1]], 26.0, t, -1); }
    b.y = 76.0; let (a, k) = if x.acid { (&x, &y) } else { (&y, &x) }; let muoi = if k.ten == "NH3" { match a.ten { "H2SO4" => "(NH4)2SO4".to_string(), t => format!("NH4{}", &t[1..]) } } else { let (m, d) = match k.ten { "NaOH" => ("Na", 1), "KOH" => ("K", 1), "Ba(OH)2" => ("Ba", 2), _ => ("Ca", 2) }; match (a.ten, d) { ("H2SO4", _) => format!("{m}2SO4"), ("CH3COOH", 1) => format!("CH3COO{m}"), ("HCOOH", 1) => format!("HCOO{m}"), ("CH3COOH", _) => format!("(CH3COO)2{m}"), ("HCOOH", _) => format!("(HCOO)2{m}"), (t, 1) => format!("{m}{}", &t[1..]), (t, _) if t.len() == 3 => format!("{m}{}2", &t[1..]), (t, _) => format!("{m}({})2", &t[1..]) } };
    b.pt(0.0, "", &format!("{} + {} -> {muoi}{}", a.ten, k.ten, if k.ten == "NH3" { "" } else { " + H2O" }))?; let hs = |d: &Dd, o: &Dd| if d.h == 1.0 && o.h == 2.0 || d.h == o.h { String::new() } else { "2⋅".to_string() };
    b.loi(0.0, &format!("Điểm tương đương: {}C_{{‹{}›}}⋅V_{{‹{}›}} = {}C_{{‹{}›}}⋅V_{{‹{}›}}", hs(&x, &y), x.ten, x.ten, hs(&y, &x), y.ten, y.ten)); b.loi(0.0, &format!("V_{{‹{}›}} = {} mL, pH {} {}", y.ten, so(vt, 2), if ptd.fract().abs() < 1e-6 || (ptd - 7.0).abs() < 1e-4 { "=" } else { "≈" }, so(ptd, 1))); if x.pk.is_some() { b.loi(0.0, &format!("Tính với {} = {}", if x.acid { "pK_{a}" } else { "pK_{b}" }, so(x.pk.unwrap(), 2))); }
    // chất chỉ thị chỉ dùng được khi khoảng đổi màu nằm trong bước nhảy (sai số 0,1%)
    let (p0, p1) = (tinh(vt * 0.999), tinh(vt * 1.001)); let (p0, p1) = (p0.min(p1), p0.max(p1)); let sai: Vec<&str> = ct.iter().filter(|c| c.2 < p0 || c.1 > p1).map(|c| c.0).collect(); Ok(b.xong(&if sai.is_empty() { String::new() } else { format!("Khoảng đổi màu của {} nằm ngoài bước nhảy pH", sai.join(", ")) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn gan(a: f64, b: f64) { assert!((a - b).abs() < 0.02, "{a} khác {b}"); }
    /// Đối chiếu các giá trị tính tay: 20 mL HCl 0,1 M với NaOH 0,1 M, và CH3COOH, NH3 0,1 M.
    #[test] fn ph_dung() {
        let f = |v: f64, k: Option<f64>| { let t = 20.0 + v; ph(2.0 / t, k, 0.1 * v / t, None) }; gan(f(0.0, None), 1.0); gan(f(18.0, None), 2.279); gan(f(19.98, None), 4.30); gan(f(20.0, None), 7.0); gan(f(20.02, None), 9.70); gan(f(40.0, None), 12.523);
        gan(f(0.0, Some(4.76)), 2.88); gan(f(10.0, Some(4.76)), 4.76); gan(f(20.0, Some(4.76)), 8.73); let g = |v: f64| { let t = 20.0 + v; ph(0.1 * v / t, None, 2.0 / t, Some(4.75)) }; gan(g(0.0), 11.12); gan(g(20.0), 5.28);
    }
}
