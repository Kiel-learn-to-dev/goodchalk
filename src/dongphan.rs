//! Đồng phân cấu tạo và đồng phân hình học từ công thức phân tử, kèm tên theo IUPAC như sách giáo khoa.
//! Chỉ liệt kê các loại chất học ở THPT, mỗi loại một nhóm; không kể chất tạp chức (trừ amino acid) và đồng phân quang học.
use std::collections::{BTreeMap, HashSet};

/// Một đồng phân: tên (rỗng nếu chưa gọi được), chuỗi SMILES để vẽ.
#[derive(Clone, Debug, PartialEq)]
pub struct Dp { pub ten: String, pub smiles: String }
/// Một nhóm: tên loại chất, số đồng phân cấu tạo, các đồng phân (mỗi dạng cis, trans là một mục).
#[derive(Clone, Debug)]
pub struct Loai { pub ten: &'static str, pub cau_tao: usize, pub ds: Vec<Dp> }

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
enum E { C, N, O, F, Cl, Br, I }
impl E {
    fn hoa_tri(self) -> u8 { match self { E::C => 4, E::N => 3, E::O => 2, _ => 1 } }
    fn chu(self) -> &'static str { match self { E::C => "C", E::N => "N", E::O => "O", E::F => "F", E::Cl => "Cl", E::Br => "Br", E::I => "I" } }
    fn hal(self) -> bool { self >= E::F }
}
/// Phân tử: nguyên tử nặng, liên kết, nhiều nhất một vòng.
#[derive(Clone, Debug)]
struct G { el: Vec<E>, nb: Vec<Vec<(usize, u8)>>, vong: Vec<usize>, thom: bool }

impl G {
    fn h(&self, i: usize) -> u8 { self.el[i].hoa_tri() - self.dung(i) }
    fn dung(&self, i: usize) -> u8 { self.nb[i].iter().map(|b| b.1).sum::<u8>() + (self.thom && self.vong.contains(&i)) as u8 }
    fn them(&self, a: usize, e: E) -> G { let mut g = self.clone(); let n = g.el.len(); g.el.push(e); g.nb.push(vec![(a, 1)]); g.nb[a].push((n, 1)); g }
    fn bac(&self, a: usize, b: usize) -> u8 { self.nb[a].iter().find(|x| x.0 == b).map_or(0, |x| x.1) }
    fn tang(&self, a: usize, b: usize) -> G { let mut g = self.clone(); for (x, y) in [(a, b), (b, a)] { for q in &mut g.nb[x] { if q.0 == y { q.1 += 1; } } } g }
    fn trong(&self, i: usize) -> bool { self.vong.contains(&i) }
    /// Mã của nhánh bắt đầu từ `v`, không đi về `cha`.
    fn ma(&self, v: usize, cha: usize) -> String {
        let mut k: Vec<String> = self.nb[v].iter().filter(|b| b.0 != cha && !(self.trong(v) && self.trong(b.0))).map(|b| format!("{}{}", ["", "", "=", "#"][b.1 as usize], self.ma(b.0, v))).collect(); k.sort();
        // nhánh nối vào vòng thì ghi cả vòng
        let vong = if cha != usize::MAX && self.trong(v) { self.ma_vong(Some(v)) } else { String::new() };
        format!("{}{}{}", self.el[v].chu(), vong, k.iter().map(|s| format!("({s})")).collect::<String>())
    }
    /// Mã các nhánh quanh vòng; `tu` là nguyên tử bắt đầu nếu đã định sẵn.
    fn ma_vong(&self, tu: Option<usize>) -> String {
        let n = self.vong.len(); let m: Vec<String> = self.vong.iter().map(|&v| if Some(v) == tu { "*".into() } else { self.ma(v, usize::MAX) }).collect();
        let mut best: Option<String> = None; for s in 0..n { if let Some(t) = tu { if self.vong[s] != t { continue; } } for d in [1, n - 1] { let q = (0..n).map(|k| m[(s + k * d) % n].as_str()).collect::<Vec<_>>().join("."); if best.as_ref().is_none_or(|b| q < *b) { best = Some(q); } } }
        format!("<{}{}>", if self.thom { "a" } else { "" }, best.unwrap_or_default())
    }
    fn khoa(&self) -> String { if self.vong.is_empty() { (0..self.el.len()).map(|i| self.ma(i, usize::MAX)).min().unwrap() } else { self.ma_vong(None) } }
}

/// Đọc công thức phân tử như C4H10O. Không phải công thức phân tử hợp chất hữu cơ thì trả None.
pub fn cong_thuc(s: &str) -> Option<BTreeMap<String, usize>> {
    let c: Vec<char> = s.trim().chars().filter(|c| *c != ' ' && *c != '_').map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().position(|q| q == c).map_or(c, |i| (b'0' + i as u8) as char)).collect(); let mut m = BTreeMap::new(); let mut i = 0;
    while i < c.len() {
        let mut t = c[i].to_string(); i += 1; if (t == "C" && c.get(i) == Some(&'l')) || (t == "B" && c.get(i) == Some(&'r')) { t.push(c[i]); i += 1; }
        if !["C", "H", "O", "N", "F", "Cl", "Br", "I"].contains(&t.as_str()) { return None; } let mut d = String::new(); while i < c.len() && c[i].is_ascii_digit() { d.push(c[i]); i += 1; }
        let k: usize = if d.is_empty() { 1 } else { d.parse().ok()? }; if k == 0 || k > 200 || m.insert(t, k).is_some() { return None; }
    }
    // có C và có H, mỗi nguyên tố viết một lần
    if m.contains_key("C") && m.contains_key("H") { Some(m) } else { None }
}

