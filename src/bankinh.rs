//! Bán kính nguyên tử, bán kính ion, xu hướng biến đổi trong bảng tuần hoàn, đồ thị theo Z, độ phân cực, mức năng lượng.
use crate::{geo::{Pen, P}, hinhmau::cung, nguyento::{self, NT}, phanung::*};

/// Bán kính nguyên tử (pm). Cột đầu: Hình 6.1 sách Hóa học 10 Chân trời sáng tạo. Cột sau: bán kính cộng hóa trị, Cordero và cộng sự, Dalton Trans. 2008.
const BK: [(&str, u16, u16); 44] = [("H", 37, 31), ("He", 31, 28), ("Li", 152, 128), ("Be", 112, 96), ("B", 85, 84), ("C", 77, 76), ("N", 75, 71), ("O", 73, 66), ("F", 72, 57), ("Ne", 71, 58), ("Na", 186, 166), ("Mg", 160, 141), ("Al", 143, 121), ("Si", 118, 111), ("P", 110, 107), ("S", 103, 105), ("Cl", 100, 102), ("Ar", 98, 106),
    ("K", 227, 203), ("Ca", 197, 176), ("Ga", 135, 122), ("Ge", 122, 120), ("As", 120, 119), ("Se", 119, 120), ("Br", 114, 120), ("Kr", 112, 116), ("Rb", 248, 220), ("Sr", 215, 195), ("In", 167, 142), ("Sn", 140, 139), ("Sb", 140, 139), ("Te", 142, 138), ("I", 133, 139), ("Xe", 131, 140),
    ("Cs", 265, 244), ("Ba", 222, 215), ("Tl", 170, 145), ("Pb", 146, 146), ("Bi", 150, 148), ("Po", 168, 140), ("At", 140, 150), ("Rn", 140, 150), ("Fr", 0, 260), ("Ra", 0, 221)];
/// Bán kính ion (pm), số phối trí 6, R. D. Shannon, Acta Cryst. A32 (1976). N3- chỉ có số liệu ở số phối trí 4. Fe2+, Fe3+ ở trạng thái spin cao.
const ION: [(&str, i64, f64); 30] = [("Li", 1, 76.0), ("Na", 1, 102.0), ("K", 1, 138.0), ("Rb", 1, 152.0), ("Cs", 1, 167.0), ("Be", 2, 45.0), ("Mg", 2, 72.0), ("Ca", 2, 100.0), ("Sr", 2, 118.0), ("Ba", 2, 135.0), ("Al", 3, 53.5), ("Ga", 3, 62.0), ("N", -3, 146.0), ("O", -2, 140.0), ("S", -2, 184.0), ("Se", -2, 198.0), ("Te", -2, 221.0), ("F", -1, 133.0), ("Cl", -1, 181.0), ("Br", -1, 196.0), ("I", -1, 220.0),
    ("Fe", 2, 78.0), ("Fe", 3, 64.5), ("Cu", 1, 77.0), ("Cu", 2, 73.0), ("Zn", 2, 74.0), ("Ag", 1, 115.0), ("Cr", 3, 61.5), ("Mn", 2, 83.0), ("Ni", 2, 69.0)];
/// Năng lượng ion hóa thứ nhất (kJ/mol) của Z = 1 đến 56, tính từ số liệu NIST Atomic Spectra Database.
const I1: [u16; 56] = [1312, 2372, 520, 900, 801, 1086, 1402, 1314, 1681, 2081, 496, 738, 578, 787, 1012, 1000, 1251, 1521, 419, 590, 633, 659, 651, 653, 717, 762, 760, 737, 745, 906, 579, 762, 944, 941, 1140, 1351, 403, 549, 600, 640, 652, 684, 687, 710, 720, 804, 731, 868, 558, 709, 831, 869, 1008, 1170, 376, 503];

