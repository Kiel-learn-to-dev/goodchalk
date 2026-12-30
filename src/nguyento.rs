//! Bảng tuần hoàn 118 nguyên tố và các hình lấy từ đó: ô nguyên tố, cấu hình electron, ô orbital, mô hình nguyên tử.
//! Nguyên tử khối: bảng rút gọn của CIAAW/IUPAC (bản 2024); nguyên tố không có đồng vị bền ghi số khối trong ngoặc vuông.
//! Độ âm điện theo Pauling (CRC); chỗ các nguồn không thống nhất thì để trống. Cấu hình electron đã đối chiếu hai nguồn độc lập.
use crate::{geo::{Pen, P}, hinhmau::*, hoa::{ghi, rong, thuong}, Seg};
use std::f32::consts::TAU;

/// kí hiệu, tên, nguyên tử khối trung bình, độ âm điện (0: không ghi), số electron của khí hiếm liền trước, phần còn lại
pub type Nt = (&'static str, &'static str, &'static str, f32, usize, &'static str);
pub const NT: [Nt; 118] = [
    ("H","Hydrogen","1,0080",2.2,0,"1s1"), ("He","Helium","4,0026",0.0,0,"1s2"), ("Li","Lithium","6,94",0.98,2,"2s1"), ("Be","Beryllium","9,0122",1.57,2,"2s2"), ("B","Boron","10,81",2.04,2,"2s2 2p1"),
    ("C","Carbon","12,011",2.55,2,"2s2 2p2"), ("N","Nitrogen","14,007",3.04,2,"2s2 2p3"), ("O","Oxygen","15,999",3.44,2,"2s2 2p4"), ("F","Fluorine","18,998",3.98,2,"2s2 2p5"), ("Ne","Neon","20,180",0.0,2,"2s2 2p6"),
    ("Na","Sodium","22,990",0.93,10,"3s1"), ("Mg","Magnesium","24,305",1.31,10,"3s2"), ("Al","Aluminium","26,982",1.61,10,"3s2 3p1"), ("Si","Silicon","28,085",1.9,10,"3s2 3p2"), ("P","Phosphorus","30,974",2.19,10,"3s2 3p3"),
    ("S","Sulfur","32,06",2.58,10,"3s2 3p4"), ("Cl","Chlorine","35,45",3.16,10,"3s2 3p5"), ("Ar","Argon","39,95",0.0,10,"3s2 3p6"), ("K","Potassium","39,098",0.82,18,"4s1"), ("Ca","Calcium","40,078",1.0,18,"4s2"),
    ("Sc","Scandium","44,956",1.36,18,"3d1 4s2"), ("Ti","Titanium","47,867",1.54,18,"3d2 4s2"), ("V","Vanadium","50,942",1.63,18,"3d3 4s2"), ("Cr","Chromium","51,996",1.66,18,"3d5 4s1"), ("Mn","Manganese","54,938",1.55,18,"3d5 4s2"),
    ("Fe","Iron","55,845",1.83,18,"3d6 4s2"), ("Co","Cobalt","58,933",1.88,18,"3d7 4s2"), ("Ni","Nickel","58,693",1.91,18,"3d8 4s2"), ("Cu","Copper","63,546",1.9,18,"3d10 4s1"), ("Zn","Zinc","65,38",1.65,18,"3d10 4s2"),
    ("Ga","Gallium","69,723",1.81,18,"3d10 4s2 4p1"), ("Ge","Germanium","72,630",2.01,18,"3d10 4s2 4p2"), ("As","Arsenic","74,922",2.18,18,"3d10 4s2 4p3"), ("Se","Selenium","78,971",2.55,18,"3d10 4s2 4p4"),
    ("Br","Bromine","79,904",2.96,18,"3d10 4s2 4p5"), ("Kr","Krypton","83,798",3.0,18,"3d10 4s2 4p6"), ("Rb","Rubidium","85,468",0.82,36,"5s1"), ("Sr","Strontium","87,62",0.95,36,"5s2"), ("Y","Yttrium","88,906",1.22,36,"4d1 5s2"),
    ("Zr","Zirconium","91,222",1.33,36,"4d2 5s2"), ("Nb","Niobium","92,906",1.6,36,"4d4 5s1"), ("Mo","Molybdenum","95,95",2.16,36,"4d5 5s1"), ("Tc","Technetium","[98]",0.0,36,"4d5 5s2"), ("Ru","Ruthenium","101,07",2.2,36,"4d7 5s1"),
    ("Rh","Rhodium","102,91",2.28,36,"4d8 5s1"), ("Pd","Palladium","106,42",2.2,36,"4d10"), ("Ag","Silver","107,87",1.93,36,"4d10 5s1"), ("Cd","Cadmium","112,41",1.69,36,"4d10 5s2"), ("In","Indium","114,82",1.78,36,"4d10 5s2 5p1"),
    ("Sn","Tin","118,71",1.96,36,"4d10 5s2 5p2"), ("Sb","Antimony","121,76",2.05,36,"4d10 5s2 5p3"), ("Te","Tellurium","127,60",2.1,36,"4d10 5s2 5p4"), ("I","Iodine","126,90",2.66,36,"4d10 5s2 5p5"),
    ("Xe","Xenon","131,29",2.6,36,"4d10 5s2 5p6"), ("Cs","Caesium","132,91",0.79,54,"6s1"), ("Ba","Barium","137,33",0.89,54,"6s2"), ("La","Lanthanum","138,91",1.1,54,"5d1 6s2"), ("Ce","Cerium","140,12",1.12,54,"4f1 5d1 6s2"),
    ("Pr","Praseodymium","140,91",1.13,54,"4f3 6s2"), ("Nd","Neodymium","144,24",1.14,54,"4f4 6s2"), ("Pm","Promethium","[145]",0.0,54,"4f5 6s2"), ("Sm","Samarium","150,36",1.17,54,"4f6 6s2"),
    ("Eu","Europium","151,96",0.0,54,"4f7 6s2"), ("Gd","Gadolinium","157,25",1.2,54,"4f7 5d1 6s2"), ("Tb","Terbium","158,93",0.0,54,"4f9 6s2"), ("Dy","Dysprosium","162,50",1.22,54,"4f10 6s2"),
    ("Ho","Holmium","164,93",1.23,54,"4f11 6s2"), ("Er","Erbium","167,26",1.24,54,"4f12 6s2"), ("Tm","Thulium","168,93",1.25,54,"4f13 6s2"), ("Yb","Ytterbium","173,05",0.0,54,"4f14 6s2"),
    ("Lu","Lutetium","174,97",1.27,54,"4f14 5d1 6s2"), ("Hf","Hafnium","178,49",1.3,54,"4f14 5d2 6s2"), ("Ta","Tantalum","180,95",1.5,54,"4f14 5d3 6s2"), ("W","Tungsten","183,84",2.36,54,"4f14 5d4 6s2"),
    ("Re","Rhenium","186,21",1.9,54,"4f14 5d5 6s2"), ("Os","Osmium","190,23",2.2,54,"4f14 5d6 6s2"), ("Ir","Iridium","192,22",2.2,54,"4f14 5d7 6s2"), ("Pt","Platinum","195,08",2.28,54,"4f14 5d9 6s1"),
    ("Au","Gold","196,97",2.54,54,"4f14 5d10 6s1"), ("Hg","Mercury","200,59",2.0,54,"4f14 5d10 6s2"), ("Tl","Thallium","204,38",1.62,54,"4f14 5d10 6s2 6p1"), ("Pb","Lead","207,2",2.33,54,"4f14 5d10 6s2 6p2"),
    ("Bi","Bismuth","208,98",2.02,54,"4f14 5d10 6s2 6p3"), ("Po","Polonium","[209]",2.0,54,"4f14 5d10 6s2 6p4"), ("At","Astatine","[210]",2.2,54,"4f14 5d10 6s2 6p5"), ("Rn","Radon","[222]",0.0,54,"4f14 5d10 6s2 6p6"),
    ("Fr","Francium","[223]",0.0,86,"7s1"), ("Ra","Radium","[226]",0.9,86,"7s2"), ("Ac","Actinium","[227]",1.1,86,"6d1 7s2"), ("Th","Thorium","232,04",1.3,86,"6d2 7s2"), ("Pa","Protactinium","231,04",1.5,86,"5f2 6d1 7s2"),
    ("U","Uranium","238,03",0.0,86,"5f3 6d1 7s2"), ("Np","Neptunium","[237]",0.0,86,"5f4 6d1 7s2"), ("Pu","Plutonium","[244]",0.0,86,"5f6 7s2"), ("Am","Americium","[243]",0.0,86,"5f7 7s2"), ("Cm","Curium","[247]",0.0,86,"5f7 6d1 7s2"),
    ("Bk","Berkelium","[247]",0.0,86,"5f9 7s2"), ("Cf","Californium","[251]",0.0,86,"5f10 7s2"), ("Es","Einsteinium","[252]",0.0,86,"5f11 7s2"), ("Fm","Fermium","[257]",0.0,86,"5f12 7s2"),
    ("Md","Mendelevium","[258]",0.0,86,"5f13 7s2"), ("No","Nobelium","[259]",0.0,86,"5f14 7s2"), ("Lr","Lawrencium","[262]",0.0,86,"5f14 7s2 7p1"), ("Rf","Rutherfordium","[267]",0.0,86,"5f14 6d2 7s2"),
    ("Db","Dubnium","[268]",0.0,86,"5f14 6d3 7s2"), ("Sg","Seaborgium","[271]",0.0,86,"5f14 6d4 7s2"), ("Bh","Bohrium","[274]",0.0,86,"5f14 6d5 7s2"), ("Hs","Hassium","[269]",0.0,86,"5f14 6d6 7s2"),
    ("Mt","Meitnerium","[276]",0.0,86,"5f14 6d7 7s2"), ("Ds","Darmstadtium","[281]",0.0,86,"5f14 6d9 7s1"), ("Rg","Roentgenium","[281]",0.0,86,"5f14 6d10 7s1"), ("Cn","Copernicium","[285]",0.0,86,"5f14 6d10 7s2"),
    ("Nh","Nihonium","[286]",0.0,86,"5f14 6d10 7s2 7p1"), ("Fl","Flerovium","[289]",0.0,86,"5f14 6d10 7s2 7p2"), ("Mc","Moscovium","[288]",0.0,86,"5f14 6d10 7s2 7p3"), ("Lv","Livermorium","[293]",0.0,86,"5f14 6d10 7s2 7p4"),
    ("Ts","Tennessine","[294]",0.0,86,"5f14 6d10 7s2 7p5"), ("Og","Oganesson","[294]",0.0,86,"5f14 6d10 7s2 7p6"),];
