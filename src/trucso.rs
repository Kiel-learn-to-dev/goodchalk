//! Hệ bất phương trình một ẩn trên trục số: gạch bỏ phần loại, ngoặc ở mỗi đầu mút.
use crate::{bpt, dothi::{self, dai, ke, viet, Moc}, geo::{Pen, P}, Seg};

/// Nghiệm của một bất phương trình: các mốc tăng dần, mốc có thuộc nghiệm không, và mỗi khoảng giữa hai mốc có là nghiệm không.
#[derive(Clone, Debug, PartialEq)]
pub struct Nghiem { pub moc: Vec<f64>, pub tai: Vec<bool>, pub giua: Vec<bool> }
impl Nghiem { pub fn co(&self, x: f64) -> bool { match self.moc.iter().position(|m| (m - x).abs() < 1e-7) { Some(i) => self.tai[i], None => self.giua[self.moc.iter().filter(|m| **m < x).count()] } } }

fn mot(l: &str, r: &str, op: char) -> Result<Nghiem, String> {
    let ok = |v: f64| match op { '≤' => v < 1e-9, '<' => v < -1e-9, '≥' => v > -1e-9, _ => v > 1e-9 };
    // bậc nhất thì tính thẳng, các dạng khác thì dò dấu
    if let (Some(a), Some(b)) = (bpt::side(l), bpt::side(r)) { if a[1] != 0.0 || b[1] != 0.0 { return Err("ở đây chỉ có một ẩn x. Hệ có cả y thì dùng nút Nhập hệ".into()); } let (k, c) = (a[0] - b[0], b[2] - a[2]); if k.abs() < 1e-12 { return Ok(Nghiem { moc: vec![], tai: vec![], giua: vec![ok(-c)] }); } let m = c / k; return Ok(Nghiem { moc: vec![m], tai: vec![ok(0.0)], giua: vec![ok(-k), ok(k)] }); }
    let h = dothi::doc(&format!("({l})-({r})")).map_err(|_| "chưa đọc được, ví dụ đúng: 2x - 3 ≤ 5")?; let k = h.khao_sat(); if k.wave { return Err("có quá nhiều nghiệm để vẽ lên trục số".into()); }
    let mut m: Vec<f64> = k.nghiem.iter().copied().chain(k.moc.iter().filter(|m| matches!(m.1, Moc::Ho | Moc::Mut)).map(|m| m.0)).collect(); m.sort_by(f64::total_cmp); m.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let v = |x: f64| { let v = h.tai(x); !v.is_nan() && ok(v) }; let tai: Vec<bool> = m.iter().map(|x| if k.nghiem.iter().any(|q| (q - x).abs() < 1e-6) { ok(0.0) } else { v(*x) }).collect();
    let giua: Vec<bool> = (0..=m.len()).map(|i| v(match (i.checked_sub(1).map(|j| m[j]), m.get(i)) { (Some(a), Some(b)) => a + (b - a) * 0.4713, (Some(a), None) => a + 1.37, (None, Some(b)) => b - 1.37, _ => 0.713 })).collect();
    // mốc mà hai bên và chính nó như nhau thì không phải đầu mút
    let mut o = Nghiem { moc: vec![], tai: vec![], giua: vec![giua[0]] }; for i in 0..m.len() { if giua[i + 1] == *o.giua.last().unwrap() && tai[i] == giua[i + 1] { continue; } o.moc.push(m[i]); o.tai.push(tai[i]); o.giua.push(giua[i + 1]); } Ok(o)
}
/// Đọc cả hệ, mỗi dòng hoặc mỗi dấu chấm phẩy là một bất phương trình, nhận cả dạng kẹp 1 < x ≤ 3.
pub fn doc(t: &str) -> Result<Vec<Nghiem>, String> {
    let mut o = vec![];
    for (i, l) in t.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        let s: String = l.to_lowercase().replace("<=", "≤").replace(">=", "≥").replace(',', ".").replace(['−', '–'], "-").replace('·', "*").chars().filter(|c| !c.is_whitespace()).collect(); let ops: Vec<char> = s.chars().filter(|c| "≤≥<>".contains(*c)).collect(); let v: Vec<&str> = s.split(['≤', '≥', '<', '>']).collect();
        let e = |m: String| format!("Dòng {}: {m}", i + 1); if ops.is_empty() { return Err(e("thiếu dấu ≤, ≥, < hoặc >".into())); } if v.iter().any(|q| q.is_empty()) { return Err(e("thiếu một vế".into())); } for (j, c) in ops.iter().enumerate() { o.push(mot(v[j], v[j + 1], *c).map_err(e)?); }
    }
    if o.is_empty() { Err("Gõ mỗi dòng một bất phương trình".into()) } else { Ok(o) }
}
/// Vẽ trục số với góc trên trái ở `at`. Trả về các nét và khổ hình.
pub fn ve(v: &[Nghiem], at: P, pen: Pen) -> (Vec<Vec<Seg>>, P) {
    let mut m: Vec<f64> = v.iter().flat_map(|q| q.moc.iter().copied()).collect(); m.sort_by(f64::total_cmp); m.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
    let (ch, y) = (30.0f32, at[1] + 34.0); let line = Pen { base: (pen.base * 0.75).clamp(1.3, 3.2), ..pen }; let thin = Pen { base: (pen.base * 0.5).clamp(1.0, 2.2), ..pen }; let txt = Pen { base: (pen.base * 0.85).clamp(1.3, 3.2), ..pen }; let mut o = vec![];
    // giữ đúng thứ tự và gần đúng tỉ lệ, nhưng hai mốc không sát nhau quá để còn chỗ ghi số
    let lab: Vec<String> = m.iter().map(|x| dothi::so(*x)).collect(); let span = if m.len() > 1 { m[m.len() - 1] - m[0] } else { 1.0 }; let mut x = vec![]; let mut px = at[0] + 230.0; for i in 0..m.len() { if i > 0 { px += (((m[i] - m[i - 1]) / span) as f32 * 110.0 * m.len() as f32).max(((dai(&lab[i]) + dai(&lab[i - 1])) * ch / 2.0 + 34.0).max(110.0)); } x.push(px); } let right = if m.is_empty() { at[0] + 460.0 } else { px + 230.0 };
    o.push(ke(line, &[[at[0], y], [right, y]], 0)); o.push(ke(line, &[[right - 15.0, y - 8.0], [right, y], [right - 15.0, y + 8.0]], 0));
    viet(txt, "-∞", [at[0], y + 26.0], ch, &mut o); viet(txt, "+∞", [right - dai("+∞") * ch, y + 26.0], ch, &mut o);
    for i in 0..m.len() { viet(txt, &lab[i], [x[i] - dai(&lab[i]) * ch / 2.0, y + 26.0], ch, &mut o); }
    // mỗi khoảng chỉ gạch một lượt dù nhiều bất phương trình cùng loại nó
    let co = |t: f64| v.iter().all(|q| q.co(t));
    for i in 0..=m.len() { let t = match (i.checked_sub(1).map(|j| m[j]), m.get(i)) { (Some(a), Some(b)) => (a + b) / 2.0, (Some(a), None) => a + 1.0, (None, Some(b)) => b - 1.0, _ => 0.0 }; if co(t) { continue; } let (a, b) = (if i == 0 { at[0] + 4.0 } else { x[i - 1] + 11.0 }, if i == m.len() { right - 26.0 } else { x[i] - 11.0 }); let n = ((b - a) / 15.0).floor().max(1.0); for j in 0..=n as i32 { let c = a + (b - a) * j as f32 / n; o.push(ke(thin, &[[c + 6.0, y - 15.0], [c - 6.0, y + 15.0]], 0)); } }
    let mut da: Vec<(usize, char)> = vec![];
    for q in v { for (j, a) in q.moc.iter().enumerate() { let i = m.iter().position(|b| (a - b).abs() < 1e-7).unwrap(); let (l, r, e) = (q.giua[j], q.giua[j + 1], q.tai[j]);
        let s: &[char] = match (l, r, e) { (false, true, true) => &['['], (false, true, false) => &['('], (true, false, true) => &[']'], (true, false, false) => &[')'], (true, true, _) => &[')', '('], _ => &['•'] }; for c in s { if !da.contains(&(i, *c)) { da.push((i, *c)); } } } }
    for (i, c) in da { let cx = x[i]; let h = 21.0; match c {
        '[' | ']' => { let k = if c == '[' { 8.0 } else { -8.0 }; o.push(ke(line, &[[cx + k, y - h], [cx, y - h], [cx, y + h], [cx + k, y + h]], 0)); }
        '(' | ')' => { let k = if c == '(' { 9.0 } else { -9.0 }; let p: Vec<P> = (0..=14).map(|i| { let u = i as f32 / 7.0 - 1.0; [cx + k * u * u, y + h * u] }).collect(); o.push(ke(line, &p, 0)); }
        _ => { let r = pen.base * 1.5 + 2.0; o.push(vec![Seg { a: [cx, y], b: [cx, y], r: [r, r], d: [1.0; 2] }]); } } }
    o.retain(|s| !s.is_empty()); (o, [right - at[0], 34.0 + 26.0 + ch])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all(t: &str, x: f64) -> bool { doc(t).unwrap().iter().all(|q| q.co(x)) }
    #[test] fn solves_school_systems() {
        for (t, yes, no) in [("2x-3≤5\nx>-1", vec![4.0, 0.0, -0.99], vec![-1.0, 4.01, -7.0]), ("-1<x≤((3)/(2))", vec![1.5, 0.0], vec![-1.0, 1.6]), ("-2x>6", vec![-4.0], vec![-3.0, 0.0]), ("x^(2)-3x+2≤0", vec![1.0, 1.5, 2.0], vec![0.9, 2.1]), ("x^(2)>0", vec![1.0, -1.0], vec![0.0]), ("x^(2)≤0", vec![0.0], vec![0.1, -0.1]), ("((x-1)/(x-3))≥0", vec![1.0, 0.0, 4.0], vec![3.0, 2.0]), ("x+1>x", vec![5.0, -5.0], vec![]), ("x>1000", vec![1001.0], vec![1000.0]), ("√(x-1)<2", vec![1.0, 4.9], vec![0.5, 5.0]), ("3(x-1)<2x+1;x≥0", vec![0.0, 3.9], vec![4.0, -0.1])] {
            for x in yes { assert!(all(t, x), "{t} phải nhận {x}"); } for x in no { assert!(!all(t, x), "{t} phải loại {x}"); } }
        for b in ["", "x+1", "x+y<2", "x<", "x?3<1"] { assert!(doc(b).is_err(), "{b}"); }
    }
    #[test] fn strikes_only_what_is_left_out() {
        let pen = Pen { color: 1, base: 3.0, feel: crate::Feel { contrast: 0.6, direction: false, kind: 0 } }; for t in ["x>1\nx≤3", "x≥2", "x+1>x", "x<0\nx>5", "x^(2)-1>0"] { let v = doc(t).unwrap(); let (s, z) = ve(&v, [100.0, 100.0], pen); assert!(z[0] >= 460.0 && z[0] < 1500.0); for q in s.iter().flatten() { assert!(q.a[0] > 80.0 && q.a[0] < 100.0 + z[0] + 15.0 && q.a[1] > 90.0 && q.a[1] < 100.0 + z[1] + 15.0, "{t} {:?} {z:?}", q.a); } }
        let n = |t: &str| ve(&doc(t).unwrap(), [0.0; 2], pen).0.len(); assert!(n("x+1>x") < 10 && n("x<x") > 25);
    }
}