fn sach(n: &Nhap) -> Result<bool, String> { match n.lay(&["solieu"]).map(gon).as_deref() { None | Some("sachgiaokhoa" | "sgk" | "sach") => Ok(true), Some("conghoatri") => Ok(false), _ => Err("Số liệu: sách giáo khoa hoặc cộng hóa trị".into()) } }
fn tra(ten: &str, sgk: bool) -> Option<f64> { BK.iter().find(|q| q.0 == ten).map(|q| if sgk { q.1 } else { q.2 } as f64).filter(|v| *v > 0.0) }
/// Khoảng số nguyên: `1-6`, `1 đến 6`, `2, 3`.
fn khoang(s: &str, lo: usize, hi: usize) -> Result<Vec<usize>, String> {
    let bao = || format!("Nhập số từ {lo} đến {hi}, ví dụ {lo}-{hi}"); let so = |t: &str| t.trim().parse::<usize>().ok().filter(|v| (lo..=hi).contains(v)); let mut o = vec![]; let s = s.replace("đến", "-").replace(['−', '–'], "-");
    for t in s.split([',', ';']).filter(|t| !t.trim().is_empty()) { match t.split_once('-') { Some((a, b)) => { let (a, b) = (so(a).ok_or_else(bao)?, so(b).ok_or_else(bao)?); if a > b { return Err(bao()); } o.extend(a..=b); } None => for q in t.split_whitespace() { o.push(so(q).ok_or_else(bao)?); } } }
    o.sort(); o.dedup(); if o.is_empty() { Err(bao()) } else { Ok(o) }
}

pub fn bang(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    if !n.dau.is_empty() { return Err(format!("Dòng \"{}\" thiếu dấu hai chấm", n.dau[0])); } n.chi(&["chuki", "solieu"])?; let sgk = sach(n)?; let ck = khoang(n.lay(&["chuki"]).unwrap_or("1-6"), 1, 6)?; let mut b = Ban::moi(pen); let (w, k) = (168.0, 0.27); let mut y = 0.0; let co = |z: usize| { let (c, r) = nguyento::cho(z); (if c < 2 { c } else { c.wrapping_sub(10) }, r) };
    for g in 0..8 { b.ghi([g as f32 * w, y], 27.0, nguyento::nhom(if g < 2 { g } else { g + 10 }), 0); } y += 34.0;
    for c in &ck {
        let hang: Vec<(usize, &str, f64)> = BK.iter().filter_map(|q| { let z = nguyento::tim(q.0)?; let (g, r) = co(z); if r + 1 == *c { tra(q.0, sgk).map(|v| (g, q.0, v)) } else { None } }).collect(); let to = hang.iter().map(|h| h.2).fold(0.0, f64::max) as f32 * k; y += to.max(18.0); b.ghi([-120.0, y], 30.0, &c.to_string(), 0);
        // kí hiệu nằm trong vòng tròn nếu đủ chỗ, không thì ở trên vòng tròn
        for (g, t, v) in &hang { let (o, r) = ([*g as f32 * w, y], *v as f32 * k); b.ke(&cung(o[0], o[1], r, r, 0.0, 360.0)); if r >= 26.0 { b.ghi(o, 27.0, t, 0); } else { b.ghi([o[0] + r + 8.0, o[1] - 8.0], 25.0, t, -1); } b.ghi([o[0], y + to.max(18.0) + 16.0], 22.0, &so(*v, 0), 0); }
        y += to.max(18.0) + 44.0;
    }
    if ck.len() > 1 { b.mui([-168.0, 44.0], [-168.0, y - 30.0], 0.85); } b.y = y + 34.0; b.mui([0.0, y], [7.0 * w, y], 0.85); b.ghi([7.0 * w + 16.0, y], 25.0, "giảm", -1); if ck.len() > 1 { b.ghi([-184.0, (y + 14.0) / 2.0], 25.0, "tăng", 1); }
    b.loi(-168.0, &format!("Đơn vị pm, 1 pm = 10^{{-12}} m{}.", if sgk { "" } else { ", bán kính cộng hóa trị" })); b.loi(-168.0, "Trong một chu kì, bán kính nguyên tử có xu hướng giảm dần từ trái sang phải."); if ck.len() > 1 { b.loi(-168.0, "Trong một nhóm A, bán kính nguyên tử có xu hướng tăng dần từ trên xuống dưới."); } Ok(b.xong(""))
}

