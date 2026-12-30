//! Biến thiên enthalpy: sơ đồ hai mức, đường phản ứng có năng lượng hoạt hóa, tính theo enthalpy tạo thành và năng lượng liên kết.
use crate::{geo::{Pen, P}, hoa::{self, Chat, Pt}, phanung::*};

/// Enthalpy tạo thành chuẩn ở 298 K, kJ/mol. Nguồn: phụ lục nhiệt động OpenStax Chemistry 2e (theo CRC), cùng bộ số −74,6; −45,9; −393,5 thường dùng trong sách giáo khoa.
const TAO_THANH: &[(&str, &str, f64)] = &[("CO", "g", -110.5), ("CO2", "g", -393.5), ("CH4", "g", -74.6), ("C2H2", "g", 227.4), ("C2H4", "g", 52.4), ("C2H6", "g", -84.0), ("C3H8", "g", -103.8), ("C6H6", "l", 49.1), ("CH3OH", "l", -239.2), ("CH3OH", "g", -201.0), ("C2H5OH", "l", -277.6), ("C2H5OH", "g", -234.8), ("CH3COOH", "l", -484.3),
    ("H2O", "l", -285.8), ("H2O", "g", -241.8), ("H2O2", "l", -187.8), ("NH3", "g", -45.9), ("NO", "g", 91.3), ("NO2", "g", 33.2), ("N2O", "g", 81.6), ("N2O4", "g", 11.1), ("HNO3", "l", -174.1), ("NH4Cl", "s", -314.4), ("NH4NO3", "s", -365.6),
    ("SO2", "g", -296.8), ("SO3", "g", -395.7), ("H2S", "g", -20.6), ("H2SO4", "l", -814.0), ("HF", "g", -273.3), ("HCl", "g", -92.3), ("HBr", "g", -36.3), ("HI", "g", 26.5), ("NaCl", "s", -411.2), ("KCl", "s", -436.5), ("CaO", "s", -634.9), ("CaCO3", "s", -1207.6), ("Ca(OH)2", "s", -985.2),
    ("Al2O3", "s", -1675.7), ("Fe2O3", "s", -824.2), ("Fe3O4", "s", -1118.4), ("CuO", "s", -157.3), ("ZnO", "s", -350.5), ("SiO2", "s", -910.7), ("PCl3", "g", -287.0), ("PCl5", "g", -374.9), ("O3", "g", 142.7), ("I2", "g", 62.4)];
/// Đơn chất ở dạng bền nhất, enthalpy tạo thành bằng 0.
const DON_CHAT: &[(&str, &str)] = &[("H2", "g"), ("O2", "g"), ("N2", "g"), ("F2", "g"), ("Cl2", "g"), ("Br2", "l"), ("I2", "s"), ("C", "s"), ("S", "s"), ("Na", "s"), ("K", "s"), ("Mg", "s"), ("Ca", "s"), ("Al", "s"), ("Zn", "s"), ("Fe", "s"), ("Cu", "s"), ("Si", "s")];

