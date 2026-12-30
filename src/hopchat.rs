//! Các chất vẽ theo dòng công thức, vòng Haworth hay phức chất: polymer, chất béo, peptide, carbohydrate, phức chất.
//! `ve` nhận tên, SMILES, công thức phức chất hay chuỗi peptide rồi chọn cách vẽ; chất còn lại chuyển cho `huuco`.
use crate::{geo::{Pen, P}, hinhmau::*, huuco::{self, Kieu, CHAT}, phuc, Seg};

/// Cách vẽ đang chọn. `pt`: polymer viết cả phương trình điều chế.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cach { pub kieu: Kieu, pub vong: bool, pub pt: bool }

/// Các nhóm chất hữu cơ trong bảng chọn.
pub const LOP: &[&str] = &["Hydrocarbon", "Halogen, alcohol, phenol", "Aldehyde, ketone, acid", "Ester, chất béo", "Carbohydrate", "Amine, amino acid", "Chất khác"];
/// Vòng Haworth: `p` vòng 6 cạnh, `f` vòng 5 cạnh, `r` vòng 5 cạnh quay ngược; `1v:OH` là nhóm OH quay xuống ở C số 1, `^` quay lên.
/// `~` nối cầu O sang vòng sau, `<` đầu mạch bên trái, `>` đầu mạch bên phải.
pub const DUONG: &[(&str, &str, &str)] = &[
    ("α-Glucose", "alpha-glucose glucozo mach vong", "p 1v:OH 2v:OH 3^:OH 4v:OH 5^:CH2OH"),
    ("β-Glucose", "beta-glucose", "p 1^:OH 2v:OH 3^:OH 4v:OH 5^:CH2OH"),
    ("α-Fructose", "alpha-fructose", "f 2v:OH 2^:CH2OH 3^:OH 4v:OH 5^:CH2OH"),
    ("β-Fructose", "beta-fructose fructozo mach vong", "f 2^:OH 2v:CH2OH 3^:OH 4v:OH 5^:CH2OH"),
    ("Saccharose", "saccarozo sucrose duong mia", "p 1v:~ 2v:OH 3^:OH 4v:OH 5^:CH2OH | r 2v:~ 2^:CH2OH 3v:OH 4^:OH 5v:CH2OH"),
    ("Maltose", "mantozo maltozo", "p 1v:~ 2v:OH 3^:OH 4v:OH 5^:CH2OH | p 4v:~ 1v:OH 2v:OH 3^:OH 5^:CH2OH"),
    ("Amylose", "amilozo tinh bot", "p 4v:< 1v:~ 2v:OH 3^:OH 5^:CH2OH | p 4v:~ 1v:> 2v:OH 3^:OH 5^:CH2OH"),
    ("Amylopectin", "amilopectin", "p 4v:< 1v:~ 2v:OH 3^:OH 5^:CH2OH | p 4v:~ 1v:> 2v:OH 3^:OH 5^:CH2 | p 4v:< 1v:! 2v:OH 3^:OH 5^:CH2OH"),
    ("Cellulose", "xenlulozo", "p 4v:< 1^:~ 2v:OH 3^:OH 5^:CH2OH | p 4v:~ 1^:> 2v:OH 3^:OH 5^:CH2OH"),
];
/// Chất béo: ba gốc acid béo.
pub const BEO: &[(&str, &str, &str)] = &[("Tristearin", "tristearoylglycerol", "C17H35"), ("Tripalmitin", "tripalmitoylglycerol", "C15H31"), ("Triolein", "trioleoylglycerol", "C17H33"), ("Trilinolein", "trilinoleoylglycerol", "C17H31")];
/// Polymer, viết theo dòng: `-` `=` là liên kết, `{trên;dưới}` là nhánh, `@o` `@p` là vòng benzene trong mạch, `$..$` là hình từ SMILES.
pub const POLYMER: &[(&str, &str, &str)] = &[
    ("Polyethylene (PE)", "polietilen polyethylene pe", "nCH2=CH2 ->[xt, t°, p] (-CH2-CH2-)n"),
    ("Polypropylene (PP)", "polipropilen polypropylene pp", "nCH2=CH{;CH3} ->[xt, t°, p] (-CH2-CH{;CH3}-)n"),
    ("Poly(vinyl chloride) (PVC)", "pvc", "nCH2=CH{;Cl} ->[xt, t°, p] (-CH2-CH{;Cl}-)n"),
    ("Polystyrene (PS)", "polistiren polystyrene ps", "nCH2=CH{;C6H5} ->[xt, t°, p] (-CH2-CH{;C6H5}-)n"),
    ("Poly(methyl methacrylate)", "pmma thuy tinh huu co plexiglas", "nCH2=C{CH3;COOCH3} ->[xt, t°, p] (-CH2-C{CH3;COOCH3}-)n"),
    ("Poly(vinyl acetate)", "pva pvac", "nCH2=CH{;OOCCH3} ->[xt, t°, p] (-CH2-CH{;OOCCH3}-)n"),
    ("Poly(vinyl alcohol)", "", "(-CH2-CH{;OOCCH3}-)n + nNaOH ->[t°] (-CH2-CH{;OH}-)n + nCH3COONa"),
    ("Polytetrafluoroethylene", "teflon ptfe", "nCF2=CF2 ->[xt, t°, p] (-CF2-CF2-)n"),
    ("Tơ nitron (olon)", "polyacrylonitrile poliacrilonitrin olon nitron", "nCH2=CH{;CN} ->[xt, t°, p] (-CH2-CH{;CN}-)n"),
    ("Cao su buna", "polybuta-1,3-diene polibutadien buna", "nCH2=CH-CH=CH2 ->[xt, t°, p] (-CH2-CH=CH-CH2-)n"),
    ("Cao su isoprene", "polyisoprene poliisopren", "nCH2=C{CH3;}-CH=CH2 ->[xt, t°, p] (-CH2-C{CH3;}=CH-CH2-)n"),
    ("Cao su chloroprene", "polychloroprene policloropren", "nCH2=C{Cl;}-CH=CH2 ->[xt, t°, p] (-CH2-C{Cl;}=CH-CH2-)n"),
    ("Cao su buna-S", "buna-s", "nCH2=CH-CH=CH2 + nCH2=CH{;C6H5} ->[xt, t°, p] (-CH2-CH=CH-CH2-CH2-CH{;C6H5}-)n"),
    ("Cao su buna-N", "buna-n", "nCH2=CH-CH=CH2 + nCH2=CH{;CN} ->[xt, t°, p] (-CH2-CH=CH-CH2-CH2-CH{;CN}-)n"),
    ("Cao su thiên nhiên", "cis-polyisoprene", "($*C/C(C)=C\\C*$)n"),
    ("Tơ capron (nylon-6)", "capron nylon-6 policaproamit", "n$O=C1CCCCCN1$ ->[xt, t°] (-NH-[CH2]5-CO-)n"),
    ("Tơ nylon-6 từ amino acid", "", "nH2N-[CH2]5-COOH ->[xt, t°] (-NH-[CH2]5-CO-)n + nH2O"),
    ("Tơ nylon-7 (enang)", "nylon-7 enang enan", "nH2N-[CH2]6-COOH ->[xt, t°] (-NH-[CH2]6-CO-)n + nH2O"),
    ("Tơ nylon-6,6", "nylon-6,6 nilon-6,6", "nH2N-[CH2]6-NH2 + nHOOC-[CH2]4-COOH ->[xt, t°] (-NH-[CH2]6-NH-CO-[CH2]4-CO-)n + 2nH2O"),
    ("Poly(ethylene terephthalate)", "pet to lapsan lapsan", "nHOOC-@p-COOH + nHO-CH2-CH2-OH ->[xt, t°] (-CO-@p-CO-O-CH2-CH2-O-)n + 2nH2O"),
    ("Poly(phenol formaldehyde)", "ppf novolac nhua novolac", "n$Oc1ccccc1$ + nHCHO ->[H+, t°] (-@o{OH;}-CH2-)n + nH2O"),
    ("Poly(urea formaldehyde)", "puf", "nH2N-CO-NH2 + nHCHO ->[xt, t°] (-NH-CO-NH-CH2-)n + nH2O"),
    ("Cellulose triacetate", "to axetat to cellulose acetate", "[C6H7O2(OH)3]n + 3n(CH3CO)2O ->[H2SO4, t°] [C6H7O2(OCOCH3)3]n + 3nCH3COOH"),
    ("Cellulose trinitrate", "thuoc sung khong khoi", "[C6H7O2(OH)3]n + 3nHNO3 ->[H2SO4, t°] [C6H7O2(ONO2)3]n + 3nH2O"),
];
/// Gốc R của các amino acid, theo tên viết tắt.
const AMIN: &[(&str, &str)] = &[("gly", ""), ("ala", "CH3"), ("val", "CH(CH3)2"), ("leu", "CH2CH(CH3)2"), ("ile", "CH(CH3)C2H5"), ("ser", "CH2OH"), ("thr", "CH(OH)CH3"), ("cys", "CH2SH"), ("met", "[CH2]2SCH3"), ("phe", "CH2C6H5"), ("tyr", "CH2C6H4OH"), ("asp", "CH2COOH"), ("glu", "[CH2]2COOH"), ("asn", "CH2CONH2"), ("gln", "[CH2]2CONH2"), ("lys", "[CH2]4NH2")];