const QUA: usize = 60_000;
/// Các đồng phân của công thức phân tử, chia theo loại chất.
pub fn tim(s: &str) -> Result<Vec<Loai>, String> {
    let m = cong_thuc(s).ok_or("Nhập công thức phân tử, ví dụ C4H10O")?; let g = |k: &str| m.get(k).copied().unwrap_or(0); let (c, h, o, n) = (g("C"), g("H"), g("O"), g("N")); let x = g("F") + g("Cl") + g("Br") + g("I");
    let max = 2 * c + 2 + n; if h + x > max || (max - h - x) % 2 == 1 { return Err(format!("Không có chất nào có công thức {}", s.trim())); } let k = (max - h - x) / 2;
    if c > 10 || c + o + n + x > 12 { return Err("Công thức lớn quá, chỉ liệt kê đến 10 nguyên tử C".into()); } if (x > 0 && (o > 0 || n > 0)) || n > 2 || (n > 0 && o > 0 && !(n == 1 && o == 2)) || o > 4 { return Err("Chưa liệt kê được đồng phân loại chất này".into()); }
    let con = |c: usize| { let mut v = vec![(E::C, c), (E::N, n), (E::O, o)]; for (e, t) in [(E::F, "F"), (E::Cl, "Cl"), (E::Br, "Br"), (E::I, "I")] { v.push((e, g(t))); } v }; let mut nhom: BTreeMap<usize, Vec<(Vec<Dp>, String, usize)>> = BTreeMap::new();
    let mut lam = |g0: G, du: usize, con: Vec<(E, usize)>| -> Result<(), String> {
        for g in no(khung(g0, &con, du)?, du)? { if let Some(l) = loai(&g, k) { let (t, main) = ten(&g, l).map_or((String::new(), vec![]), |t| t); let bac = bac_nhanh(&g); nhom.entry(l).or_default().push((hinh_hoc(&g, &t, &main), t, bac)); } } Ok(())
    };
    if k < 4 { lam(G { el: vec![E::C], nb: vec![vec![]], vong: vec![], thom: false }, k, con(c - 1))?; }
    if k >= 4 && c >= 6 { lam(vong(6, true), k - 4, con(c - 6))?; }
    if k == 1 && o + n + x == 0 { for r in 3..=c { lam(vong(r, false), 0, con(c - r))?; } }
    let ra: Vec<Loai> = nhom.into_iter().map(|(l, mut v)| { v.sort_by(|a, b| (a.2, a.1.len(), &a.1).cmp(&(b.2, b.1.len(), &b.1))); Loai { ten: LOAI[l], cau_tao: v.len(), ds: v.into_iter().flat_map(|q| q.0).collect() } }).collect();
    if ra.is_empty() { return Err("Chưa liệt kê được đồng phân loại chất này".into()); } Ok(ra)
}
fn vong(n: usize, thom: bool) -> G { G { el: vec![E::C; n], nb: (0..n).map(|i| vec![((i + n - 1) % n, 1), ((i + 1) % n, 1)]).collect(), vong: (0..n).collect(), thom } }
/// Gắn dần từng nguyên tử, mỗi bước bỏ các khung trùng nhau. `du` là số liên kết π còn phải thêm.
fn khung(g0: G, con: &[(E, usize)], du: usize) -> Result<Vec<G>, String> {
    let o = con.iter().find(|q| q.0 == E::O).map_or(0, |q| q.1); let gem = du > 0 && o >= 2; let tong: usize = con.iter().map(|q| q.1).sum(); let mut lop = vec![(g0, con.iter().map(|q| q.1).collect::<Vec<_>>())];
    for _ in 0..tong {
        let mut seen = HashSet::new(); let mut moi = vec![];
        for (g, r) in &lop { for (t, &(e, _)) in con.iter().enumerate() { if r[t] == 0 { continue; } for a in 0..g.el.len() {
            if g.h(a) == 0 { continue; } let f = g.el[a]; if f != E::C && (e != E::C || f.hal()) { continue; }
            if (e == E::O || e == E::N) && g.nb[a].iter().any(|b| matches!(g.el[b.0], E::O | E::N)) && !(gem && e == E::O && g.nb[a].iter().filter(|b| matches!(g.el[b.0], E::O | E::N)).count() == 1 && !g.trong(a)) { continue; }
            let q = g.them(a, e); let mut r = r.clone(); r[t] -= 1; if seen.insert(q.khoa()) { moi.push((q, r)); } if moi.len() > QUA { return Err("Nhiều đồng phân quá, không liệt kê hết được".into()); }
        } } }
        lop = moi;
    }
    Ok(lop.into_iter().map(|q| q.0).collect())
}
/// Thêm `du` liên kết π vào các liên kết ngoài vòng.
fn no(mut v: Vec<G>, du: usize) -> Result<Vec<G>, String> {
    for _ in 0..du { let mut seen = HashSet::new(); let mut moi = vec![]; for g in &v { for a in 0..g.el.len() { for &(b, o) in &g.nb[a] { if b < a || o > 2 || g.h(a) == 0 || g.h(b) == 0 || (g.trong(a) && g.trong(b)) || g.el[a] == E::N || g.el[b] == E::N { continue; } let q = g.tang(a, b); if seen.insert(q.khoa()) { moi.push(q); } if moi.len() > QUA { return Err("Nhiều đồng phân quá, không liệt kê hết được".into()); } } } } v = moi; }
    Ok(v)
}