struct Tinh { v: f64, loi: [String; 2] }
fn tra(c: &Chat, them: &[(Chat, f64)]) -> Result<f64, String> {
    let t = trang_thai(c); if let Some(q) = them.iter().find(|q| q.0.thuan == c.thuan && (trang_thai(&q.0) == t || trang_thai(&q.0).is_empty())) { return Ok(q.1); }
    let co: Vec<(&str, f64)> = TAO_THANH.iter().filter(|q| q.0 == c.thuan).map(|q| (q.1, q.2)).chain(DON_CHAT.iter().filter(|q| q.0 == c.thuan).map(|q| (q.1, 0.0))).collect();
    if t.is_empty() { return match co.len() { 0 => Err(format!("Chưa có số liệu của {0}, thêm dòng: {0}: −100", c.thuan)), 1 => Ok(co[0].1), _ => Err(format!("Ghi trạng thái của {0}: {0}({1}) hoặc {0}({2})", c.thuan, co[0].0, co[1].0)) }; }
    co.iter().find(|q| q.0 == t).map(|q| q.1).ok_or_else(|| format!("Chưa có số liệu của {0}, thêm dòng: {0}: −100", ten(c)))
}
/// ΔH = tổng của sản phẩm trừ tổng của chất đầu, mỗi chất nhân hệ số.
fn theo_tao_thanh(p: &Pt, them: &[(Chat, f64)]) -> Result<Tinh, String> {
    let (mut v, mut a, mut b) = (0.0, String::new(), String::new());
    for (ve, s) in [(&p.phai, 1.0), (&p.trai, -1.0)] { for c in ve { let (k, h) = (he_so(c)?, tra(c, them)?); v += s * k * h; let n = if k == 1.0 { String::new() } else { format!("{}⋅", c.he) }; let d = if a.is_empty() { "" } else if s > 0.0 { " + " } else { " − " }; a += &format!("{d}{n}Δ_{{f }}H°(‹{}›)", ten(c)); b += &format!("{d}{n}{}", co_ngoac(&so(h, 1))); } }
    Ok(Tinh { v, loi: [a, b] })
}
fn doc_dh(n: &Nhap, p: &Pt, quen: &[&str]) -> Result<Option<Tinh>, String> {
    if let Some(v) = n.so(&["dh", "drh", "h", "drh298"])? { return Ok(Some(Tinh { v, loi: Default::default() })); }
    let mut them = vec![]; for m in n.khac(quen) { let c = hoa::chat(&m.0).map_err(|_| format!("Không hiểu mục \"{}\"", m.0))?; if !m.1.is_empty() { them.push((c, doc_so(&m.1)?)); } } theo_tao_thanh(p, &them).map(Some)
}
fn kj(v: f64) -> String { format!("{} kJ", so(v, 1)) }