fn trong_bang(s: &str, b: &'static [(&'static str, &'static str, &'static str)]) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let q = huuco::gon(&crate::chu::compose(s)); if q.is_empty() { return None; } if let Some(c) = b.iter().find(|c| huuco::gon(c.0) == q) { return Some(c); }
    b.iter().find(|c| { let w: Vec<&str> = c.1.split(' ').filter(|w| !w.is_empty()).collect(); (0..w.len()).any(|i| (i + 1..=w.len()).any(|j| huuco::gon(&w[i..j].join("")) == q && !["to", "tinh", "bot", "mach", "vong", "duong", "nhua", "thuoc", "thuy", "huu", "co"].contains(&q.as_str()))) })
        .or_else(|| crate::chu::compose(s).to_lowercase().strip_prefix("tơ ").map(String::from).or_else(|| s.strip_prefix("to ").map(String::from)).and_then(|r| trong_bang(&r, b)))
}
/// Đọc chuỗi peptide như Gly-Ala-Val.
fn peptide(s: &str) -> Option<String> {
    let v: Vec<&str> = s.trim().split('-').map(|q| q.trim()).collect(); if v.len() < 2 || v.len() > 8 { return None; } let r: Vec<&str> = v.iter().map(|q| AMIN.iter().find(|a| a.0 == q.to_lowercase()).map(|a| a.1)).collect::<Option<_>>()?;
    Some(format!("H2N-{}-COOH", r.iter().map(|r| if r.is_empty() { "CH2".to_string() } else { format!("CH{{;{r}}}") }).collect::<Vec<_>>().join("-CO-NH-")))
}
/// Nhóm chất của một mục trong `CHAT`, theo thứ tự `LOP`.
pub fn lop(i: usize) -> usize { let c = &CHAT[i]; if ["Glucose mạch hở", "Fructose mạch hở"].contains(&c.0) { return 4; } huuco::lop(c.2) }
/// Các chất của một nhóm: tên trên bảng chọn.
pub fn cua_lop(l: usize) -> Vec<&'static str> { let mut v: Vec<&'static str> = (0..CHAT.len()).filter(|&i| lop(i) == l).map(|i| CHAT[i].0).collect(); if l == 3 { v.extend(BEO.iter().map(|c| c.0)); } if l == 4 { v.extend(DUONG.iter().map(|c| c.0)); } v }