/// Nguyên tử hoặc ion đơn nguyên tử: `Na`, `Mg2+`, `O2-`, `O^2-`.
fn hat(s: &str) -> Option<(usize, i64)> {
    let t = s.replace(['^', '{', '}'], "").replace(['−', '–'], "-"); let k = t.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(t.len()); let z = nguyento::tim(&t[..k])?; let r = &t[k..]; if r.is_empty() { return Some((z, 0)); }
    let d = if r.ends_with('+') { 1 } else if r.ends_with('-') { -1 } else { return None }; let m = r[..r.len() - 1].trim(); let m: i64 = if m.is_empty() { 1 } else { m.parse().ok().filter(|v| (1..=4).contains(v))? }; if d * m >= z as i64 + 1 { return None; } Some((z, d * m))
}
pub fn ten_hat(z: usize, d: i64) -> String { if d == 0 { NT[z - 1].0.into() } else { format!("{}^{{{}{}}}", NT[z - 1].0, if d.abs() > 1 { d.abs().to_string() } else { String::new() }, if d > 0 { '+' } else { '−' }) } }
pub fn so_sanh(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập các nguyên tử hoặc ion, ví dụ Na Na+ Cl Cl-")?; let sgk = sach(n)?; let mut them = vec![]; for m in n.khac(&["solieu"]) { let h = hat(&m.0).ok_or_else(|| format!("Không hiểu mục \"{}\"", m.0))?; if !m.1.is_empty() { them.push((h, doc_so(&m.1)?)); } }
    let mut v: Vec<(usize, i64, f64)> = vec![]; for t in s.split(|c: char| c.is_whitespace() || c == ',' || c == ';').filter(|t| !t.is_empty()) { let h = hat(t).ok_or_else(|| format!("Chưa đọc được \"{t}\"; ion ghi như Na+, O2-"))?; if v.iter().any(|q| (q.0, q.1) == h) { continue; }
        let r = them.iter().find(|q| q.0 == h).map(|q| q.1).or_else(|| if h.1 == 0 { tra(NT[h.0 - 1].0, sgk) } else { ION.iter().find(|q| q.0 == NT[h.0 - 1].0 && q.1 == h.1).map(|q| q.2) }).filter(|r| *r > 0.0 && *r < 1000.0).ok_or_else(|| format!("Chưa có số liệu của {t}, thêm dòng: {t}: 100"))?; v.push((h.0, h.1, r)); }
    if v.len() < 2 { return Err("Nhập từ hai nguyên tử hoặc ion trở lên".into()); } if v.len() > 12 { return Err("Nhiều nhất 12 nguyên tử hoặc ion".into()); }
    let mut b = Ban::moi(pen); let to = v.iter().map(|q| q.2).fold(0.0, f64::max) as f32; let k = (0.42f32).min(110.0 / to); let mut x = 0.0; for (z, d, r) in &v { let q = *r as f32 * k; let w = q.max(38.0); x += w; b.ke(&cung(x, 0.0, q, q, 0.0, 360.0)); b.cham([x, 0.0], 3.0); b.manh(&[[x, 0.0], [x + q * 0.8, -q * 0.6]]); b.ghi([x, to * k + 28.0], 30.0, &ten_hat(*z, *d), 0); b.ghi([x, to * k + 66.0], 24.0, &format!("{} pm", so(*r, 1)), 0); x += w + 34.0; }
    b.y = to * k + 104.0; let mut t = v.clone(); t.sort_by(|a, b| a.2.total_cmp(&b.2)); let mut o = String::from("Bán kính: "); for (i, q) in t.iter().enumerate() { if i > 0 { o += if q.2 == t[i - 1].2 { " = " } else { " < " }; } o += &ten_hat(q.0, q.1); } b.loi(0.0, &o);
    for l in giai_thich(&v) { b.loi(0.0, &l); } Ok(b.xong(""))
}
/// Chỉ nêu lí do khi số liệu đúng là như vậy.
fn giai_thich(v: &[(usize, i64, f64)]) -> Vec<String> {
    let mut o = vec![]; let mut t = v.to_vec(); t.sort_by_key(|q| q.0); let e = |q: &(usize, i64, f64)| q.0 as i64 - q.1; let giam = t.windows(2).all(|w| w[0].2 > w[1].2 && w[0].0 < w[1].0); let tang = t.windows(2).all(|w| w[0].2 < w[1].2);
    if t.iter().all(|q| e(q) == e(&t[0])) && giam { o.push(format!("Các hạt cùng có {} electron. Z càng lớn, hạt nhân hút electron càng mạnh, bán kính càng nhỏ.", e(&t[0]))); return o; }
    if t.iter().all(|q| q.1 == 0) { let c: Vec<_> = t.iter().map(|q| nguyento::cho(q.0)).collect(); if c.iter().all(|q| q.1 == c[0].1) && giam { o.push("Cùng chu kì, cùng số lớp electron: Z tăng, hạt nhân hút electron lớp ngoài cùng mạnh hơn, bán kính giảm.".into()); } if c.iter().all(|q| q.0 == c[0].0) && tang { o.push("Cùng nhóm A: số lớp electron tăng, bán kính tăng.".into()); } return o; }
    if t.iter().all(|q| q.1 == t[0].1) && t.iter().all(|q| nguyento::cho(q.0).0 == nguyento::cho(t[0].0).0) && tang { o.push("Cùng nhóm A, cùng điện tích: số lớp electron tăng, bán kính tăng.".into()); return o; }
    let lop = |z: usize, d: i64| nguyento::phan_lop_ion(z, d).and_then(|v| v.iter().map(|q| q.0).max()).unwrap_or(0);
    for q in v.iter().filter(|q| q.1 != 0) { let Some(a) = v.iter().find(|a| a.0 == q.0 && a.1 == 0) else { continue }; let (n, i) = (NT[q.0 - 1].0, ten_hat(q.0, q.1)); if q.1 > 0 && q.2 < a.2 { o.push(if lop(q.0, q.1) < lop(q.0, 0) { format!("{n} nhường {} electron thành {i}: mất lớp electron ngoài cùng nên bán kính giảm.", q.1) } else { format!("{n} nhường {} electron thành {i}: bán kính giảm.", q.1) }); } if q.1 < 0 && q.2 > a.2 { o.push(format!("{n} nhận {} electron thành {i}: các electron đẩy nhau mạnh hơn nên bán kính tăng.", -q.1)); } } o
}