/// Đường năng lượng. `ea`: None là chỉ vẽ hai mức; Some(None) là có đỉnh nhưng không ghi số.
fn so_do(b: &mut Ban, trai: &str, phai: &str, dh: f64, ea: Option<Option<f64>>, xt: Option<Option<f64>>) -> Result<(), String> {
    let cao = 380.0f32; let ro = dh.abs().max(1.0); let nen = dh.max(0.0); // đỉnh phải cao hơn cả hai mức
    let e0 = ea.map(|e| e.unwrap_or(nen + ro * 0.6)); let e1 = xt.map(|e| e.unwrap_or_else(|| nen + (e0.unwrap_or(nen) - nen) * 0.5));
    for (e, t) in [(e0, "Ea"), (e1, "Ea xúc tác")] { if let Some(e) = e { if e <= nen { return Err(if nen > 0.0 { format!("{t} phải lớn hơn ΔH = {}", kj(nen)) } else { format!("{t} phải dương") }); } } } if let (Some(a), Some(c)) = (e0, e1) { if c >= a { return Err("Xúc tác làm giảm năng lượng hoạt hóa, Ea xúc tác phải nhỏ hơn Ea".into()); } }
    // hai mức cách nhau đủ thấy, đỉnh cách mức cao hơn đủ thấy
    let tren = e0.unwrap_or(nen); let cach = tren - dh.min(0.0); let mut k = (cao - 40.0) / cach as f32; if ea.is_none() { k = 230.0 / cach as f32; } let day = 0.0f32; let d = (dh.abs() as f32 * k).max(60.0) * dh.signum() as f32;
    let y_day = day - 70.0; let y0 = if d < 0.0 { y_day + d } else { y_day }; let y1 = y0 - d; let ymax = y0.min(y1); let dinh = |e: f64| -> f32 { let t = ((e - nen) / (tren - nen).max(1e-9)) as f32; ymax - (((tren - nen) as f32 * k).clamp(130.0, 230.0)) * t.max(0.2) };
    let (h, w0, w1) = (28.0, rong(trai, 28.0), rong(phai, 28.0)); let x0 = 28.0; let xa = x0 + w0.max(if ea.is_some() { 170.0 } else { 120.0 }) + 14.0; let ten_xt = match xt { Some(Some(v)) => format!("E_{{a}} (xúc tác) = {}", kj(v)), _ => "E_{a} (xúc tác)".into() }; let giua = xa + if ea.is_some() { rong(&ten_xt, 25.0).max(140.0) + 10.0 } else { 45.0 }; let xb = if ea.is_some() { giua + 150.0 } else { giua }; let xm = xb + w1.max(110.0) + 40.0; let xe = xm + 28.0;
    let top = e0.map_or(ymax, dinh); b.mui([0.0, day], [0.0, top - 70.0], 0.8); b.ghi([16.0, top - 76.0], 28.0, if ea.is_some() { "Năng lượng" } else { "Enthalpy" }, -1); if ea.is_some() { b.mui([0.0, day], [xe + 40.0, day], 0.8); b.ghi([(xe + 40.0) / 2.0, day + 30.0], 28.0, "Tiến trình phản ứng", 0); }
    b.ghi([x0 + 4.0, y0 + 26.0], h, trai, -1); b.ghi([xb + 14.0, y1 + 26.0], h, phai, -1);
    if ea.is_none() { b.ke(&[[x0, y0], [xa, y0]]); b.ke(&[[xb, y1], [xe, y1]]); }
    let duong = |e: f32| -> Vec<P> { let mut v = vec![[xa, y0]]; for i in 1..=60 { let t = i as f32 / 60.0; let (t, a, c, x) = if t <= 0.5 { (t * 2.0, y0, e, [xa, giua]) } else { (t * 2.0 - 1.0, e, y1, [giua, xb]) }; let s = (1.0 - (std::f32::consts::PI * t).cos()) / 2.0; v.push([x[0] + (x[1] - x[0]) * t, a + (c - a) * s]); } v };
    if let Some(e) = e0 { let t = dinh(e); let mut v = vec![[x0, y0]]; v.extend(duong(t)); v.push([xe, y1]); b.ke(&v);
        // Ea không xúc tác đo ở bên trái, Ea có xúc tác đo ngay dưới đỉnh thấp
        let xe0 = x0 + 34.0; b.dut(&[[xe0 - 16.0, t], [giua, t]]); b.mui([xe0, y0], [xe0, t], 0.7); let s = match ea { Some(Some(v)) => format!("E_{{a}} = {}", kj(v)), _ => "E_{a}".into() }; b.ghi([xe0 + 12.0, (y0 + t) / 2.0 - 20.0], 27.0, &s, -1);
        if let Some(c) = e1 { let c = dinh(c); let v = duong(c); b.net.net(&v, 0.8, 1); b.mui([giua, y0], [giua, c], 0.7); let s = &ten_xt; b.ghi([giua - 10.0, y0 + 24.0], 25.0, s, 1); }
    }
    b.dut(&[[xa, y0], [xe, y0]]); b.mui([xm, y0], [xm, y1], 0.8); b.ghi([xe + 12.0, (y0 + y1) / 2.0], 30.0, &format!("Δ_{{r }}H° = {}", kj(dh)), -1); Ok(())
}
fn ket(v: f64) -> &'static str { if v < 0.0 { "Phản ứng tỏa nhiệt." } else { "Phản ứng thu nhiệt." } }
fn loi_dh(b: &mut Ban, t: &Tinh) { if t.loi[0].is_empty() { b.loi(0.0, &format!("Δ_{{r }}H° = {} {} 0. {}", kj(t.v), if t.v < 0.0 { "<" } else { ">" }, ket(t.v))); return; } b.loi(0.0, &format!("Δ_{{r }}H° = {}", t.loi[0])); b.loi(0.0, &format!("= {} = {}", t.loi[1], kj(t.v))); b.loi(0.0, ket(t.v)); }