/// Vẽ một chất, góc trên trái ở gốc tọa độ.
pub fn ve(s: &str, c: Cach, pen: Pen) -> Result<Vec<Seg>, String> {
    let but = Pen { base: pen.base.min(6.0), ..pen }; let t = s.trim();
    if let Some(r) = phuc::doc(t) { return phuc::ve(&r?, but); } if let Some(q) = trong_bang(t, DUONG) { return Ok(don(haworth(q.2, c.kieu == Kieu::Du, but))); }
    if let Some(q) = trong_bang(t, BEO) { return Ok(don(chat_beo(q.2, but))); } if let Some(q) = trong_bang(t, POLYMER) { return Ok(don(dong(q.2, c, but))); } if let Some(q) = peptide(t) { return Ok(don(dong(&q, c, but))); }
    huuco::ve(t, c.kieu, c.vong, pen)
}
/// Tên trong bảng của chất vừa nhập; None nếu nhập bằng SMILES hay công thức.
pub fn ten(s: &str) -> Option<&'static str> { [DUONG, BEO, POLYMER].iter().find_map(|b| trong_bang(s, b)).map(|q| q.0).or_else(|| huuco::tim(s).and_then(|m| CHAT.iter().find(|c| c.2 == m)).map(|c| c.0)) }
/// Chất vừa nhập là polymer.
/// Tên bấm bằng bộ gõ tiếng Việt mà còn nguyên phím dấu: `tow capron`, `ruwowuj etylic`, `to7 capron`.
pub fn bo_phim(s: &str) -> String {
    s.to_lowercase().split_whitespace().map(|w| { let mut q = w.replace("aa", "a").replace("ee", "e").replace("oo", "o").replace("dd", "d").replace('w', ""); if w.starts_with(|c: char| c.is_alphabetic()) && !w.contains('-') { q.retain(|c| !c.is_ascii_digit()); } if q.len() > 2 && q.ends_with(['s', 'f', 'r', 'x', 'j']) { q.pop(); } q }).collect::<Vec<_>>().join(" ")
}
pub fn la_polymer(s: &str) -> bool { trong_bang(s, POLYMER).is_some() }
/// Nhóm trong `LOP` của chất vừa nhập.
pub fn lop_cua(s: &str) -> usize { let t = ten(s); if let Some(l) = t.and_then(|t| (0..LOP.len()).find(|l| cua_lop(*l).contains(&t))) { return l; } if peptide(s).is_some() { 5 } else { huuco::lop(s) } }
/// Viết tên dưới hình, canh giữa.
pub fn kem_ten(mut v: Vec<Seg>, t: &str, pen: Pen) -> Vec<Seg> { if t.is_empty() || v.is_empty() { return v; } let r = khung(&v); let mut b = But::new(Pen { base: pen.base.min(4.0), ..pen }, true); b.chu([(r.x0 + r.x1) / 2.0, r.y1 + 40.0], 28.0, t, 0.8); v.extend(b.out); don(v) }