const LOAI: &[&str] = &["Alkane", "Alkene", "Alkyne", "Alkadiene", "Cycloalkane", "Arene", "Hydrocarbon thơm", "Dẫn xuất halogen", "Alcohol", "Alcohol không no", "Alcohol thơm", "Phenol", "Ether", "Ether thơm", "Aldehyde", "Ketone", "Carboxylic acid", "Ester", "Amine bậc một", "Amine bậc hai", "Amine bậc ba", "Diamine", "Amino acid"];
fn ma(t: &str) -> Option<usize> { LOAI.iter().position(|q| *q == t) }
/// Số nhóm chức và liên kết bội của phân tử; None nếu có kiểu nối không bền hoặc ngoài chương trình.
#[derive(Default, Debug)]
struct Dem { doi: usize, ba: usize, ancol: Vec<usize>, phenol: usize, ete: usize, andehit: Vec<usize>, xeton: Vec<usize>, axit: Vec<usize>, este: Vec<usize>, amin: Vec<usize>, hal: usize }
fn dem(g: &G) -> Option<Dem> {
    let mut d = Dem::default(); let boi = |c: usize| g.nb[c].iter().any(|b| b.1 > 1); let cacbonyl = |c: usize| g.nb[c].iter().any(|b| b.1 == 2 && g.el[b.0] == E::O);
    for i in 0..g.el.len() { match g.el[i] {
        E::C => {
            for b in &g.nb[i] { if b.0 > i && g.el[b.0] == E::C { match b.1 { 2 => d.doi += 1, 3 => d.ba += 1, _ => {} } } }
            let di = |c: usize| g.nb[c].iter().filter(|b| matches!(g.el[b.0], E::O | E::N)).count(); if di(i) > 1 && !cacbonyl(i) { return None; }
            if cacbonyl(i) { let r: Vec<_> = g.nb[i].iter().filter(|b| b.1 == 1).collect(); if g.nb[i].iter().filter(|b| b.1 == 2).count() != 1 { return None; } let oo: Vec<usize> = r.iter().filter(|b| g.el[b.0] == E::O).map(|b| b.0).collect(); if r.iter().any(|b| g.el[b.0] == E::N || g.el[b.0].hal()) || oo.len() > 1 { return None; }
                if let Some(&q) = oo.first() { if g.h(q) == 1 { d.axit.push(i); } else { d.este.push(i); } } else if g.h(i) > 0 { d.andehit.push(i); } else { d.xeton.push(i); } }
        }
        E::O => { if g.nb[i][0].1 == 2 { continue; } let c: Vec<usize> = g.nb[i].iter().map(|b| b.0).collect(); let cb = c.iter().filter(|c| cacbonyl(**c)).count(); if cb > 1 { return None; } if cb == 1 { continue; }
            if c.len() == 1 { if g.trong(c[0]) && g.thom { d.phenol += 1; } else if boi(c[0]) { return None; } else { d.ancol.push(c[0]); } } else { if c.iter().any(|c| boi(*c)) { return None; } d.ete += 1; } }
        E::N => { if g.nb[i].iter().any(|b| boi(b.0)) { return None; } d.amin.push(i); }
        _ => { d.hal += 1; }
    } }
    Some(d)
}
fn loai(g: &G, k: usize) -> Option<usize> {
    let d = dem(g)?; let co = |e: E| g.el.contains(&e); let boi = d.doi + d.ba; let cb = d.andehit.len() + d.xeton.len() + d.axit.len() + d.este.len();
    if boi > 1 && !(d.doi == 2 && d.ba == 0 && !g.thom && g.el.iter().all(|e| *e == E::C)) { return None; }
    if !co(E::O) && !co(E::N) { if d.hal > 0 { return if boi <= 1 && d.ba == 0 && !(g.thom && boi > 0) { ma("Dẫn xuất halogen") } else { None }; } return ma(if g.thom { if boi == 0 { "Arene" } else { "Hydrocarbon thơm" } } else if !g.vong.is_empty() { "Cycloalkane" } else { match (d.doi, d.ba) { (0, 0) => "Alkane", (1, 0) => "Alkene", (0, 1) => "Alkyne", _ => "Alkadiene" } }); }
    if co(E::N) && !co(E::O) { if boi > 0 { return None; } if d.amin.len() == 2 { return if d.amin.iter().all(|n| g.nb[*n].len() == 1) { ma("Diamine") } else { None }; } return ma(["", "Amine bậc một", "Amine bậc hai", "Amine bậc ba"][g.nb[d.amin[0]].len()]); }
    if co(E::N) { return if d.axit.len() == 1 && d.amin.len() == 1 && g.nb[d.amin[0]].len() == 1 && boi == 0 { ma("Amino acid") } else { None }; }
    let oh = d.ancol.len(); let no = g.el.iter().filter(|e| **e == E::O).count();
    // cùng một loại nhóm chức
    let tron = [oh, d.phenol, d.ete, d.andehit.len(), d.xeton.len(), 2 * d.axit.len(), 2 * d.este.len()]; if tron.iter().filter(|q| **q > 0).count() != 1 || tron.iter().sum::<usize>() != no { return None; } let _ = k;
    if oh > 0 { return if g.thom { if oh == 1 && boi == 0 { ma("Alcohol thơm") } else { None } } else if boi == 0 { ma("Alcohol") } else if oh == 1 { ma("Alcohol không no") } else { None }; }
    if d.phenol > 0 { return if boi == 0 { ma("Phenol") } else { None }; } if d.ete > 0 { return if d.ete == 1 && boi == 0 { ma(if g.thom { "Ether thơm" } else { "Ether" }) } else { None }; }
    if cb > 1 && boi > 0 { return None; } if d.ba > 0 { return None; } ma(if !d.andehit.is_empty() { "Aldehyde" } else if !d.xeton.is_empty() { "Ketone" } else if !d.axit.is_empty() { "Carboxylic acid" } else { "Ester" })
}
/// Số chỗ phân nhánh, để xếp mạch thẳng trước.
fn bac_nhanh(g: &G) -> usize { (0..g.el.len()).filter(|&i| g.el[i] == E::C && !g.trong(i)).map(|i| g.nb[i].iter().filter(|b| g.el[b.0] == E::C).count().saturating_sub(2)).sum::<usize>() }