pub fn enthalpy(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Thiếu phương trình")?; let p = phuong_trinh(s)?; let t = doc_dh(n, &p, &["dh", "drh", "h", "drh298"])?.unwrap(); if t.v.abs() < 0.05 { return Err("ΔH bằng 0, không vẽ được sơ đồ".into()); }
    let mut b = Ban::moi(pen); so_do(&mut b, &ve_pt(&p.trai), &ve_pt(&p.phai), t.v, None, None)?; b.y = 60.0; loi_dh(&mut b, &t); Ok(b.xong(""))
}
pub fn hoat_hoa(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    const E: [&str; 1] = ["ea"]; const X: [&str; 4] = ["eaxuctac", "eaxt", "e'a", "xuctac"];
    let s = n.dong_dau("Thiếu phương trình")?; let p = phuong_trinh(s)?; let t = doc_dh(n, &p, &["dh", "drh", "h", "drh298", "ea", "eaxuctac", "eaxt", "e'a", "xuctac"])?.unwrap(); if t.v.abs() < 0.05 { return Err("ΔH bằng 0, không vẽ được sơ đồ".into()); }
    let xt = if n.co(&X) { Some(n.so(&X)?) } else { None }; let ea = n.so(&E)?; if ea.is_none() && xt.flatten().is_some() { return Err("Nhập cả Ea khi không có xúc tác".into()); } if ea.is_some() && xt == Some(None) { return Err("Nhập Ea xúc tác, hoặc xóa dòng đó".into()); }
    let mut b = Ban::moi(pen); so_do(&mut b, &ve_pt(&p.trai), &ve_pt(&p.phai), t.v, Some(ea), xt)?; b.y = 75.0; loi_dh(&mut b, &t); if xt.is_some() { b.loi(0.0, "Nét đứt: khi có xúc tác. Xúc tác làm giảm E_{a}, không làm thay đổi Δ_{r }H°."); } Ok(b.xong(""))
}