/// tên, trong chu kì tăng, trong nhóm từ trên xuống tăng, lí do
const TC: [(&str, bool, bool, [&str; 2]); 5] = [
    ("Bán kính nguyên tử", false, true, ["Cùng chu kì: Z tăng, hạt nhân hút electron lớp ngoài cùng mạnh hơn, bán kính có xu hướng giảm.", "Cùng nhóm A: số lớp electron tăng, bán kính có xu hướng tăng."]),
    ("Độ âm điện", true, false, ["Cùng chu kì: bán kính giảm, khả năng hút electron liên kết mạnh hơn, độ âm điện tăng.", "Cùng nhóm A: bán kính tăng, khả năng hút electron liên kết yếu hơn, độ âm điện giảm."]),
    ("Năng lượng ion hóa thứ nhất", true, false, ["Cùng chu kì: hạt nhân hút electron lớp ngoài cùng mạnh hơn, năng lượng ion hóa có xu hướng tăng.", "Cùng nhóm A: electron lớp ngoài cùng xa hạt nhân hơn, năng lượng ion hóa có xu hướng giảm."]),
    ("Tính kim loại", false, true, ["Cùng chu kì: khả năng nhường electron giảm, tính kim loại giảm dần.", "Cùng nhóm A: khả năng nhường electron tăng, tính kim loại tăng dần."]),
    ("Tính phi kim", true, false, ["Cùng chu kì: khả năng nhận electron tăng, tính phi kim tăng dần.", "Cùng nhóm A: khả năng nhận electron giảm, tính phi kim giảm dần."])];