// ---- gọi tên ----
const MACH: [&str; 11] = ["", "meth", "eth", "prop", "but", "pent", "hex", "hept", "oct", "non", "dec"];
const SO: [&str; 7] = ["", "", "di", "tri", "tetra", "penta", "hexa"];
/// Mọi đường đi qua các nguyên tử C ngoài vòng, theo cả hai chiều.
fn duong(g: &G, bo: &HashSet<usize>) -> Vec<Vec<usize>> {
    let ok = |i: usize| g.el[i] == E::C && !g.trong(i) && !bo.contains(&i); let mut ra = vec![];
    for s in (0..g.el.len()).filter(|i| ok(*i)) { let mut st = vec![vec![s]]; while let Some(v) = st.pop() { let l = *v.last().unwrap(); for b in &g.nb[l] { if ok(b.0) && !v.contains(&b.0) { let mut w = v.clone(); w.push(b.0); st.push(w); } } ra.push(v); } }
    ra
}
struct Nhanh { ten: String, goc: String, vi: usize }
fn noi(v: &[usize]) -> String { v.iter().map(|q| q.to_string()).collect::<Vec<_>>().join(",") }
/// Ghép các nhánh theo thứ tự chữ cái: "2,2-dimethyl", "3-ethyl-2-methyl". `so` là có ghi vị trí.
fn ghep(v: Vec<Nhanh>, so: bool) -> String {
    let mut m: BTreeMap<String, (String, Vec<usize>)> = BTreeMap::new(); for n in v { m.entry(n.goc).or_insert((n.ten, vec![])).1.push(n.vi); }
    m.into_values().map(|(t, mut p)| { p.sort_unstable(); let phuc = t.contains(|c: char| c.is_ascii_digit()); let t = if phuc { format!("({t})") } else { t }; let k = p.len(); let nhan = if k > 1 { if phuc { ["", "", "bis", "tris", "tetrakis"][k.min(4)] } else { SO[k.min(6)] } } else { "" }; if so { format!("{}-{nhan}{t}", noi(&p)) } else { format!("{nhan}{t}") } }).collect::<Vec<_>>().join("-")
}
fn nhanh(g: &G, a: usize, cha: usize, vi: usize) -> Option<Nhanh> {
    let t: String = match g.el[a] { E::F => "fluoro".into(), E::Cl => "chloro".into(), E::Br => "bromo".into(), E::I => "iodo".into(), E::N if g.nb[a].len() == 1 => "amino".into(), E::C => goc(g, a, cha)?, _ => return None };
    // xếp theo chữ cái: bỏ số, dấu và tiền tố sec-, tert-
    let k: String = t.trim_start_matches("sec-").trim_start_matches("tert-").chars().filter(|c| c.is_alphabetic()).collect(); Some(Nhanh { ten: t, goc: k, vi })
}
/// Tên gốc hydrocarbon nối với `cha` qua nguyên tử `a`.
fn goc(g: &G, a: usize, cha: usize) -> Option<String> {
    if g.trong(a) { if !g.thom { return None; } let (v, _) = danh_vong(g, a, &[])?; return Some(if v.is_empty() { "phenyl".into() } else { format!("{}phenyl", ghep(v, true)) }); }
    let bo = HashSet::from([cha]);
    let m = g.ma(a, cha); let quen = match m.as_str() { "C" => "methyl", "C(C)" => "ethyl", "C(C(C))" => "propyl", "C(C)(C)" => "isopropyl", "C(C(C(C)))" => "butyl", "C(C(C)(C))" => "isobutyl", "C(C(C))(C)" => "sec-butyl", "C(C)(C)(C)" => "tert-butyl", "C(=C)" => "vinyl", "C(C(=C))" => "allyl", _ => "" }; if !quen.is_empty() { return Some(quen.into()); }
    if g.nb[a].iter().any(|b| b.0 != cha && g.trong(b.0)) && g.nb[a].len() == 2 { let r = g.nb[a].iter().find(|b| b.0 != cha).unwrap().0; let p = goc(g, r, a)?; return Some(if p == "phenyl" { "benzyl".into() } else { format!("({p})methyl") }); }
    let (t, _) = mach(g, &bo, Chinh::Goc(a))?; Some(t)
}
/// Nhóm quyết định cách chọn và đánh số mạch chính.
enum Chinh<'a> { Khong, Goc(usize), Nhom(&'a [usize], &'a str) }
/// Gọi tên mạch hở: trả về tên và mạch chính. Nguyên tử trong `bo` không thuộc phần này.
fn mach(g: &G, bo: &HashSet<usize>, ch: Chinh) -> Option<(String, Vec<usize>)> {
    // chỉ xét phần liên thông với nhóm chính
    let tu: Option<usize> = match &ch { Chinh::Goc(a) => Some(*a), Chinh::Nhom(v, _) => v.first().copied(), Chinh::Khong => None };
    let boi = |v: &[usize]| -> (Vec<usize>, Vec<usize>) { let (mut d, mut b) = (vec![], vec![]); for i in 1..v.len() { match g.bac(v[i - 1], v[i]) { 2 => d.push(i), 3 => b.push(i), _ => {} } } (d, b) };
    let nh = |v: &[usize]| -> Vec<(usize, usize, usize)> { let mut r = vec![]; for (i, &c) in v.iter().enumerate() { for b in &g.nb[c] { if !v.contains(&b.0) && !bo.contains(&b.0) && !(g.el[b.0] == E::O) { if g.el[b.0] == E::N && matches!(&ch, Chinh::Nhom(_, t) if *t == "amine") { continue; } r.push((i + 1, b.0, c)); } } } r };
    let chinh = |v: &[usize]| -> Vec<usize> { match &ch { Chinh::Khong => vec![], Chinh::Goc(a) => v.iter().position(|q| q == a).map(|p| vec![p + 1]).unwrap_or_default(), Chinh::Nhom(n, _) => v.iter().enumerate().filter(|(_, c)| n.contains(c)).map(|q| q.0 + 1).collect() } };
    let mut best: Option<(_, Vec<usize>)> = None;
    for v in duong(g, bo) {
        if let Some(t) = tu { if !lien(g, bo, t, v[0]) { continue; } } let c = chinh(&v); if c.is_empty() && !matches!(ch, Chinh::Khong) { continue; } let (d, b) = boi(&v); let n = nh(&v); let mut vt: Vec<usize> = n.iter().map(|q| q.0).collect(); vt.sort_unstable(); let mut tatca: Vec<usize> = d.iter().chain(&b).copied().collect(); tatca.sort_unstable();
        // nhánh đứng trước trong bảng chữ cái nhận số nhỏ
        let mut ten: Vec<(String, usize)> = vec![]; for q in &n { let x = nhanh(g, q.1, q.2, q.0)?; ten.push((x.goc, x.vi)); } ten.sort();
        let key = (std::cmp::Reverse(c.len()), std::cmp::Reverse(d.len() + b.len()), std::cmp::Reverse(v.len()), std::cmp::Reverse(n.len()), c, tatca, vt, ten.iter().map(|q| q.1).collect::<Vec<_>>()); if best.as_ref().is_none_or(|b| key < b.0) { best = Some((key, v)); }
    }
    let v = best?.1; let (d, b) = boi(&v); let c = chinh(&v); let l = v.len(); if l > 10 { return None; } let hau = match &ch { Chinh::Khong => "", Chinh::Goc(_) => "yl", Chinh::Nhom(_, t) => t };
    let ns: Vec<Nhanh> = nh(&v).into_iter().map(|q| nhanh(g, q.1, q.2, q.0)).collect::<Option<_>>()?; let dau_mach = matches!(hau, "al" | "oic acid" | "oate");
    // một C, hoặc hai C mà chỉ có một nhánh và không có gì khác thì không cần ghi số
    let so = !(l == 1 || (l == 2 && ns.len() + (!dau_mach && !hau.is_empty()) as usize <= 1) || (l == 2 && dau_mach && c.len() == 1)); let mut t = ghep(ns, so);
    let goc = match (l, hau) { (1, "oic acid") if c.len() == 1 => { t += "formic acid"; return Some((t, v)); } (2, "oic acid") if c.len() == 1 => { t += "acetic acid"; return Some((t, v)); } (1, "oate") => { t += "formate"; return Some((t, v)); } (2, "oate") if c.len() == 1 => { t += "acetate"; return Some((t, v)); } _ => MACH[l] };
    let boc = |t: &str, v: &[usize]| if l == 2 || (l == 3 && hau.is_empty() && v.len() == 1 && !so) { t.to_string() } else { format!("-{}-{t}", noi(v)) };
    let mach_ngan = l == 3 && hau.is_empty() && t.is_empty(); // propene, propyne không cần số
    let mut p = format!("{t}{goc}"); if d.len() > 1 { p += "a"; }
    if !d.is_empty() { p += &if mach_ngan && d.len() == 1 { "ene".into() } else { boc(["", "ene", "diene", "triene"][d.len().min(3)], &d) }; } if !b.is_empty() { if d.len() == 1 { p.pop(); } p += &if mach_ngan && b.len() == 1 { "yne".into() } else { boc("yne", &b) }; } if d.is_empty() && b.is_empty() { p += "ane"; }
    if hau.is_empty() { return Some((p, v)); }
    let k = c.len(); let nhieu = SO[k.min(6)]; if !hau.starts_with(['a', 'e', 'i', 'o', 'u', 'y']) || k == 1 { p.pop(); } if dau_mach { return Some((format!("{p}{nhieu}{hau}"), v)); }
    if hau == "yl" && c[0] == 1 && d.is_empty() && b.is_empty() { p.truncate(p.len() - 2); return Some((p + "yl", v)); }
    Some((if l == 1 || (l == 2 && k == 1 && so_mot(g, &v, bo, hau)) { format!("{p}{hau}") } else { format!("{p}-{}-{nhieu}{hau}", noi(&c)) }, v))
}
/// Mạch hai C chỉ mang nhóm chính thì bỏ số: ethanol, ethanamine.
fn so_mot(g: &G, v: &[usize], bo: &HashSet<usize>, hau: &str) -> bool { v.iter().all(|c| g.nb[*c].iter().all(|b| v.contains(&b.0) || bo.contains(&b.0) || g.el[b.0] == E::O || (g.el[b.0] == E::N && hau == "amine"))) }
fn lien(g: &G, bo: &HashSet<usize>, a: usize, b: usize) -> bool { let mut seen = HashSet::from([a]); let mut st = vec![a]; while let Some(x) = st.pop() { if x == b { return true; } for y in &g.nb[x] { if !bo.contains(&y.0) && g.el[y.0] == E::C && !g.trong(y.0) && seen.insert(y.0) { st.push(y.0); } } } false }
/// Đánh số vòng từ `a` (số 1), trả về các nhánh và vị trí nhóm chính cùng loại trong `cung`.
fn danh_vong(g: &G, a: usize, cung: &[usize]) -> Option<(Vec<Nhanh>, Vec<usize>)> {
    let n = g.vong.len(); let s = g.vong.iter().position(|q| *q == a)?; let mut best: Option<((Vec<usize>, Vec<usize>, Vec<(String, usize)>), Vec<Nhanh>)> = None;
    for d in [1, n - 1] { let mut ns = vec![]; let mut c = vec![]; for k in 0..n { let v = g.vong[(s + k * d) % n]; if cung.contains(&v) { c.push(k + 1); continue; } if k == 0 && cung.is_empty() { continue; } for b in g.nb[v].iter().filter(|b| !g.trong(b.0)) { ns.push(nhanh(g, b.0, v, k + 1)?); } } let mut p: Vec<usize> = ns.iter().map(|q| q.vi).collect(); p.sort_unstable(); let mut t: Vec<(String, usize)> = ns.iter().map(|q| (q.goc.clone(), q.vi)).collect(); t.sort(); let key = (c, p, t); if best.as_ref().is_none_or(|b| key < b.0) { best = Some((key, ns)); } }
    let (k, ns) = best?; Some((ns, k.0))
}
/// Vòng là mạch chính, không có nhóm chức: benzene, cycloalkane.
fn ten_vong(g: &G, ten: &str) -> Option<String> {
    let mut best: Option<((Vec<usize>, Vec<(String, usize)>), Vec<Nhanh>)> = None; let n = g.vong.len();
    for s in 0..n { for d in [1, n - 1] { let mut ns = vec![]; for k in 0..n { let v = g.vong[(s + k * d) % n]; for b in g.nb[v].iter().filter(|b| !g.trong(b.0)) { ns.push(nhanh(g, b.0, v, k + 1)?); } } let mut p: Vec<usize> = ns.iter().map(|q| q.vi).collect(); p.sort_unstable(); let mut t: Vec<(String, usize)> = ns.iter().map(|q| (q.goc.clone(), q.vi)).collect(); t.sort(); if best.as_ref().is_none_or(|b| (&p, &t) < (&b.0.0, &b.0.1)) { best = Some(((p, t), ns)); } } }
    let ns = best?.1; let so = ns.len() > 1; Some(format!("{}{ten}", ghep(ns, so)))
}
/// Vòng benzene mang nhóm chính: phenol, aniline, benzoic acid, benzaldehyde.
fn ten_thom(g: &G, chinh: &[usize], ten: &str, nhieu: &str) -> Option<String> {
    let mut best: Option<((Vec<usize>, Vec<usize>), String)> = None; for &a in chinh { let (ns, c) = danh_vong(g, a, chinh)?; let mut p: Vec<usize> = ns.iter().map(|q| q.vi).collect(); p.sort_unstable(); let t = if c.len() == 1 { format!("{}{ten}", ghep(ns, true)) } else { format!("{}benzene-{}-{}{nhieu}", ghep(ns, true), noi(&c), SO[c.len().min(6)]) }; let key = (c, p); if best.as_ref().is_none_or(|b| (&key, &t) < (&b.0, &b.1)) { best = Some((key, t)); } } best.map(|b| b.1)
}
fn ten(g: &G, l: usize) -> Option<(String, Vec<usize>)> {
    let d = dem(g)?; let khong = HashSet::new(); let vg = |t: Option<String>| t.map(|t| (t, vec![]));
    match LOAI[l] {
        "Alkane" | "Alkene" | "Alkyne" | "Alkadiene" => mach(g, &khong, Chinh::Khong),
        "Dẫn xuất halogen" if !g.thom => mach(g, &khong, Chinh::Khong),
        "Cycloalkane" => vg(ten_vong(g, &format!("cyclo{}ane", MACH[g.vong.len()]))),
        "Arene" | "Hydrocarbon thơm" | "Dẫn xuất halogen" => { let t = ten_vong(g, "benzene")?; vg(Some(match t.as_str() { "methylbenzene" => "toluene".into(), "vinylbenzene" => "styrene".into(), _ => t })) }
        "Alcohol" | "Alcohol không no" | "Alcohol thơm" => mach(g, &khong, Chinh::Nhom(&d.ancol, "ol")),
        "Phenol" => { let c: Vec<usize> = g.vong.iter().copied().filter(|v| g.nb[*v].iter().any(|b| g.el[b.0] == E::O)).collect(); vg(ten_thom(g, &c, "phenol", "ol")) }
        "Ether" | "Ether thơm" => { let o = g.el.iter().position(|e| *e == E::O)?; let mut v: Vec<String> = g.nb[o].iter().map(|b| goc(g, b.0, o)).collect::<Option<_>>()?; v.sort_by_key(|t| t.trim_start_matches("sec-").trim_start_matches("tert-").chars().filter(|c| c.is_alphabetic()).collect::<String>()); let bao = |t: &str| if t.contains(|c: char| c.is_ascii_digit()) { format!("({t})") } else { t.to_string() }; vg(Some(if v[0] == v[1] { let b = bao(&v[0]); format!("{}{b} ether", if b.starts_with('(') { "bis" } else { "di" }) } else { format!("{} {} ether", v[0], v[1]) })) }
        "Aldehyde" | "Carboxylic acid" | "Ester" | "Amino acid" => {
            let (c, duoi, thom, hai) = match LOAI[l] { "Aldehyde" => (&d.andehit, "al", "benzaldehyde", "carbaldehyde"), "Ester" => (&d.este, "oate", "benzoate", ""), _ => (&d.axit, "oic acid", "benzoic acid", "carboxylic acid") }; let mut bo = HashSet::new(); let mut dau = String::new();
            if LOAI[l] == "Ester" { if c.len() != 1 { return ten_dieste(g, c).map(|t| (t, vec![])); } let o = g.nb[c[0]].iter().find(|b| b.1 == 1 && g.el[b.0] == E::O)?.0; let r = g.nb[o].iter().find(|b| b.0 != c[0])?.0; dau = goc(g, r, o)? + " "; bo.insert(o); }
            let vao = |c: usize| g.nb[c].iter().find(|b| g.trong(b.0) && !bo.contains(&b.0)).map(|b| b.0);
            if let Some(r) = vao(c[0]) { if c.len() > 1 { let v: Vec<usize> = c.iter().map(|q| vao(*q)).collect::<Option<_>>()?; return vg(ten_thom(g, &v, "", hai)); } return vg(Some(dau + &ten_thom(g, &[r], thom, "")?)); }
            let (t, v) = mach(g, &bo, Chinh::Nhom(c, duoi))?; Some((dau + &t, v))
        }
        "Ketone" => mach(g, &khong, Chinh::Nhom(&d.xeton, "one")),
        "Diamine" => { let c: Vec<usize> = d.amin.iter().map(|n| g.nb[*n][0].0).collect(); if c.iter().any(|q| g.trong(*q)) { return None; } mach(g, &khong, Chinh::Nhom(&c, "amine")) }
        _ => {
            // amine: gốc dài nhất làm mạch chính, các gốc còn lại ghi ở N
            let n = d.amin[0]; let mut ra: Vec<(bool, usize, usize, String, Vec<usize>)> = vec![];
            for b in &g.nb[n] { let bo = HashSet::from([n]); let r = if g.trong(b.0) { (ten_thom_n(g, b.0, n)?, vec![], 99) } else { let q = [b.0]; let (t, v) = mach(g, &bo, Chinh::Nhom(&q, "amine"))?; let l = v.len(); (t, v, l) };
                let khac: Vec<Nhanh> = g.nb[n].iter().filter(|x| x.0 != b.0).map(|x| nhanh(g, x.0, n, 0)).collect::<Option<_>>()?; let mut m: BTreeMap<String, (String, usize)> = BTreeMap::new(); for q in khac { m.entry(q.goc).or_insert((q.ten, 0)).1 += 1; }
                let dau = m.into_values().map(|(t, k)| { let q = if t.contains(|c: char| c.is_ascii_digit()) { format!("({t})") } else { t }; if k == 2 { format!("N,N-di{q}") } else { format!("N-{q}") } }).collect::<Vec<_>>().join("-"); let noi = if !dau.is_empty() && r.0.starts_with(|c: char| c.is_ascii_digit()) { "-" } else { "" }; let co_nhanh = r.0.matches(|c: char| c == '(').count(); let mut t = format!("{dau}{noi}{}", r.0);
                // cùng một gốc ở N và ở mạch: N,2-dimethylaniline
                if let (Some(q), Some((v, sau))) = (dau.strip_prefix("N-"), r.0.split_once('-')) { if !q.starts_with('(') && v.len() == 1 { if let Some(cuoi) = sau.strip_prefix(q) { t = format!("N,{v}-di{q}{cuoi}"); } } }
                ra.push((r.2 != 99, usize::MAX - r.2, co_nhanh, t, r.1)); }
            ra.sort(); // hai gốc dài bằng nhau: lấy gốc có nhiều nhánh trên mạch, rồi số nhỏ
            let dai = ra[0].1; let q = ra.into_iter().filter(|q| q.1 == dai).min_by_key(|q| (q.4.iter().position(|c| g.nb[*c].iter().any(|b| b.0 == n)), q.3.clone()))?; Some((q.3, q.4))
        }
    }
}
fn ten_thom_n(g: &G, a: usize, _n: usize) -> Option<String> { ten_thom(g, &[a], "aniline", "") }
/// Diester của acid hai chức với cùng một alcohol, hoặc của diol với cùng một acid.
fn ten_dieste(g: &G, c: &[usize]) -> Option<String> {
    let mut bo = HashSet::new(); let mut r = vec![]; for &q in c { let o = g.nb[q].iter().find(|b| b.1 == 1 && g.el[b.0] == E::O)?.0; bo.insert(o); r.push((g.nb[o].iter().find(|b| b.0 != q)?.0, o)); }
    if !lien(g, &bo, c[0], c[1]) { return None; } let mut t = vec![goc(g, r[0].0, r[0].1)?, goc(g, r[1].0, r[1].1)?]; t.sort(); if t.iter().any(|q| q.contains(|c: char| c.is_ascii_digit())) { return None; }
    let (m, _) = mach(g, &bo, Chinh::Nhom(c, "oate"))?; Some(if t[0] == t[1] { format!("di{} {m}", t[0]) } else { format!("{} {} {m}", t[0], t[1]) })
}