/// Tách "4C-H + 2O=O" thành số liên kết và tên liên kết.
fn vong(s: &str) -> Result<Vec<(f64, String)>, String> {
    s.split('+').map(|q| { let q = q.trim().replace(['–', '−'], "-").replace('#', "≡"); let k = q.find(|c: char| c.is_ascii_uppercase()).ok_or_else(|| format!("Chưa đọc được liên kết \"{q}\""))?; let (a, l) = q.split_at(k); if !l.contains(['-', '=', '≡']) || l.len() > 12 { return Err(format!("Chưa đọc được liên kết \"{q}\", ví dụ 4C-H")); } let n = if a.trim().is_empty() { 1.0 } else { doc_so(a)? }; if n <= 0.0 { return Err("Số liên kết phải dương".into()); } Ok((n, l.trim().to_string())) }).collect()
}
pub fn lien_ket(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Thiếu dòng số liên kết")?; let (a, c) = s.split_once("->").ok_or("Thiếu mũi tên ->, ví dụ: H-H + Cl-Cl -> 2H-Cl")?; let (a, c) = (vong(a)?, vong(c)?); let gia = |l: &str| -> Result<f64, String> { let q = n.muc.iter().find(|m| m.0.replace(['–', '−'], "-").replace('#', "≡").replace(' ', "") == l).filter(|m| !m.1.is_empty()).ok_or_else(|| format!("Thiếu năng lượng liên kết {l}, thêm dòng {l}: 400"))?; doc_so(&q.1).and_then(|v| if v > 0.0 { Ok(v) } else { Err("Năng lượng liên kết phải dương".into()) }) };
    let (mut v, mut x, mut y) = (0.0, String::new(), String::new()); for (ve, s) in [(&a, 1.0), (&c, -1.0)] { for (k, l) in ve { let e = gia(l)?; v += s * k * e; let d = if x.is_empty() { "" } else if s > 0.0 { " + " } else { " − " }; let q = if *k == 1.0 { String::new() } else { format!("{}⋅", so(*k, 1)) }; x += &format!("{d}{q}E_{{{}}}", l.replace('-', " - ").replace('=', " = ").replace('≡', " ≡ ")); y += &format!("{d}{q}{}", so(e, 1)); } }
    if v.abs() < 0.05 { return Err("ΔH bằng 0, không vẽ được sơ đồ".into()); }
    // phá vỡ liên kết thu nhiệt, tạo liên kết tỏa nhiệt: ba mức
    let tong = |v: &[(f64, String)]| -> Result<f64, String> { v.iter().map(|(k, l)| gia(l).map(|e| e * k)).sum() }; let (pha, tao) = (tong(&a)?, tong(&c)?); let k = 300.0 / pha.max(tao) as f32; let y0 = (pha - pha.max(tao)) as f32 * k; let top = -300.0f32; let (ya, yb) = (top + pha as f32 * k, top + tao as f32 * k); let _ = y0;
    let (ya, yb) = if (ya - yb).abs() < 50.0 { let m = (ya + yb) / 2.0; let g = 25.0 * (ya - yb).signum(); (m + g, m - g) } else { (ya, yb) };
    let mut b = Ban::moi(pen); let day = ya.max(yb) + 60.0; b.mui([0.0, day], [0.0, top - 60.0], 0.8); b.ghi([16.0, top - 66.0], 28.0, "Enthalpy", -1); b.ke(&[[30.0, ya], [330.0, ya]]); b.ke(&[[150.0, top], [610.0, top]]); b.ke(&[[430.0, yb], [820.0, yb]]); b.dut(&[[330.0, ya], [820.0, ya]]);
    b.ghi([34.0, ya + 26.0], 27.0, "chất đầu", -1); b.ghi([450.0, yb + 26.0], 27.0, "sản phẩm", -1); b.ghi([380.0, top - 24.0], 27.0, "nguyên tử", 0); b.mui([210.0, ya], [210.0, top], 0.8); b.mui([540.0, top], [540.0, yb], 0.8); b.mui([790.0, ya], [790.0, yb], 0.8);
    b.ghi([222.0, (ya + top) / 2.0], 27.0, &format!("+{}", kj(pha)), -1); b.ghi([552.0, (yb.min(ya) + top) / 2.0], 27.0, &kj(-tao), -1); b.ghi([832.0, (ya + yb) / 2.0], 30.0, &format!("Δ_{{r }}H° = {}", kj(v)), -1);
    b.y = day + 50.0; b.loi(0.0, &format!("Δ_{{r }}H° = {x}")); b.loi(0.0, &format!("= {y} = {}", kj(v))); b.loi(0.0, ket(v)); Ok(b.xong("Chỉ tính khi các chất đều ở thể khí"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dh(s: &str) -> f64 { theo_tao_thanh(&phuong_trinh(s).unwrap(), &[]).unwrap().v }
    fn gan(a: f64, b: f64) { assert!((a - b).abs() < 0.06, "{a} khác {b}"); }
    /// Đối chiếu với giá trị tính tay.
    #[test] fn tinh_dung() { gan(dh("CH4(g) + 2O2(g) -> CO2(g) + 2H2O(l)"), -890.5); gan(dh("N2(g) + 3H2(g) -> 2NH3(g)"), -91.8); gan(dh("CaCO3(s) -> CaO(s) + CO2(g)"), 179.2); gan(dh("2SO2 + O2 -> 2SO3"), -197.8); gan(dh("Al + Fe2O3 -> Al2O3 + Fe"), -851.5); assert!(theo_tao_thanh(&phuong_trinh("H2 + O2 -> H2O").unwrap(), &[]).is_err()); }
}