const VIET: [(&str, &str); 13] = [("Na", "natri"), ("K", "kali"), ("Al", "nhôm"), ("Fe", "sắt"), ("Cu", "đồng"), ("Zn", "kẽm"), ("Ag", "bạc"), ("Sn", "thiếc"), ("Au", "vàng"), ("Hg", "thủy ngân"), ("Pb", "chì"), ("S", "lưu huỳnh"), ("N", "nitơ")];
const NHOM: [&str; 18] = ["IA", "IIA", "IIIB", "IVB", "VB", "VIB", "VIIB", "VIIIB", "VIIIB", "VIIIB", "IB", "IIB", "IIIA", "IVA", "VA", "VIA", "VIIA", "VIIIA"];
pub fn nhom(cot: usize) -> &'static str { NHOM[cot] }
pub fn tim(s: &str) -> Option<usize> { NT.iter().position(|n| n.0 == s).map(|i| i + 1) }
/// Cột 0..18 và hàng 0..9 trong bảng dạng dài; hàng 7, 8 là lanthanide và actinide.
pub fn cho(z: usize) -> (usize, usize) {
    match z { 1 => (0, 0), 2 => (17, 0), 57..=71 => (z - 57 + 2, 7), 89..=103 => (z - 89 + 2, 8), _ => { let (row, dau) = match z { 3..=10 => (1, 3), 11..=18 => (2, 11), 19..=36 => (3, 19), 37..=54 => (4, 37), 55..=86 => (5, 55), _ => (6, 87) }; let k = z - dau; let c = match row { 1 | 2 => if k < 2 { k } else { k + 10 }, 3 | 4 => k, _ => if k < 2 { k } else { k - 14 } }; (c, row) } }
}
/// Khối nguyên tố: s, p, d, f.
pub fn khoi(z: usize) -> char { let (c, r) = cho(z); if z == 2 || c < 2 { 's' } else if r > 6 { if c == 16 { 'd' } else { 'f' } } else if c < 12 { 'd' } else { 'p' } }
/// Phân lớp electron của nguyên tử, xếp theo lớp.
pub fn phan_lop(z: usize) -> Vec<(u8, char, u8)> {
    if z == 0 || z > 118 { return vec![]; } let n = &NT[z - 1]; let mut o = phan_lop(n.4); o.extend(n.5.split(' ').map(|t| (t.as_bytes()[0] - b'0', t.as_bytes()[1] as char, t[2..].parse::<u8>().unwrap()))); xep(&mut o); o
}
fn xep(o: &mut [(u8, char, u8)]) { o.sort_by_key(|q| (q.0, "spdf".find(q.1))); }
/// Ion: cation mất electron từ lớp ngoài cùng trước, anion nhận thêm cho tới khí hiếm.
pub fn phan_lop_ion(z: usize, dien: i64) -> Option<Vec<(u8, char, u8)>> {
    let mut o = phan_lop(z); if dien < 0 { let e = z as i64 - dien; if ![2, 10, 18, 36, 54, 86].contains(&e) || dien < -4 { return None; } return Some(phan_lop(e as usize)); } let mut k = dien; if k >= z as i64 || k > 8 { return None; }
    while k > 0 { let i = (0..o.len()).max_by_key(|&i| (o[i].0, "spdf".find(o[i].1)))?; o[i].2 -= 1; if o[i].2 == 0 { o.remove(i); } k -= 1; } Some(o)
}
fn hiem(e: usize) -> usize { [2, 10, 18, 36, 54, 86].into_iter().filter(|q| *q < e).max().unwrap_or(0) }
type Chu = Vec<(char, f32, f32)>;
fn chu_lop(v: &[(u8, char, u8)]) -> Chu { let mut t = vec![]; for (n, l, k) in v { t.push(((b'0' + n) as char, 1.0, 0.0)); t.push((*l, 1.0, 0.0)); if *l > 'a' && *l != 's' && *l != 'p' { t.push((' ', 0.22, 0.0)); } for q in k.to_string().chars() { t.push((q, 0.6, -0.5)); } t.push((' ', 0.35, 0.0)); } t.pop(); t }
/// Viết gọn theo khí hiếm.
fn gon(z: usize) -> Chu { let c = NT[z - 1].4; let loi = phan_lop(c); let v: Vec<_> = phan_lop(z).into_iter().filter(|q| !loi.contains(q)).collect(); let mut t = if c > 0 { thuong(&format!("[{}]", NT[c - 1].0)) } else { vec![] }; t.extend(chu_lop(&v)); t }
fn dien_chu(d: i64) -> Chu { if d == 0 { return vec![]; } let mut t: Chu = vec![]; if d.abs() > 1 { t.push(((b'0' + d.unsigned_abs() as u8) as char, 0.6, -0.5)); } t.push((if d > 0 { '+' } else { '−' }, 0.6, -0.5)); t }