pub fn xu_huong(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    if !n.dau.is_empty() { return Err(format!("Dòng \"{}\" thiếu dấu hai chấm", n.dau[0])); } n.chi(&["tinhchat"])?; let t = n.lay(&["tinhchat"]).map_or("tatca".into(), gon); let k = match t.as_str() { "tatca" => None, "bankinh" | "bankinhnguyentu" => Some(0), "doamdien" => Some(1), "nangluongionhoa" | "nangluongionhoathunhat" => Some(2), "tinhkimloai" | "kimloai" => Some(3), "tinhphikim" | "phikim" => Some(4), _ => return Err("Tính chất: tất cả, bán kính, độ âm điện, năng lượng ion hóa, tính kim loại, tính phi kim".into()) };
    let mut b = Ban::moi(pen); let (w, h) = (46.0, 46.0); let f = |c: i32, r: i32| [c as f32 * w, r as f32 * h];
    b.ke(&[f(0, 0), f(1, 0), f(1, 1), f(2, 1), f(2, 3), f(12, 3), f(12, 1), f(17, 1), f(17, 0), f(18, 0), f(18, 7), f(0, 7), f(0, 0)]); for r in 1..7 { b.ghi([-20.0, (r as f32 + 0.5) * h], 22.0, &(r + 1).to_string(), 0); } b.ghi([-20.0, 0.5 * h], 22.0, "1", 0); for c in (0..18).filter(|c| *c < 2 || *c > 11) { let r = match c { 0 | 17 => 0, _ => 1 }; b.ghi([(c as f32 + 0.5) * w, r as f32 * h - 15.0], 18.0, nguyento::nhom(c), 0); }
    b.ghi([9.0 * w, -30.0], 28.0, k.map_or("Xu hướng biến đổi", |k| TC[k].0), 0);
    // mũi tên luôn chỉ chiều tăng
    let ngang = |b: &mut Ban, y: f32, phai: bool, t: &str| { let (l, r) = ([0.0, y], [18.0 * w, y]); if phai { b.mui(l, r, 0.9); } else { b.mui(r, l, 0.9); } b.ghi([9.0 * w, y + 24.0], 26.0, t, 0); };
    let doc = |b: &mut Ban, x: f32, xuong: bool, t: [&str; 3], canh: i8| { let (u, d) = ([x, 0.0], [x, 7.0 * h]); if xuong { b.mui(u, d, 0.9); } else { b.mui(d, u, 0.9); } for (i, t) in t.iter().enumerate() { b.ghi([x - 14.0 * canh as f32, 2.6 * h + 32.0 * i as f32], 25.0, t, canh); } };
    match k {
        None => { ngang(&mut b, 7.0 * h + 26.0, true, "Độ âm điện, năng lượng ion hóa, tính phi kim tăng"); ngang(&mut b, 7.0 * h + 92.0, false, "Bán kính nguyên tử, tính kim loại tăng"); doc(&mut b, -48.0, true, ["Bán kính,", "tính kim loại", "tăng"], 1); doc(&mut b, 18.0 * w + 26.0, false, ["Độ âm điện, năng lượng", "ion hóa, tính phi kim", "tăng"], -1); b.y = 7.0 * h + 156.0; b.loi(-48.0, "Mũi tên chỉ chiều tăng, xét với các nguyên tố nhóm A."); }
        Some(k) => { let q = &TC[k]; ngang(&mut b, 7.0 * h + 26.0, q.1, "tăng"); doc(&mut b, -48.0, q.2, ["", "tăng", ""], 1); b.y = 7.0 * h + 90.0; for l in q.3 { b.loi(-48.0, l); } }
    }
    Ok(b.xong(""))
}