// ---- dòng công thức ----
const CAO: f32 = 34.0; const NOI: f32 = 30.0; const VONG: f32 = 42.0;
fn chu(t: &str) -> Vec<(char, f32, f32)> {
    let c: Vec<char> = t.chars().collect(); let mut v = vec![]; let mut sau = false;
    for (i, &q) in c.iter().enumerate() { if q == ' ' { v.push((' ', 1.0, 0.0)); sau = false; continue; } if q.is_ascii_digit() && sau { v.push((q, 0.62, 0.22)); continue; } if (q == '+' || q == '−') && sau && i + 1 == c.len() { v.push((q, 0.6, -0.5)); continue; } if q == 'n' && matches!(c.get(i.wrapping_sub(1)), Some(']' | ')')) { v.push((q, 0.62, 0.22)); continue; } v.push((q, 1.0, 0.0)); sau = q.is_alphabetic() && q != 'n' || matches!(q, ')' | ']'); }
    v
}
fn viet_chu(b: &mut But, t: &[(char, f32, f32)], x: f32, y: f32) -> f32 { let m = 0.85f32.min(CAO * 0.082 / b.pen.base); let (l, w) = viet(t, CAO); for l in l { let l: Vec<P> = l.iter().map(|q| [q[0] + x, q[1] + y - CAO / 2.0]).collect(); b.chu_1(&l, m); } w }
/// Tâm của nguyên tử mang nhánh: chữ C đầu tiên, không có thì chữ đầu.
fn neo(t: &[(char, f32, f32)]) -> f32 { let i = t.iter().position(|q| q.0 == 'C' && q.1 == 1.0).unwrap_or(0); (viet(&t[..i], CAO).1 + viet(&t[..=i], CAO).1) / 2.0 }
fn ke(b: &mut But, p: P, q: P, o: u8) { let l = crate::geo::dist(p, q).max(1e-3); let n = [-(q[1] - p[1]) / l * 4.5, (q[0] - p[0]) / l * 4.5]; if o == 2 { for s in [-1.0, 1.0] { b.net(&[[p[0] + n[0] * s, p[1] + n[1] * s], [q[0] + n[0] * s, q[1] + n[1] * s]], 0.9, 0); } } else { b.net(&[p, q], 1.0, 0); } }
/// Viết một mạch trên dòng y = 0 bắt đầu từ `x`; trả về mép phải của mạch và mép phải kể cả nhánh.
fn mach(b: &mut But, s: &str, mut x: f32) -> (f32, f32) {
    let c: Vec<char> = s.chars().collect(); let mut i = 0; let mut mep = [f32::MIN; 2]; let mut o = 0u8; let mut dau = true; let mut sau_vong = false;
    while i < c.len() || o > 0 {
        if i < c.len() && matches!(c[i], '-' | '=') { o = if c[i] == '=' { 2 } else { 1 }; i += 1; if i < c.len() { continue; } }
        if i >= c.len() { let x0 = x + if dau || sau_vong { 0.0 } else { 5.0 }; ke(b, [x0, 0.0], [x0 + NOI, 0.0], o); x = x0 + NOI; break; }
        let j = i; while i < c.len() && !matches!(c[i], '-' | '=' | '{') { i += 1; } let t: String = c[j..i].iter().collect(); let mut nh = [String::new(), String::new()]; if i < c.len() && c[i] == '{' { let k = i + 1; while i < c.len() && c[i] != '}' { i += 1; } let q: String = c[k..i].iter().collect(); i += 1; if let Some((u, d)) = q.split_once(';') { nh = [u.into(), d.into()]; } }
        let vong = t.starts_with('@'); let tc = chu(&t); let (w, m, vao) = if vong { if t == "@o" { (VONG * 3f32.sqrt(), VONG * 3f32.sqrt() / 2.0, 0.0) } else { (VONG * 2.0, VONG, 0.0) } } else { (viet(&tc, CAO).1, neo(&tc), 5.0) };
        let nhc: Vec<_> = nh.iter().map(|q| { let t = chu(q); let a = if q.is_empty() { 0.0 } else { viet(&t[..1], CAO).1 / 2.0 }; let w = viet(&t, CAO).1; (t, a, w) }).collect();
        // nhánh dài thì đẩy nhánh kế ra xa
        let mut noi = NOI; if o > 0 || !dau { for k in 0..2 { if !nh[k].is_empty() { noi = noi.max(mep[k] + 14.0 - (x + 5.0 + vao + m - nhc[k].1)); } } }
        if o > 0 { let x0 = x + if dau || sau_vong { 0.0 } else { 5.0 }; ke(b, [x0, 0.0], [x0 + noi, 0.0], o); x = x0 + noi + vao; }
        if vong { let cy = if t == "@o" { VONG / 2.0 } else { 0.0 }; let g0 = if t == "@o" { -90.0f32 } else { 0.0 }; let v: Vec<P> = (0..=6).map(|k| { let a = (g0 + 60.0 * k as f32).to_radians(); [x + m + VONG * a.cos(), cy + VONG * a.sin()] }).collect(); b.net(&v, 1.0, 0); b.net(&cung(x + m, cy, VONG * 0.58, VONG * 0.58, -90.0, 270.0), 0.9, 0); if t == "@o" && !nh[0].is_empty() { let y = cy - VONG; ke(b, [x + m, y], [x + m, y - 22.0], 1); viet_chu(b, &nhc[0].0, x + m - nhc[0].1, y - 27.0 - CAO / 2.0); } }
        else { viet_chu(b, &tc, x, 0.0); for (k, sg) in [(0, -1.0f32), (1, 1.0)] { if nh[k].is_empty() { continue; } let y = sg * (CAO / 2.0 + 7.0); ke(b, [x + m, y], [x + m, y + sg * 24.0], 1); viet_chu(b, &nhc[k].0, x + m - nhc[k].1, y + sg * (30.0 + CAO / 2.0)); mep[k] = x + m - nhc[k].1 + nhc[k].2; } }
        x += w; o = 0; dau = false; sau_vong = vong;
    }
    (x, x.max(mep[0]).max(mep[1]))
}
fn ngoac(b: &mut But, x: f32, h: f32, phai: bool) { let s = if phai { 1.0 } else { -1.0 }; let v: Vec<P> = (0..=14).map(|k| { let t = -1.0 + k as f32 / 7.0; [x + s * (8.0 - 14.0 * t * t), h * t] }).collect(); b.net(&v, 1.0, 0); }
/// Một mục của dòng: nét vẽ từ x = 0, bề rộng.
fn muc(t: &str, c: Cach, pen: Pen) -> (Vec<Seg>, f32, bool) {
    let mut b = But::new(pen, true);
    if t == "+" { let w = viet_chu(&mut b, &[('+', 1.0, 0.0)], 0.0, 0.0); return (b.out, w, false); }
    if let Some(d) = t.strip_prefix("->[").and_then(|q| q.strip_suffix(']')) { let v: Vec<(char, f32, f32)> = chu(d).into_iter().map(|q| (q.0, q.1 * 0.72, q.2 * 0.72)).collect(); let w = viet(&v, CAO).1; let l = (w + 34.0).max(90.0); let _ = b.lenh(&format!("A 0 0 {l} 0"), Tf::ID, 0.0, 0); let m = 0.75f32.min(CAO * 0.06 / b.pen.base); for q in viet(&v, CAO).0 { let q: Vec<P> = q.iter().map(|p| [p[0] + (l - w) / 2.0 - 4.0, p[1] - CAO - 12.0]).collect(); b.chu_1(&q, m); } return (b.out, l, true); }
    if let Some(k) = t.find('$') { let ngo = t.starts_with('('); let w0 = if ngo { 10.0 } else { viet_chu(&mut b, &chu(&t[..k]), 0.0, 0.0) + 8.0 }; let e = t.rfind('$').unwrap(); let mut g = huuco::ve(&t[k + 1..e], Kieu::Gon, c.vong, pen).unwrap_or_default(); let r = khung(&g); let h = (r.y0 + r.y1) / 2.0; for q in &mut g { for p in [&mut q.a, &mut q.b] { p[0] += w0; p[1] -= h; } } b.out.extend(g); let mut x = w0 + r.x1;
        if ngo { let cao = (r.y1 - r.y0) / 2.0 + 8.0; ngoac(&mut b, 24.0, cao, false); ngoac(&mut b, x - 14.0, cao, true); x += viet_chu(&mut b, &[('n', 0.7, 0.0)], x + 2.0, cao - 6.0) + 4.0; } return (b.out, x, false); }
    if t.starts_with("(-") && t.ends_with(")n") { let (x, m) = mach(&mut b, &t[1..t.len() - 2], 0.0); ngoac(&mut b, NOI / 2.0 - 2.0, 30.0, false); ngoac(&mut b, x - NOI / 2.0 + 2.0, 30.0, true); let w = viet_chu(&mut b, &[('n', 0.7, 0.0)], x + 3.0, 26.0); return (b.out, (x + 3.0 + w).max(m), false); }
    let (_, m) = mach(&mut b, t, 0.0); (b.out, m, false)
}
/// Cắt dòng thành các mục; dấu cách trong [ ] của điều kiện không tính.
fn cat(s: &str) -> Vec<String> { let mut v = vec![String::new()]; let mut k = 0; for c in s.chars() { match c { '[' => k += 1, ']' => k -= 1, _ => {} } if c == ' ' && k == 0 { v.push(String::new()); } else { v.last_mut().unwrap().push(c); } } v }
fn dong(s: &str, c: Cach, pen: Pen) -> Vec<Seg> {
    let v = cat(s); let k = v.iter().position(|t| t.starts_with("->[")); let v: Vec<String> = match k { Some(k) if !c.pt => vec![v[k + 1].clone()], _ => v }; let m: Vec<_> = v.iter().map(|t| muc(t, c, pen)).collect();
    let rong = m.iter().map(|q| q.1 + 22.0).sum::<f32>(); let mut out: Vec<Vec<Seg>> = vec![vec![]]; let mut x = 0.0;
    // dài quá thì xuống dòng ở mũi tên
    for (g, w, ten) in m { if ten && rong > 1900.0 { out.push(vec![]); x = 60.0; } out.last_mut().unwrap().extend(g.into_iter().map(|mut q| { q.a[0] += x; q.b[0] += x; q })); x += w + 22.0; }
    let mut y = 0.0; let mut ra = vec![]; for g in out { let r = khung(&g); let d = y - r.y0; ra.extend(g.into_iter().map(|mut q| { q.a[1] += d; q.b[1] += d; q })); y += r.y1 - r.y0 + 34.0; } ra
}
fn chat_beo(r: &str, pen: Pen) -> Vec<Seg> { let mut b = But::new(pen, true); let m = neo(&chu("CH2")); for (k, t) in ["CH2", "CH", "CH2"].iter().enumerate() { let y = 72.0 * k as f32; let mut q = But::new(pen, true); let w = viet_chu(&mut q, &chu(t), 0.0, 0.0); ke(&mut q, [w + 5.0, 0.0], [105.0, 0.0], 1); viet_chu(&mut q, &chu(&format!("OOC−{r}")), 110.0, 0.0); if k < 2 { ke(&mut q, [m, CAO / 2.0 + 7.0], [m, 72.0 - CAO / 2.0 - 7.0], 1); } b.out.extend(q.out.into_iter().map(|mut g| { g.a[1] += y; g.b[1] += y; g })); } b.out }
fn don(mut s: Vec<Seg>) -> Vec<Seg> { let r = khung(&s); for g in &mut s { for p in [&mut g.a, &mut g.b] { p[0] -= r.x0; p[1] -= r.y0; } } s }