// ---- đồng phân hình học và chuỗi SMILES ----
/// Tách một chất thành các dạng cis, trans. Mạch chính cùng phía liên kết đôi là cis.
fn hinh_hoc(g: &G, ten: &str, main: &[usize]) -> Vec<Dp> {
    let mut c: Vec<[usize; 4]> = vec![];
    for a in 0..g.el.len() { for &(b, o) in &g.nb[a] { if o != 2 || b < a || g.el[a] != E::C || g.el[b] != E::C { continue; }
        let chon = |i: usize, j: usize| -> Option<Option<usize>> { let v: Vec<usize> = g.nb[i].iter().filter(|x| x.0 != j && x.1 == 1).map(|x| x.0).collect(); match (v.len(), g.h(i)) { (1, 1) => Some(Some(v[0])), (2, 0) if g.ma(v[0], i) != g.ma(v[1], i) => Some(v.iter().copied().find(|q| main.contains(q))), _ => None } };
        if let (Some(x), Some(y)) = (chon(a, b), chon(b, a)) { let ro = x.is_some() && y.is_some() && !(g.el.iter().any(|e| e.hal()) && (g.h(a) == 0 || g.h(b) == 0)); let dau = |q: Option<usize>, i: usize, j: usize| q.unwrap_or_else(|| g.nb[i].iter().find(|x| x.0 != j).unwrap().0); if !ro { return (0..2).map(|k| Dp { ten: if ten.is_empty() { String::new() } else { format!("{ten} (dạng {})", k + 1) }, smiles: smiles(g, &[([dau(x, a, b), a, b, dau(y, b, a)], k == 0)]) }).collect(); } c.push([x.unwrap(), a, b, y.unwrap()]); } } }
    if c.is_empty() { return vec![Dp { ten: ten.into(), smiles: smiles(g, &[]) }]; } let mut ra = vec![]; let mut seen = HashSet::new();
    // xếp các liên kết đôi theo thứ tự trên mạch chính
    c.sort_by_key(|q| main.iter().position(|m| *m == q[1] || *m == q[2])); let n = c.len();
    for k in 0..1u32 << n { let cis: Vec<bool> = (0..n).map(|i| k >> (n - 1 - i) & 1 == 0).collect(); let mut dx = cis.clone(); let cap = |q: &[usize; 4]| { let mut v = [g.ma(q[1], usize::MAX), g.ma(q[2], usize::MAX)]; v.sort(); v }; let doi = n == 2 && cap(&c[0]) == cap(&c[1]); if doi { dx.sort_by_key(|q| !q); } if !seen.insert(dx.clone()) { continue; }
        let t = dx.iter().map(|q| if *q { "cis" } else { "trans" }).collect::<Vec<_>>().join(","); let v: Vec<([usize; 4], bool)> = c.iter().copied().zip(dx).collect(); ra.push(Dp { ten: if ten.is_empty() { t } else { match ten.split_once(' ') { Some((r, a)) if g.el.contains(&E::O) && a.ends_with("ate") && lien_o(g, &c) => format!("{t}-{r} {a}"), Some((r, a)) if a.ends_with("ate") => format!("{r} {t}-{a}"), _ => format!("{t}-{ten}") } }, smiles: smiles(g, &v) }); }
    ra
}
/// Liên kết đôi nằm ở gốc alcohol của ester.
fn lien_o(g: &G, c: &[[usize; 4]]) -> bool { let Some(e) = dem(g).and_then(|d| d.este.first().copied()) else { return false }; let o = g.nb[e].iter().find(|b| b.1 == 1 && g.el[b.0] == E::O).unwrap().0; !lien(g, &HashSet::from([o]), e, c[0][1]) }
fn smiles(g: &G, hh: &[([usize; 4], bool)]) -> String {
    // hướng của liên kết đơn cạnh liên kết đôi: (từ, đến) đi lên hay xuống
    let mut dir: Vec<(usize, usize, bool)> = vec![]; let xem = |d: &Vec<(usize, usize, bool)>, a: usize, b: usize| d.iter().find_map(|q| if (q.0, q.1) == (a, b) { Some(q.2) } else if (q.0, q.1) == (b, a) { Some(!q.2) } else { None });
    for (q, cis) in hh { let x = xem(&dir, q[1], q[0]).unwrap_or(true); if xem(&dir, q[1], q[0]).is_none() { dir.push((q[1], q[0], x)); } dir.push((q[2], q[3], x == *cis)); }
    fn di(g: &G, v: usize, cha: usize, dir: &dyn Fn(usize, usize) -> Option<bool>, o: &mut String) {
        if g.trong(v) && (cha == usize::MAX || !g.trong(cha)) { let n = g.vong.len(); let s = g.vong.iter().position(|q| *q == v).unwrap(); for k in 0..n { let a = g.vong[(s + k) % n]; *o += if g.thom { "c" } else { "C" }; if k == 0 || k == n - 1 { o.push('1'); } for b in g.nb[a].iter().filter(|b| !g.trong(b.0) && b.0 != cha) { o.push('('); *o += match dir(a, b.0) { Some(true) => "/", Some(false) => "\\", None => "" }; di(g, b.0, a, dir, o); o.push(')'); } } return; }
        *o += g.el[v].chu(); let mut k: Vec<(usize, u8)> = g.nb[v].iter().copied().filter(|b| b.0 != cha).collect(); k.sort_by_key(|b| dai(g, b.0, v)); let m = k.len(); for (i, b) in k.into_iter().enumerate() { if i + 1 < m { o.push('('); } *o += match b.1 { 2 => "=", 3 => "#", _ => match dir(v, b.0) { Some(true) => "/", Some(false) => "\\", None => "" } }; di(g, b.0, v, dir, o); if i + 1 < m { o.push(')'); } }
    }
    fn dai(g: &G, v: usize, cha: usize) -> usize { if g.trong(v) { return 6; } 1 + g.nb[v].iter().filter(|b| b.0 != cha).map(|b| dai(g, b.0, v)).max().unwrap_or(0) }
    let s = if g.vong.is_empty() { (0..g.el.len()).filter(|i| g.nb[*i].len() < 2).max_by_key(|i| (dai(g, *i, usize::MAX), g.el[*i] == E::C)).unwrap_or(0) } else { *g.vong.iter().max_by_key(|v| g.nb[**v].iter().filter(|b| !g.trong(b.0)).map(|b| if g.el[b.0] == E::C { 1 } else { 2 }).max().unwrap_or(0)).unwrap() }; let mut o = String::new(); di(g, s, usize::MAX, &|a, b| xem(&dir, a, b), &mut o); o
}