/// Dòng cấu hình electron.
pub fn cau_hinh(z: usize, d: i64, at: P, pen: Pen) -> Option<Vec<Seg>> { let v = phan_lop_ion(z, d)?; let mut b = But::new(pen, true); let mut t = thuong(NT[z - 1].0); t.extend(dien_chu(d)); t.extend(thuong(&format!(" (Z = {z}): "))); t.extend(chu_lop(&v)); if d == 0 && NT[z - 1].4 > 0 { t.extend(thuong("  hay  ")); t.extend(gon(z)); } ghi(&mut b, &t, at[0], at[1], 40.0); Some(b.out) }
/// Hàng ô orbital của các phân lớp sau khí hiếm; mỗi ô xếp electron độc thân trước rồi mới ghép đôi.
pub fn orbital(z: usize, d: i64, at: P, pen: Pen) -> Option<Vec<Seg>> {
    let v = phan_lop_ion(z, d)?; let e = (z as i64 - d) as usize; let loi = phan_lop(hiem(e)); let mut ngoai: Vec<_> = v.iter().filter(|q| !loi.contains(q)).copied().collect(); if ngoai.is_empty() { ngoai = v.clone(); }
    // phân lớp p, d còn trống của lớp ngoài cùng không vẽ, đúng như cách ghi trong sách
    let mut b = But::new(pen, true); let (mut x, y, c) = (at[0], at[1], 42.0);
    for (n, l, k) in ngoai { let m = match l { 's' => 1, 'p' => 3, 'd' => 5, _ => 7 }; for i in 0..m { let a = x + i as f32 * c; b.net(&[[a, y], [a + c, y], [a + c, y + c], [a, y + c], [a, y]], 0.75, 0); for (j, up) in [(i, true), (i + m, false)] { if j < k as usize { let e = a + c * if k as usize <= i + m && up { 0.5 } else if up { 0.33 } else { 0.67 }; let (p, q) = if up { (y + c - 8.0, y + 8.0) } else { (y + 8.0, y + c - 8.0) }; b.net(&[[e, p], [e, q]], 0.65, 0); let s = if up { 1.0 } else { -1.0 }; b.net(&[[e - 5.0, q + 9.0 * s], [e, q], [e + 5.0, q + 9.0 * s]], 0.65, 0); } } }
        let mut ten = chu_lop(&[(n, l, k)]); for q in &mut ten { if q.1 == 1.0 { q.1 = 1.0; } } let w = rong(&ten, 28.0); ghi(&mut b, &ten, x + (m as f32 * c - w) / 2.0, y + c + 16.0, 28.0); x += m as f32 * c + 30.0; }
    Some(b.out)
}
/// Ô nguyên tố như trong sách: số hiệu, nguyên tử khối, kí hiệu, tên, độ âm điện, cấu hình.
pub fn o_nguyen_to(z: usize, pen: Pen) -> Vec<Seg> {
    let n = &NT[z - 1]; let mut b = But::new(pen, true); let (w, h) = (236.0, 250.0); b.net(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h], [0.0, 0.0]], 0.9, 0);
    ghi(&mut b, &thuong(&z.to_string()), 14.0, 14.0, 32.0); let m = thuong(n.2); let l = rong(&m, 26.0); ghi(&mut b, &m, w - 14.0 - l, 16.0, 26.0); let mut giua = |t: Chu, y: f32, h: f32| { let l = rong(&t, h); let k = ((w - 24.0) / l).min(1.0); ghi(&mut b, &t, (w - l * k) / 2.0, y + h * (1.0 - k) / 2.0, h * k); };
    giua(thuong(n.0), 56.0, 58.0); giua(thuong(n.1), 132.0, 27.0); if n.3 > 0.0 { giua(thuong(&format!("{:.2}", n.3).replace('.', ",")), 177.0, 22.0); } giua(gon(z), 214.0, 21.0); b.out
}
/// Mô hình nguyên tử theo lớp electron.
pub fn mo_hinh(z: usize, pen: Pen) -> Vec<Seg> {
    let mut b = But::new(pen, true); let mut lop = [0u32; 9]; for q in phan_lop(z) { lop[q.0 as usize] += q.2 as u32; } let t = format!("+{z}"); b.net(&cung(0.0, 0.0, 28.0, 28.0, 0.0, 360.0), 0.9, 0); b.chu([0.0, 0.0], 24.0, &t, 0.75);
    for (i, k) in lop[1..].iter().enumerate().filter(|q| *q.1 > 0) { let r = 62.0 + 33.0 * i as f32; b.net(&cung(0.0, 0.0, r, r, 0.0, 360.0), 0.6, 0); let c = (*k as f32 / 2.0).ceil(); for j in 0..*k { let cap = j / 2; let a = if *k <= 8 { -TAU / 4.0 + TAU * cap as f32 / c.min(4.0) + if j % 2 == 0 && j + 1 == *k { 0.0 } else { (j % 2) as f32 * 2.0 - 1.0 } * 8.0 / r } else { -TAU / 4.0 + TAU * j as f32 / *k as f32 }; b.cham([r * a.cos(), r * a.sin()], 5.0); } } b.out
}
/// Cả bảng tuần hoàn dạng dài.
pub fn ca_bang(pen: Pen) -> Vec<Seg> {
    let (w, h) = (72.0, 62.0); let mut b = But::new(pen, true); let goc = |c: usize, r: usize| [c as f32 * w, r as f32 * h + if r > 6 { 34.0 } else { 0.0 }];
    for z in 1..=118 { let (c, r) = cho(z); let [x, y] = goc(c, r); b.net(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]], 0.4, 0); ghi(&mut b, &thuong(&z.to_string()), x + 5.0, y + 6.0, 14.0); let t = thuong(NT[z - 1].0); let l = rong(&t, 28.0); ghi(&mut b, &t, x + (w - l) / 2.0, y + 25.0, 28.0); }
    for (r, t) in [(5, "57-71"), (6, "89-103")] { let [x, y] = goc(2, r); b.net(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]], 0.4, 0); b.chu([x + w / 2.0, y + h / 2.0], 17.0, t, 0.75); }
    for c in (0..18).filter(|c| *c != 7 && *c != 9) { let r = match c { 0 | 17 => 0, 1 | 12..=16 => 1, _ => 3 }; let [x, y] = goc(c, r); b.chu([x + w / 2.0, y - 15.0], 18.0, NHOM[c], 0.75); } for r in 0..7 { let [x, y] = goc(0, r); b.chu([x - 20.0, y + h / 2.0], 22.0, &(r + 1).to_string(), 0.75); } b.out
}
/// Dòng tóm tắt ở chân màn hình.
pub fn tom_tat(z: usize) -> String { let n = &NT[z - 1]; let (c, r) = cho(z); let ho = r > 6; let vi = VIET.iter().find(|v| v.0 == n.0).map_or(String::new(), |v| format!(" ({})", v.1)); format!("{z} {}, {}{vi}. Nguyên tử khối {}{}; chu kì {}, {}", n.0, n.1, n.2, if n.3 > 0.0 { format!("; độ âm điện {:.2}", n.3).replace('.', ",") } else { String::new() }, if ho { r - 1 } else { r + 1 }, if ho { if r == 7 { "nhóm IIIB, họ lanthanide".into() } else { "nhóm IIIB, họ actinide".to_string() } } else { format!("nhóm {}", NHOM[c]) }) }