pub fn do_thi(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    if !n.dau.is_empty() { return Err(format!("Dòng \"{}\" thiếu dấu hai chấm", n.dau[0])); } n.chi(&["dailuong", "z", "solieu"])?; let sgk = sach(n)?; let k = match n.lay(&["dailuong"]).map_or("bankinh".into(), gon).as_str() { "bankinh" | "bankinhnguyentu" => 0, "doamdien" => 1, "nangluongionhoa" | "nangluongionhoathunhat" => 2, _ => return Err("Đại lượng: bán kính, độ âm điện hoặc năng lượng ion hóa".into()) };
    let z = khoang(n.lay(&["z"]).unwrap_or("1-20"), 1, 56)?; let (z0, z1) = (z[0], z[z.len() - 1]); if z1 - z0 < 2 { return Err("Chọn ít nhất ba nguyên tố, ví dụ Z: 1-20".into()); }
    let gia = |z: usize| -> Option<f64> { let q = &NT[z - 1]; match k { 0 => tra(q.0, sgk), 1 => Some((q.3 as f64 * 100.0).round() / 100.0).filter(|v| *v > 0.0 && nguyento::cho(z).0 != 17), _ => Some(I1[z - 1] as f64) } }; let v: Vec<(usize, f64)> = z.iter().filter_map(|&z| gia(z).map(|g| (z, g))).collect(); if v.len() < 3 { return Err("Không đủ số liệu trong khoảng này".into()); }
    let mut b = Ban::moi(pen); let max = v.iter().map(|q| q.1).fold(0.0, f64::max); let bc = buoc(max, 5.0); let dem = (max / bc).ceil() + 0.4; let cao = 420.0f32; let ky = cao / (dem * bc) as f32; let n = z1 - z0; let dx = (1050.0 / (n + 1) as f32).clamp(30.0, 64.0); let at = |z: usize, g: f64| -> P { [(z - z0 + 1) as f32 * dx, -(g as f32) * ky] }; let rong = (n + 2) as f32 * dx;
    b.truc([0.0, 0.0], rong, cao + 10.0, "Z", ["Bán kính (pm)", "Độ âm điện", "Năng lượng ion hóa thứ nhất (kJ/mol)"][k]); let mut g = bc; while g <= max * 1.0001 + bc * 0.4 && g < dem * bc { b.vach([0.0, -(g as f32) * ky], false, &so(g, 1)); g += bc; } let bz = if n <= 24 { 1 } else { 5 }; for q in (z0..=z1).filter(|q| if bz == 1 { true } else { q % 5 == 0 }) { if bz == 1 && dx < 40.0 && (q - z0) % 2 == 1 { b.manh(&[[at(q, 0.0)[0], -6.0], [at(q, 0.0)[0], 6.0]]); } else { b.vach(at(q, 0.0), true, &q.to_string()); } }
    // chỗ thiếu số liệu thì để hở, không nối
    let mut run: Vec<P> = vec![]; let mut cu = 0; for (q, g) in &v { if cu != 0 && *q != cu + 1 { if run.len() > 1 { b.net.net(&run, 0.8, 0); } run.clear(); } run.push(at(*q, *g)); cu = *q; } if run.len() > 1 { b.net.net(&run, 0.8, 0); }
    for (i, (q, g)) in v.iter().enumerate() { let p = at(*q, *g); b.cham(p, 5.0); let tr = if i > 0 { v[i - 1].1 } else { *g }; let sa = v.get(i + 1).map_or(*g, |q| q.1); let dinh = *g >= tr && *g >= sa; let day = *g <= tr && *g <= sa; if n > 24 && !dinh && !day { continue; } let (x, y) = if day && !dinh { (0.0, 24.0) } else if dinh { (0.0, -22.0) } else if sa < tr { (15.0, -17.0) } else { (-15.0, -17.0) }; b.ghi([p[0] + x, p[1] + y], 23.0, NT[q - 1].0, 0); }
    b.y = 62.0; let l: &[&str] = match k { 0 => &["Bán kính nguyên tử giảm dần trong mỗi chu kì, tăng vọt khi sang chu kì mới."], 1 => &["Trong mỗi chu kì, độ âm điện tăng dần đến nhóm VIIA. Trong nhóm A, độ âm điện giảm dần."], _ => &["Trong mỗi chu kì, năng lượng ion hóa có xu hướng tăng, lớn nhất ở khí hiếm."] }; for l in l { b.loi(0.0, l); }
    if k == 2 && z0 <= 4 && z1 >= 8 { b.loi(0.0, "B < Be: electron 2p của B dễ tách hơn electron 2s của Be."); b.loi(0.0, "O < N: AO 2p của O có cặp electron ghép đôi đẩy nhau, N có phân lớp 2p nửa bão hòa."); }
    if k == 0 && z1 > 20 { b.loi(0.0, "Không vẽ các nguyên tố nhóm B."); } Ok(b.xong(""))
}