#[cfg(test)]
mod tests {
    use super::*;
    fn so(s: &str) -> Vec<(&'static str, usize, usize)> { tim(s).unwrap().iter().map(|l| (l.ten, l.cau_tao, l.ds.len())).collect() }
    fn co(s: &str, t: &str) -> (usize, usize) { so(s).iter().find(|q| q.0 == t).map(|q| (q.1, q.2)).unwrap_or((0, 0)) }
    #[test] fn so_dong_phan_nhu_sach() {
        for (s, n) in [("CH4", 1), ("C4H10", 2), ("C5H12", 3), ("C6H14", 5), ("C7H16", 9), ("C8H18", 18), ("C9H20", 35), ("C10H22", 75)] { assert_eq!(so(s), vec![("Alkane", n, n)], "{s}"); }
        assert_eq!(co("C4H8", "Alkene"), (3, 4)); assert_eq!(co("C5H10", "Alkene"), (5, 6)); assert_eq!(co("C6H12", "Alkene"), (13, 17)); assert_eq!(co("C5H10", "Cycloalkane").0, 5); assert_eq!(co("C5H8", "Alkyne"), (3, 3)); assert_eq!(co("C4H6", "Alkadiene"), (2, 2)); assert_eq!(co("C5H8", "Alkadiene").0, 6);
        assert_eq!(co("C8H10", "Arene").0, 4); assert_eq!(co("C9H12", "Arene").0, 8); assert_eq!(co("C4H9Cl", "Dẫn xuất halogen").0, 4); assert_eq!(co("C5H11Br", "Dẫn xuất halogen").0, 8); assert_eq!(co("C3H6Cl2", "Dẫn xuất halogen").0, 4);
        assert_eq!(co("C4H10O", "Alcohol").0, 4); assert_eq!(co("C4H10O", "Ether").0, 3); assert_eq!(co("C5H12O", "Alcohol").0, 8); assert_eq!(co("C5H12O", "Ether").0, 6); assert_eq!(co("C7H8O", "Phenol").0, 3); assert_eq!(co("C7H8O", "Alcohol thơm").0, 1); assert_eq!(co("C7H8O", "Ether thơm").0, 1);
        assert_eq!(co("C4H8O", "Aldehyde").0, 2); assert_eq!(co("C5H10O", "Aldehyde").0, 4); assert_eq!(co("C5H10O", "Ketone").0, 3); assert_eq!(co("C4H8O2", "Carboxylic acid").0, 2); assert_eq!(co("C4H8O2", "Ester").0, 4); assert_eq!(co("C5H10O2", "Carboxylic acid").0, 4); assert_eq!(co("C5H10O2", "Ester").0, 9); assert_eq!(co("C8H8O2", "Ester").0, 6); assert_eq!(co("C8H8O2", "Carboxylic acid").0, 4);
        assert_eq!([co("C3H9N", "Amine bậc một").0, co("C3H9N", "Amine bậc hai").0, co("C3H9N", "Amine bậc ba").0], [2, 1, 1]); assert_eq!([co("C4H11N", "Amine bậc một").0, co("C4H11N", "Amine bậc hai").0, co("C4H11N", "Amine bậc ba").0], [4, 3, 1]); assert_eq!(so("C7H9N").iter().map(|q| q.1).sum::<usize>(), 5);
        assert_eq!(co("C3H7NO2", "Amino acid").0, 2); assert_eq!(co("C4H9NO2", "Amino acid").0, 5);
    }
    #[test] fn cong_thuc_sai_thi_bao() { for s in ["", "C", "C2H7", "C4H11", "CH5", "C99H200", "CH3COOH", "abc", "H2O", "C0H4", "C2H6O9", "C1H", "CnH2n"] { assert!(tim(s).is_err(), "{s}"); } }
    #[test] fn ve_duoc_het() {
        use crate::{geo::Pen, huuco::{self, Kieu}, Feel}; let pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
        for s in ["C6H12", "C7H14", "C5H8", "C6H10", "C5H10O", "C5H8O2", "C6H12O2", "C9H12", "C8H8O2", "C8H10O", "C5H13N", "C4H8Cl2", "C2H2Cl2", "C5H11NO2", "C6H10O4", "C8H18O"] { for l in tim(s).unwrap() { let mut seen = HashSet::new(); for d in l.ds { assert!(d.ten.is_empty() || seen.insert(d.ten.clone()), "{s} trùng tên {}", d.ten); for k in [Kieu::Khung, Kieu::Gon, Kieu::Du] { huuco::ve(&d.smiles, k, true, pen).unwrap_or_else(|e| panic!("{s} {} {} {k:?}: {e}", d.ten, d.smiles)); } } } }
    }
}