#[cfg(test)]
mod tests {
    use super::*;
    fn t(v: Vec<(u8, char, u8)>) -> String { v.iter().map(|q| format!("{}{}{}", q.0, q.1, q.2)).collect::<Vec<_>>().join(" ") }
    #[test] fn du_electron() { for z in 1..=118 { let v = phan_lop(z); assert_eq!(v.iter().map(|q| q.2 as usize).sum::<usize>(), z); for q in v { let m = match q.1 { 's' => 2, 'p' => 6, 'd' => 10, _ => 14 }; assert!(q.2 > 0 && q.2 <= m, "{z}"); } } }
    #[test] fn dung_ngoai_le() { assert_eq!(t(phan_lop(24)), "1s2 2s2 2p6 3s2 3p6 3d5 4s1"); assert_eq!(t(phan_lop(29)), "1s2 2s2 2p6 3s2 3p6 3d10 4s1"); assert_eq!(t(phan_lop(46)), "1s2 2s2 2p6 3s2 3p6 3d10 4s2 4p6 4d10"); assert!(t(phan_lop(79)).ends_with("5s2 5p6 5d10 6s1")); assert!(t(phan_lop(26)).ends_with("3d6 4s2")); }
    #[test] fn ion() { let i = |z, d| phan_lop_ion(z, d).map(t).unwrap_or_default(); assert!(i(26, 3).ends_with("3p6 3d5")); assert!(i(26, 2).ends_with("3p6 3d6")); assert!(i(29, 2).ends_with("3d9")); assert!(i(17, -1).ends_with("3s2 3p6")); assert_eq!(i(11, 1), "1s2 2s2 2p6"); assert_eq!(i(17, -2), ""); assert_eq!(i(1, 1), ""); }
    #[test] fn vi_tri() { let mut s = std::collections::HashSet::new(); for z in 1..=118 { assert!(s.insert(cho(z))); assert!(cho(z).0 < 18 && cho(z).1 < 9); } for (s, c, r) in [("Fe", 7, 3), ("Cl", 16, 2), ("Hf", 3, 5), ("Og", 17, 6), ("Al", 12, 2), ("Au", 10, 5), ("Rf", 3, 6), ("Lu", 16, 7)] { assert_eq!(cho(tim(s).unwrap()), (c, r), "{s}"); } }
    #[test] fn khop_nguyen_tu_khoi_lam_tron() { for (s, m) in crate::hoa::NT { let v = NT[tim(s).unwrap() - 1].2.trim_matches(['[', ']']).replace(',', ".").parse::<f32>().unwrap(); assert!((v - m).abs() < 1.0, "{s}"); } }
    #[test] fn ve_het() { let pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.0, direction: false, kind: 0 } }; for z in 1..=118 { assert!(!o_nguyen_to(z, pen).is_empty() && !mo_hinh(z, pen).is_empty() && orbital(z, 0, [0.0; 2], pen).is_some() && cau_hinh(z, 0, [0.0; 2], pen).is_some()); assert!(!tom_tat(z).is_empty()); } assert!(ca_bang(pen).len() < 60000); }
}