// ---- vòng Haworth ----
const P6: [P; 6] = [[104.0, 0.0], [56.0, 52.0], [-56.0, 52.0], [-104.0, 0.0], [-56.0, -52.0], [56.0, -52.0]];
/// Vòng 5 cạnh: C2, C3, C4, C5, O.
const P5: [P; 5] = [[108.0, -10.0], [52.0, 52.0], [-52.0, 52.0], [-108.0, -10.0], [0.0, -62.0]];
const CAN: f32 = 44.0;
fn haworth(s: &str, du: bool, pen: Pen) -> Vec<Seg> {
    let mut b = But::new(pen, true); let ds: Vec<Vec<&str>> = s.split(" | ").map(|q| q.split(' ').collect()).collect(); let mut tam = [0.0f32, 0.0]; let mut truoc: Option<(P, bool)> = None; let mut ch2: P = [0.0; 2];
    for (k, v) in ds.iter().enumerate() {
        let nam = v[0] != "p";
        if k > 0 { let tr = if v.iter().any(|t| t.ends_with(":!")) { [ch2[0] - 104.0, ch2[1] - 2.0 * CAN - 62.0] } else { [tam[0] + 208.0 + if nam { 108.0 } else { 104.0 }, 0.0] }; tam = tr; }
        // số C: vòng 6 cạnh từ 1, vòng 5 cạnh từ 2; số 6 là O trong vòng
        let g = |i: usize| -> P { let p = if nam { P5[i - 2] } else { P6[i - 1] }; let p = if du { [p[0], p[1] * 1.45] } else { p }; let p = if v[0] == "r" { [-p[0], p[1]] } else { p }; [p[0] + tam[0], p[1] + tam[1]] };
        let o = g(6); let cs: Vec<usize> = if nam { vec![2, 3, 4, 5] } else { vec![1, 2, 3, 4, 5] };
        // cạnh phía trước đậm hơn; chừa chỗ cho chữ O
        for w in cs.windows(2) { let (p, q) = (g(w[0]), g(w[1])); let sau = p[1] < tam[1] - 20.0 || q[1] < tam[1] - 20.0; b.net(&[p, q], if sau { 1.0 } else { 1.7 }, 0); }
        for i in [cs[0], *cs.last().unwrap()] { let p = g(i); let l = crate::geo::dist(p, o); let t = 1.0 - 19.0 / l; b.net(&[p, [p[0] + (o[0] - p[0]) * t, p[1] + (o[1] - p[1]) * t]], 1.0, 0); } let oc = [('O', 0.85, -0.07)]; let w = viet(&oc, CAO).1; viet_chu(&mut b, &oc, o[0] - w / 2.0, o[1]);
        let mut co = vec![];
        for t in &v[1..] { let (vt, nh) = t.split_once(':').unwrap(); let i = (vt.as_bytes()[0] - b'0') as usize; let len = vt.ends_with('^'); let sg = if len { -1.0f32 } else { 1.0 }; let p = g(i); co.push((i, len)); let trong_vong = len && p[1] > tam[1] + 20.0; let e = [p[0], p[1] + sg * if trong_vong { 26.0 } else { CAN }];
            match nh {
                "~" => { if let Some((q, l0)) = truoc.take() { // cầu O nối từ vòng trước
                        let x = (q[0] + p[0]) / 2.0; let oc = [('O', 1.0, 0.0)]; let w = viet(&oc, CAO).1; if l0 { let y = p[1]; b.net(&[q, [q[0], q[1] - CAN], [x, q[1] - CAN], [x, y - 24.0]], 1.0, 0); b.net(&[[x, y + 24.0], [x, p[1] + CAN], e, p], 1.0, 0); viet_chu(&mut b, &oc, x - w / 2.0, y); } else { let y = e[1].max(q[1] + CAN); b.net(&[q, [q[0], y], [x - w / 2.0 - 5.0, y]], 1.0, 0); b.net(&[[x + w / 2.0 + 5.0, y], [p[0], y], p], 1.0, 0); viet_chu(&mut b, &oc, x - w / 2.0, y); }
                    } else { truoc = Some((p, len)); } }
                "<" => { b.net(&[p, e, [e[0] - 46.0, e[1]]], 1.0, 0); }
                ">" => { let oc = [('O', 1.0, 0.0)]; let w = viet(&oc, CAO).1; b.net(&[p, e, [e[0] + 26.0, e[1]]], 1.0, 0); viet_chu(&mut b, &oc, e[0] + 31.0, e[1]); b.net(&[[e[0] + 36.0 + w, e[1]], [e[0] + 66.0 + w, e[1]]], 1.0, 0); }
                "!" => { let oc = [('O', 1.0, 0.0)]; let w = viet(&oc, CAO).1; let y = ch2[1] - CAN - 34.0; b.net(&[p, [p[0], y - CAO / 2.0 - 6.0]], 1.0, 0); viet_chu(&mut b, &oc, p[0] - w / 2.0, y); b.net(&[[p[0], y + CAO / 2.0 + 6.0], [p[0], ch2[1] - CAO / 2.0 - 6.0]], 1.0, 0); }
                _ => { b.net(&[p, e], 1.0, 0); let y = e[1] + sg * (6.0 + CAO / 2.0);
                    // bên trái vòng 5 cạnh viết HOCH2 cho khỏi đè lên O
                    if nam && nh == "CH2OH" && p[0] < tam[0] { let t = chu("HOCH2"); viet_chu(&mut b, &t, p[0] - neo(&t), y); } else { let t = chu(nh); viet_chu(&mut b, &t, p[0] - viet(&t[..1], CAO).1 / 2.0, y); } if nh == "CH2" { ch2 = [p[0], y]; } }
            } }
        if du { for i in cs { for len in [true, false] { if !co.contains(&(i, len)) { let p = g(i); let sg = if len { -1.0f32 } else { 1.0 }; let y = p[1] + sg * 26.0; b.net(&[p, [p[0], y]], 0.8, 0); let t = [('H', 0.8, 0.0)]; let w = viet(&t, CAO).1; viet_chu(&mut b, &t, p[0] - w / 2.0, y + sg * (CAO * 0.5) + if len { 4.0 } else { 6.0 }); } } } }
    }
    b.out
}