const KIM_LOAI: &str = " Li Be Na Mg Al K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Cs Ba La Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi ";
pub fn la_kim_loai(z: usize) -> bool { KIM_LOAI.contains(&format!(" {} ", NT[z - 1].0)) || (57..=71).contains(&z) || z >= 87 }
pub fn phan_cuc(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&[])?; if n.dau.is_empty() { return Err("Nhập liên kết, ví dụ H-Cl".into()); } if n.dau.len() > 6 { return Err("Nhiều nhất 6 liên kết".into()); } let mut b = Ban::moi(pen); let mut y = 0.0;
    for t in n.dau.iter() {
        let v: Vec<&str> = t.split(|c: char| c.is_whitespace() || matches!(c, '-' | '−' | '–' | ',')).filter(|q| !q.is_empty()).collect(); let [a, c] = v[..] else { return Err(format!("Ghi hai nguyên tố, ví dụ H-Cl, không phải \"{t}\"")) }; let z = |s: &str| nguyento::tim(s).filter(|z| NT[z - 1].3 > 0.0).ok_or_else(|| format!("Chưa có độ âm điện của {s}")); let (a, c) = (z(a)?, z(c)?);
        let e = |z: usize| (NT[z - 1].3 as f64 * 100.0).round() / 100.0; let d = ((e(a) - e(c)).abs() * 100.0).round() / 100.0; let kl = la_kim_loai(a) as u8 + la_kim_loai(c) as u8; if kl == 2 { return Err("Hai kim loại: liên kết kim loại, không xét theo hiệu độ âm điện".into()); }
        let ion = d >= 1.7 && kl == 1; let khong = d < 0.4; let (p, q) = ([0.0, y], [170.0, y]); let am = e(c) > e(a);
        if ion { b.ghi(p, 44.0, NT[a - 1].0, 0); b.ghi(q, 44.0, NT[c - 1].0, 0); let (s, t) = if am { (46.0, 124.0) } else { (124.0, 46.0) }; b.mui([s, y], [t, y], 0.8); b.ghi([85.0, y - 24.0], 24.0, "e", 0); }
        else { b.ghi(p, 44.0, NT[a - 1].0, 0); b.ghi(q, 44.0, NT[c - 1].0, 0); b.ke(&[[34.0, y], [136.0, y]]); let x = if khong { 85.0 } else if am { 112.0 } else { 58.0 }; for s in [-9.0, 9.0] { b.cham([x + s * 0.7, y - 15.0], 3.8); } if !khong { b.ghi([p[0], y - 42.0], 25.0, if am { "δ+" } else { "δ−" }, 0); b.ghi([q[0], y - 42.0], 25.0, if am { "δ−" } else { "δ+" }, 0); } }
        let (l, r) = (e(a).max(e(c)), e(a).min(e(c))); let loai = if ion { "liên kết ion" } else if khong { "liên kết cộng hóa trị không phân cực" } else { "liên kết cộng hóa trị phân cực" }; b.ghi([250.0, y - 20.0], 30.0, &format!("Δχ = {} − {} = {}", le(l, 2), le(r, 2), le(d, 2)), -1); b.ghi([250.0, y + 22.0], 30.0, loai, -1); if d >= 1.7 && kl == 0 { b.ghi([250.0, y + 62.0], 26.0, "Hai phi kim vẫn góp chung electron, dù Δχ ≥ 1,7", -1); y += 40.0; } y += 135.0;
    }
    b.y = y - 40.0; b.loi(-20.0, "0 ≤ Δχ < 0,4: cộng hóa trị không phân cực"); b.loi(-20.0, "0,4 ≤ Δχ < 1,7: cộng hóa trị phân cực"); b.loi(-20.0, "Δχ ≥ 1,7: thường là liên kết ion"); Ok(b.xong(""))
}

/// Thứ tự năng lượng các phân lớp: mức, lớp, phân lớp.
const MUC: [(u8, char); 19] = [(1, 's'), (2, 's'), (2, 'p'), (3, 's'), (3, 'p'), (4, 's'), (3, 'd'), (4, 'p'), (5, 's'), (4, 'd'), (5, 'p'), (6, 's'), (4, 'f'), (5, 'd'), (6, 'p'), (7, 's'), (5, 'f'), (6, 'd'), (7, 'p')];
pub fn muc(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập một nguyên tố, ví dụ Fe")?; n.chi(&[])?; let z = nguyento::tim(s).filter(|z| *z <= 36).ok_or("Nhập kí hiệu nguyên tố từ H đến Kr")?; let ph = nguyento::phan_lop(z); let cuoi = ph.iter().map(|q| MUC.iter().position(|m| m.0 == q.0 && m.1 == q.1).unwrap()).max().unwrap(); let mut b = Ban::moi(pen); let c = 40.0; let mut y = 0.0;
    for (i, (l, k)) in MUC[..=cuoi].iter().enumerate() {
        let e = ph.iter().find(|q| q.0 == *l && q.1 == *k).map_or(0, |q| q.2) as usize; let (m, x0) = match k { 's' => (1, 90.0), 'p' => (3, 180.0), _ => (5, 350.0) }; if i > 0 { y -= if matches!((l, k), (3, 'd')) { 46.0 } else if *k == 's' { 70.0 } else { 58.0 }; }
        for j in 0..m { let a = x0 + j as f32 * c; b.net.net(&[[a, y], [a + c, y], [a + c, y + c], [a, y + c], [a, y]], 0.7, 0); let co = [e > j, e > j + m]; for (t, on) in co.iter().enumerate() { if !on { continue; } let q = a + c * if !co[1] { 0.5 } else if t == 0 { 0.33 } else { 0.67 }; let (p, r, s) = if t == 0 { (y + c - 7.0, y + 7.0, 8.0) } else { (y + 7.0, y + c - 7.0, -8.0) }; b.net.net(&[[q, p], [q, r]], 0.65, 0); b.net.net(&[[q - 5.0, r + s], [q, r], [q + 5.0, r + s]], 0.65, 0); } }
        b.ghi(if *k == 's' { [x0 - 12.0, y + 20.0] } else { [x0 + m as f32 * c + 10.0, y + 20.0] }, 26.0, &format!("{l}{k}"), if *k == 's' { 1 } else { -1 });
    }
    b.mui([0.0, 70.0], [0.0, y - 40.0], 0.85); b.ghi([14.0, y - 50.0], 27.0, "Năng lượng", -1); b.y = 90.0; let mut v = ph.clone(); v.sort_by_key(|q| (q.0, "spdf".find(q.1))); b.loi(0.0, &format!("{} (Z = {z}): {}", NT[z - 1].0, v.iter().map(|q| format!("{}{}^{{{}}}", q.0, q.1, q.2)).collect::<Vec<_>>().join(" ")));
    if z == 24 || z == 29 { b.loi(0.0, if z == 24 { "Cr: 3d^{5} 4s^{1}, phân lớp 3d nửa bão hòa bền hơn." } else { "Cu: 3d^{10} 4s^{1}, phân lớp 3d bão hòa bền hơn." }); } Ok(b.xong(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn so_lieu_hop_li() {
        for (t, a, c) in BK { assert!(nguyento::tim(t).is_some()); if a > 0 { assert!((a as f64 / c as f64 - 1.0).abs() < 0.3, "{t}"); } } for (t, d, r) in ION { let z = nguyento::tim(t).unwrap(); assert!(nguyento::phan_lop_ion(z, d).is_some(), "{t}"); if let Some(a) = tra(t, true) { assert!(if d > 0 { r < a } else { r > a }, "{t}"); } }
        for z in [2, 10, 18, 36, 54] { assert!(I1[z - 1] > I1[z - 2] && I1[z - 1] > I1[z]); } assert!(I1[4] < I1[3] && I1[7] < I1[6]);
    }
    #[test] fn doc_ion() { assert_eq!(hat("O2-"), Some((8, -2))); assert_eq!(hat("Na+"), Some((11, 1))); assert_eq!(hat("Al^3+"), Some((13, 3))); assert_eq!(hat("Cl−"), Some((17, -1))); assert_eq!(hat("Cl"), Some((17, 0))); for s in ["", "O2", "X+", "Na9+", "+", "đ", "Li4+"] { assert_eq!(hat(s), None, "{s}"); } }
    #[test] fn li_do_dung() {
        let g = |s: &str| { let v: Vec<_> = s.split(' ').map(|t| { let h = hat(t).unwrap(); (h.0, h.1, if h.1 == 0 { tra(NT[h.0 - 1].0, true).unwrap() } else { ION.iter().find(|q| q.0 == NT[h.0 - 1].0 && q.1 == h.1).unwrap().2 }) }).collect(); giai_thich(&v).join("|") };
        assert!(g("O2- F- Na+ Mg2+ Al3+").contains("cùng có 10 electron")); assert!(g("Na Mg Al Si P S Cl").contains("Cùng chu kì")); assert!(g("F Cl Br I").contains("số lớp electron tăng")); assert!(g("Li+ Na+ K+").contains("cùng điện tích")); let t = g("Na Na+ Cl Cl-"); assert!(t.contains("mất lớp") && t.contains("đẩy nhau")); assert_eq!(g("Na Cl Br"), ""); assert!(!g("In Sn Sb Te I").contains("chu kì"));
    }
}