#[cfg(test)]
mod thu {
    use super::*;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test]
    fn moi_chat_trong_bang_deu_ve_duoc() {
        let mut n = 0;
        for kieu in [Kieu::Khung, Kieu::Gon, Kieu::Du] { for pt in [false, true] { let c = Cach { kieu, vong: true, pt };
            for t in (0..LOP.len()).flat_map(cua_lop).chain(POLYMER.iter().map(|p| p.0)) { let v = ve(t, c, PEN).unwrap_or_else(|e| panic!("{t}: {e}")); assert!(!v.is_empty() && v.iter().all(|g| g.a[0].is_finite() && g.b[1].is_finite()), "{t}"); n += 1; }
        } }
        assert!(n > 1200, "{n}");
    }
    #[test]
    fn ten_con_phim_dau() { for (a, b) in [("tow capron", "Tơ capron"), ("to7 capron", "Tơ capron"), ("ruwowuj etylic", "rượu etylic"), ("tow nilon-6,6", "tơ nilon-6,6"), ("dduwowngf mias", "đường mía")] { assert!(ten(b).is_some(), "{b}"); assert_eq!(ten(&bo_phim(a)), ten(b), "{a}"); } }
    #[test]
    fn chuoi_la_thi_khong_sap() {
        for t in ["", "-", "Gly-", "Gly-Xyz", "[", "[]", "nylon", "C1CC", "((", "é", "[Cu", "Gly-Ala-Val-Gly-Ala-Val-Gly-Ala"] { let _ = ve(t, Cach { kieu: Kieu::Gon, vong: true, pt: true }, PEN); let _ = ten(t); let _ = lop_cua(t); }
    }
    #[test]
    fn moi_chat_nam_dung_mot_nhom() { for c in CHAT { assert_eq!((0..LOP.len()).filter(|&l| cua_lop(l).contains(&c.0)).count(), 1, "{}", c.0); } }
}
