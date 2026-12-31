//! Tô màu: hình quạt ở đỉnh góc và vùng kín bất kỳ, kể cả vùng do nét viết tay tạo thành.
//! Phần tô là một vật loại `TO`, gồm nhiều vạch phấn sát nhau, luôn nằm dưới nét chữ.
//! Tô trên hình dựng thì thành nút `K::To` nên kéo hình phần tô chạy theo. `i` là ba điểm tựa và chỗ của mô tả trong `tx`.
//! Góc: `i` = [điểm trên cạnh, đỉnh, điểm trên cạnh, NONE], `f` = [bán kính, kiểu hai cạnh]. Vùng: `f` là chỗ của một điểm bên trong so với ba điểm tựa.
use crate::{dist_seg, geo::*, khong_gian::*, Board, Rect, Seg, IMAGE, MARKER, TO};
use std::collections::HashMap;

/// Bán kính hình quạt: nhỏ, vừa, lớn.
pub const CO: [f32; 3] = [42.0, 66.0, 110.0];
/// Góc của nét viết tay: ba điểm tựa là điểm ẩn, không thuộc hình nào.
const TAY: f32 = 64.0;
const NOI: u32 = u32::MAX - 1;

fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn add(a: P, b: P, k: f32) -> P { [a[0] + b[0] * k, a[1] + b[1] * k] }
fn dot(a: P, b: P) -> f32 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: P, b: P) -> f32 { a[0] * b[1] - a[1] * b[0] }
fn len(a: P) -> f32 { a[0].hypot(a[1]) }
fn co(p: P) -> bool { p[0].is_finite() && p[1].is_finite() }
fn dien_tich(v: &[P]) -> f32 { (0..v.len()).map(|i| cross(v[i], v[(i + 1) % v.len()])).sum::<f32>() / 2.0 }
fn trong(v: &[P], p: P) -> bool { let mut c = false; for i in 0..v.len() { let (a, b) = (v[i], v[(i + 1) % v.len()]); if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] { c = !c; } } c }
fn khung(v: &[P]) -> Rect { let mut r = Rect::EMPTY; for p in v { r.join(&Rect { x0: p[0], y0: p[1], x1: p[0], y1: p[1] }); } r }

// ---- quét vạch ----
const BUOC: f32 = 3.0; const DAU: f32 = 2.2;
/// Đậm nhạt của vạch thứ `k`: đổi chậm để trông như phấn miết nghiêng.
fn dam(k: i32) -> f32 { let k = k as f32; 0.68 + 0.09 * (k * 0.31).sin() + 0.07 * (k * 1.13 + 2.0).sin() }
/// Phủ kín các đường biên `v` (chẵn lẻ) bằng những vạch song song. Vạch tính từ `goc` nên dời hình thì vân tô đứng yên theo hình.
pub fn quet(v: &[Vec<P>], goc: P, out: &mut Vec<Seg>) {
    let (s, c) = (-0.87f32).sin_cos(); let (d, m) = ([c, s], [-s, c]); let mut o: Vec<(i32, f32, f32)> = vec![];
    for q in v { if !q.iter().all(|p| co(*p) && p[0].abs() < 2e4 && p[1].abs() < 1e5) { return; }
        for i in 0..q.len() { let (a, b) = (sub(q[i], goc), sub(q[(i + 1) % q.len()], goc)); let (x, y) = (dot(a, m) / BUOC, dot(b, m) / BUOC); let l = dist(a, b); if x == y || l < 1e-4 { continue; } let (lo, hi) = (x.min(y), x.max(y)); let lui = (1.5 * l / ((hi - lo) * BUOC)).min(7.0); let mut k = lo.ceil() as i32; while (k as f32) < hi { o.push((k, dot(a, d) + (dot(b, d) - dot(a, d)) * (k as f32 - x) / (y - x), lui)); k += 1; } } }
    o.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut i = 0; while i + 1 < o.len() { let (a, b) = (o[i], o[i + 1]); if a.0 != b.0 { i += 1; continue; } i += 2; let (x, y) = (a.1 + a.2, b.1 - b.2); if y < x { continue; } let h = a.0 as f32 * BUOC; let at = |t: f32| [goc[0] + d[0] * t + m[0] * h, goc[1] + d[1] * t + m[1] * h]; let k = dam(a.0); out.push(Seg { a: at(x), b: at(y), r: [DAU; 2], d: [k; 2] }); }
}

// ---- góc ----
/// Hình quạt đang tính: đỉnh, hai vectơ cạnh trên bảng, hai độ dài thật, góc, bán kính.
struct Quat { o: P, a: P, b: P, la: f32, lb: f32, t: f32, r: f32 }
impl Quat {
    fn at(&self, r: f32, t: f32) -> P { let (s, c) = t.sin_cos(); let (sn, cs) = self.t.sin_cos(); let p = add(self.o, self.a, r / self.la * (c - s * cs / sn)); add(p, self.b, r / self.lb * s / sn) }
    fn cung(&self, r: f32) -> Vec<P> { let n = ((self.t * r / 5.0).ceil() as i32).clamp(6, 90); (0..=n).map(|i| self.at(r, self.t * i as f32 / n as f32)).collect() }
}
fn quat(g: &Geo, id: u32, pos: &[P], sp: Option<&Space>) -> Option<Quat> {
    let n = &g.n[id as usize]; let k = n.f[1] as u32 & 63; let kieu = [k & 3, k >> 2 & 3]; let i = [n.i[0] as usize, n.i[1] as usize, n.i[2] as usize]; let o = pos[i[1]]; let dau = |k: usize| if kieu[k] == 2 { -1.0 } else { 1.0 };
    let f = |p: P, s: f32| { let u = sub(p, o); [u[0] * s, u[1] * s] }; let (a, b) = (f(pos[i[0]], dau(0)), f(pos[i[2]], dau(1)));
    // hình không gian thì đo góc thật, trên bảng thành quạt dẹt như dấu góc
    let ba = sp.and_then(|s| { let q = s.base[i[1]]; if q == NONE || s.base[i[0]] != q || s.base[i[2]] != q { return None; } let (u, w) = (vsub(s.at[i[0]], s.at[i[1]]), vsub(s.at[i[2]], s.at[i[1]])); let (l, m) = (vlen(u), vlen(w)); (l.is_finite() && m.is_finite() && l > 0.5 && m > 0.5).then(|| (l, m, vdot(u, w) / l / m * dau(0) * dau(1))) });
    let (la, lb, c) = ba.unwrap_or_else(|| { let (l, m) = (len(a), len(b)); (l, m, dot(a, b) / l / m) }); if !(la > 0.5 && lb > 0.5) { return None; } let t = c.clamp(-1.0, 1.0).acos(); if !(0.02..3.1).contains(&t) { return None; }
    let mut r = n.f[0]; for (k, l) in [(0, la), (1, lb)] { if kieu[k] == 0 { r = r.min(l * 0.94); } } Some(Quat { o, a, b, la, lb, t, r })
}
/// Bán kính để hình quạt đi qua điểm `w`.
pub fn ban_kinh(g: &Geo, id: u32, w: P) -> f32 { let sp = g.has_space().then(|| g.space()); let Some(q) = quat(g, id, &g.eval(), sp.as_ref()) else { return CO[1] }; let e = sub(w, q.o); let k = cross(q.a, q.b); if k.abs() < 1.0 { return CO[1]; } let (x, y) = (cross(e, q.b) / k * q.la, cross(q.a, e) / k * q.lb); (x * x + y * y + 2.0 * x * y * q.t.cos()).max(0.0).sqrt().clamp(16.0, 1500.0) }

// ---- mô tả vùng ----
/// Diem: đa giác qua các điểm đã chọn (số 1 là điểm ẩn đặt riêng cho phần tô). Canh: các đường thẳng bao quanh theo thứ tự, đỉnh là giao của hai đường liền nhau (đường 1, 2 của hệ trục là Ox, Oy). Loang: loang từ điểm bên trong tới các nét này. Cat: thiết diện.
#[derive(Debug, Clone, PartialEq)]
enum Vung { Diem(Vec<(u32, u8)>), Canh(Vec<(u32, u8)>), Loang(Vec<u32>), Cat(u32) }
impl Vung {
    fn doc(t: &str) -> Option<Vung> { let mut w = t.split(' '); let k = w.next()?; let v: Option<Vec<(u32, u8)>> = w.map(|s| match s.strip_suffix('x') { Some(q) => q.parse().ok().map(|q| (q, 1)), None => match s.strip_suffix('y') { Some(q) => q.parse().ok().map(|q| (q, 2)), None => s.parse().ok().map(|q| (q, 0)) } }).collect(); let v = v?; match k { "to-diem" => Some(Vung::Diem(v)), "to-canh" => Some(Vung::Canh(v)), "to-loang" => Some(Vung::Loang(v.into_iter().map(|q| q.0).collect())), "to-cat" => Some(Vung::Cat(v.first()?.0)), _ => None } }
    fn viet(&self) -> String { match self { Vung::Diem(v) => v.iter().fold("to-diem".into(), |s, q| format!("{s} {}{}", q.0, ["", "x", "y"][q.1 as usize])), Vung::Canh(v) => v.iter().fold("to-canh".into(), |s, q| format!("{s} {}{}", q.0, ["", "x", "y"][q.1 as usize])), Vung::Loang(v) => v.iter().fold("to-loang".into(), |s, q| format!("{s} {q}")), Vung::Cat(i) => format!("to-cat {i}") } }
    fn nut(&self) -> Vec<u32> { match self { Vung::Diem(v) | Vung::Canh(v) => v.iter().map(|q| q.0).collect(), Vung::Loang(v) => v.clone(), Vung::Cat(i) => vec![*i] } }
}
/// Mô tả vùng sau khi các nút đổi số; None nếu có nút không còn ở hình mới.
pub(crate) fn doi_so(t: &str, m: &HashMap<u32, u32>) -> Option<String> { let f = |i: &u32| m.get(i).copied(); let c = |v: &[(u32, u8)]| v.iter().map(|q| f(&q.0).map(|i| (i, q.1))).collect::<Option<Vec<_>>>(); Some(match Vung::doc(t)? { Vung::Diem(v) => Vung::Diem(c(&v)?), Vung::Canh(v) => Vung::Canh(c(&v)?), Vung::Loang(v) => Vung::Loang(v.iter().map(f).collect::<Option<Vec<_>>>()?), Vung::Cat(i) => Vung::Cat(f(&i)?) }.viet()) }
// ---- tô mặt phẳng qua các điểm chọn lần lượt ----
/// Các điểm của phần tô `id`, theo thứ tự đi quanh.
pub fn cac_diem(g: &Geo, id: u32) -> Option<Vec<u32>> { let n = g.n.get(id as usize).filter(|n| n.k == K::To && n.vis && n.i[3] != NONE)?; match Vung::doc(g.tx.get(n.i[3] as usize)?)? { Vung::Diem(v) => Some(v.into_iter().map(|q| q.0).collect()), _ => None } }
/// Thứ tự đi quanh: giữ thứ tự đã chọn, chỉ xếp lại khi các cạnh cắt nhau.
fn xep(v: &mut [(u32, u8)], pos: &[P]) {
    let n = v.len(); let p = |k: usize| pos[v[k % n].0 as usize]; let cat = (0..n).any(|i| (i + 2..n).any(|j| { if (j + 1) % n == i { return false; } let (a, b, c, d) = (p(i), p(i + 1), p(j), p(j + 1)); let s = |a: P, b: P, c: P| cross(sub(b, a), sub(c, a)); s(a, b, c) * s(a, b, d) < 0.0 && s(c, d, a) * s(c, d, b) < 0.0 })); if !cat { return; }
    let m = v.iter().fold([0.0; 2], |a, q| add(a, pos[q.0 as usize], 1.0 / n as f32)); v.sort_by(|a, b| { let g = |q: &(u32, u8)| { let u = sub(pos[q.0 as usize], m); u[1].atan2(u[0]) }; g(a).total_cmp(&g(b)) });
}
/// Tô đa giác qua các chỗ `v`. `cu`: phần tô đang làm dở, thêm điểm vào đó. Trả về hình mới và nút của phần tô.
pub fn to_diem(g0: &Geo, v: &[Snap], cu: Option<u32>, pen: Pen) -> Option<(Geo, u32)> {
    let mut g = g0.clone(); let mut d: Vec<(u32, u8)> = match cu { Some(id) => { cac_diem(g0, id)?; match Vung::doc(&g0.tx[g0.n[id as usize].i[3] as usize])? { Vung::Diem(v) => v, _ => return None } } None => vec![] };
    for s in v { let q = match *s { Snap::At(i) => (i, 0), Snap::New(K::Free, _, f) => { g.n.push(Node { k: K::Free, i: [0; 4], f, pen, line: 0, name: 0, item: NONE, vis: false }); (g.n.len() as u32 - 1, 1) } Snap::New(k, i, f) => (an(&mut g, k, i, f, pen), 1) }; if !d.iter().any(|e| e.0 == q.0) { d.push(q); } }
    if d.len() < 3 { return None; } let pos = g.eval(); if d.iter().any(|q| !co(pos[q.0 as usize])) { return None; } xep(&mut d, &pos); if dien_tich(&d.iter().map(|q| pos[q.0 as usize]).collect::<Vec<_>>()).abs() < 200.0 { return None; }
    let i = [d[0].0, d[1].0, d[2].0]; let t = Vung::Diem(d); match cu { None => { let k = ghi(&mut g, &t, i, [0.0; 2], pen); Some((g, k)) } Some(id) => { g.tx.push(t.viet()); let k = g.tx.len() as u32 - 1; let n = &mut g.n[id as usize]; n.i = [i[0], i[1], i[2], k]; n.pen = pen; Some((g, id)) } }
}
/// Các nét bao quanh một phần tô, ngoài những điểm tựa.
pub fn phu(g: &Geo, n: &Node) -> Vec<u32> { if n.k != K::To || n.i[3] == NONE { return vec![]; } g.tx.get(n.i[3] as usize).and_then(|t| Vung::doc(t)).map_or(vec![], |v| v.nut().into_iter().filter(|i| (*i as usize) < g.n.len()).collect()) }
pub fn la_goc(n: &Node) -> bool { n.k == K::To && n.i[3] == NONE }
/// Mọi nét bao quanh đã bị xóa thì phần tô mất theo.
pub fn mat(g: &Geo, i: usize) -> bool {
    let n = &g.n[i]; if n.k == K::To && n.i[3] != NONE { if let Some(Vung::Diem(v)) = g.tx.get(n.i[3] as usize).and_then(|t| Vung::doc(t)) {
        // hình có các điểm này đã bị xóa thì phần tô đi theo; tô ở chỗ trống thì đứng riêng
        let net = |a: u32| g.n.iter().any(|q| q.vis && !q.k.is_point() && !matches!(q.k, K::To | K::Angle | K::Right | K::Tick | K::Coord | K::Nhan) && (Geo::deps(q).contains(&a) || q.k == K::Cut && g.n[a as usize].k == K::CutPt)); let thay = |a: u32| { let n = &g.n[a as usize]; n.name != 0 && n.vis };
        let tua: Vec<u32> = v.iter().flat_map(|q| match (q.1, g.n[q.0 as usize].k) { (1, K::Free) => vec![], (1, _) => Geo::deps(&g.n[q.0 as usize]).to_vec(), _ => vec![q.0] }).collect(); return !tua.is_empty() && !tua.iter().any(|a| net(*a) || thay(*a)); } }
    let p = phu(g, n); if !p.is_empty() { return p.iter().all(|k| !g.n[*k as usize].vis); } if n.f[1] >= TAY || !la_goc(n) { return false; }
    ![n.i[0], n.i[2]].iter().any(|a| g.n.iter().any(|q| q.vis && !q.k.is_point() && !matches!(q.k, K::To | K::Angle | K::Right | K::Tick | K::Coord | K::Nhan) && Geo::deps(q).contains(a)) || g.n[*a as usize].k == K::Off && g.n.iter().any(|q| q.vis && q.k == K::Axes && q.i[0] == g.n[*a as usize].i[0]))
}
fn duong(g: &Geo, w: (u32, u8), pos: &[P]) -> Option<(P, P)> {
    let n = g.n.get(w.0 as usize)?; let p = |k: usize| pos[n.i[k] as usize]; let (a, b) = match n.k { K::Seg => (p(0), p(1)), K::Half => (p(1), p(2)), K::Axes => { let o = pos[w.0 as usize]; (o, add(o, if w.1 == 1 { [55.0, 0.0] } else { [0.0, -55.0] }, 1.0)) } _ => return None }; (co(a) && co(b) && dist(a, b) > 0.5).then_some((a, b))
}
fn dinh(g: &Geo, v: &[(u32, u8)], pos: &[P]) -> Option<Vec<P>> { let d: Option<Vec<(P, P)>> = v.iter().map(|w| duong(g, *w, pos)).collect(); let d = d?; if d.len() < 3 { return None; } (0..d.len()).map(|i| { let (a, b) = (d[i], d[(i + 1) % d.len()]); let q = cross_pt(a.0, a.1, b.0, b.1); co(q).then_some(q) }).collect() }
/// Điểm bên trong vùng, tính lại theo ba điểm tựa.
fn giua(g: &Geo, n: &Node, pos: &[P]) -> P {
    let (a, b, c) = (pos[n.i[0] as usize], pos[n.i[1] as usize], pos[n.i[2] as usize]); let f = n.f; if n.i[0] == n.i[1] { return if g.n[n.i[0] as usize].k == K::Axes { g.at_value(n.i[0], f, pos) } else { add(a, f, 1.0) }; }
    let u = sub(b, a); let w = if n.i[1] == n.i[2] { [-u[1], u[0]] } else { sub(c, a) }; add(add(a, u, f[0]), w, f[1])
}
/// Biên của vùng tô, tính theo hình lúc này.
fn bien(g: &Geo, n: &Node, pos: &[P]) -> Vec<Vec<P>> {
    let Some(v) = g.tx.get(n.i[3] as usize).and_then(|t| Vung::doc(t)) else { return vec![] }; if v.nut().iter().any(|i| *i as usize >= g.n.len()) { return vec![]; }
    match v {
        Vung::Diem(v) => { let v: Vec<P> = v.iter().map(|q| pos[q.0 as usize]).collect(); if v.iter().all(|p| co(*p)) { vec![v] } else { vec![] } }
        Vung::Canh(v) => dinh(g, &v, pos).into_iter().collect(), Vung::Cat(i) => g.mat_cat(i, pos).into_iter().collect(),
        Vung::Loang(v) => { let s = giua(g, n, pos); if !co(s) { return vec![]; } let l = lien(g); let mut t = Tuong::default(); for i in v { t.nut(&l, i, pos); } let mut r = Rect::EMPTY; for s in &t.v { r.join(&khung(&[s.0, s.1])); } if r.is_empty() { return vec![]; } loang(&t.v, s, r).map_or(vec![], |k| k.bien) }
    }
}
pub fn build(g: &Geo, id: u32, pos: &[P], out: &mut Vec<Seg>) {
    let n = &g.n[id as usize]; if n.i[3] != NONE { let o = pos[n.i[0] as usize]; if co(o) { quet(&bien(g, n, pos), o, out); } return; }
    let sp = g.has_space().then(|| g.space()); let Some(q) = quat(g, id, pos, sp.as_ref()) else { return }; let mut v = q.cung(q.r); v.push(q.o); quet(&[v], q.o, out);
    // vành ngoài đi đúng cung tròn cho mép gọn
    if q.r > 8.0 { for w in q.cung(q.r - DAU).windows(2) { out.push(Seg { a: w[0], b: w[1], r: [DAU; 2], d: [0.7; 2] }); } }
}

// ---- nét bao quanh ----
/// Bản sao chỉ toàn nét liền, để nét đứt cũng chắn được màu.
fn lien(g: &Geo) -> Geo { let mut g = g.clone(); for n in &mut g.n { if !n.k.is_point() && n.line != 2 { n.line = 0; } } g }
fn chan(k: K) -> bool { !k.is_point() && !matches!(k, K::Right | K::Angle | K::Tick | K::Hatch | K::Coord | K::Nhan | K::To | K::Base) }
/// Tách một vật thành các đường gấp khúc liền; những vạch nối tiếp của nét đứt được nối lại.
fn chuoi(v: &[Seg]) -> Vec<Vec<P>> {
    let mut o: Vec<Vec<P>> = vec![];
    for (i, s) in v.iter().enumerate() { let noi = i > 0 && { let t = &v[i - 1]; let h = sub(s.a, t.b); let l = len(h); l < 0.05 || l < 60.0 && { let (x, y) = (huong(v, i - 1, false), huong(v, i, true)); let c = |a: P, b: P| dot(a, b) > 0.9 * len(a) * len(b); (c(x, h) || len(x) < 1.5) && (c(y, h) || len(y) < 1.5) && !(len(x) < 1.5 && len(y) < 1.5 && l > 30.0) } };
        if !noi { o.push(vec![s.a]); } let q = o.last_mut().unwrap(); if noi && dist(*q.last().unwrap(), s.a) > 0.05 { q.push(s.a); } if s.b != s.a { q.push(s.b); } }
    o
}
/// Hướng của vạch phấn tại đoạn `i`, nhìn vài đoạn cho đỡ rung.
fn huong(v: &[Seg], i: usize, toi: bool) -> P { let (mut a, mut b) = (i, i); while b - a < 3 { if toi { if b + 1 < v.len() && dist(v[b].b, v[b + 1].a) < 0.05 { b += 1; } else { break; } } else if a > 0 && dist(v[a - 1].b, v[a].a) < 0.05 { a -= 1; } else { break; } } sub(v[b].b, v[a].a) }
#[derive(Default)]
struct Tuong { /// từng đoạn chắn, kèm số thứ tự của nguồn
    v: Vec<(P, P, u32)>, /// nguồn: nút nào của hình sống (NONE là nét thường), đường thứ mấy
    ng: Vec<(u32, u8)>, /// đầu mút của nét viết tay
    mut_: Vec<(P, u32)> }
impl Tuong {
    fn them(&mut self, ng: (u32, u8), v: &[P]) { let k = self.ng.len() as u32; self.ng.push(ng); self.v.extend(v.windows(2).filter(|w| co(w[0]) && co(w[1])).map(|w| (w[0], w[1], k))); }
    fn nut(&mut self, g: &Geo, id: u32, pos: &[P]) {
        let n = &g.n[id as usize]; let p = |k: usize| pos[n.i[k] as usize];
        match n.k { K::Seg => self.them((id, 0), &[p(0), p(1)]), K::Axes => { let f = g.frame(id, pos); let o = pos[id as usize]; self.them((id, 1), &[[f[0], o[1]], [f[2], o[1]]]); self.them((id, 2), &[[o[0], f[1]], [o[0], f[3]]]); }
            K::Circle => { let (o, r) = (p(0), dist(p(0), p(1))); let m = (r / 4.0).clamp(40.0, 400.0) as i32; let v: Vec<P> = (0..=m).map(|i| { let (s, c) = (i as f32 / m as f32 * std::f32::consts::TAU).sin_cos(); [o[0] + r * c, o[1] + r * s] }).collect(); self.them((id, 0), &v); }
            _ => { let mut s = vec![]; g.build(id, pos, &mut s); for v in chuoi(&s) { self.them((id, 0), &v); } } }
    }
    /// Mọi nét chắn được màu trong vùng `r`. `nho`: kể cả chữ và dấu nhỏ.
    fn bang(b: &Board, r: &Rect, pos: &[P], nho: bool) -> Tuong {
        let mut t = Tuong::default(); let mut ids = vec![]; b.query(r, &mut ids); let l = lien(&b.geo); let nut: HashMap<u32, u32> = l.n.iter().enumerate().filter(|(_, n)| n.vis && n.item != NONE).map(|(i, n)| (n.item, i as u32)).collect();
        for i in ids { let s = &b.strokes[i as usize]; if s.img != NONE || s.kind >= MARKER || s.kind == IMAGE || s.count == 0 { continue; }
            if let Some(&k) = nut.get(&i) { if chan(l.n[k as usize].k) { t.nut(&l, k, pos); } continue; }
            if !nho && (s.bbox.x1 - s.bbox.x0).max(s.bbox.y1 - s.bbox.y0) < 48.0 { continue; }
            for v in chuoi(b.net(i)) { if v.len() > 1 { let k = t.ng.len() as u32; t.them((NONE, 0), &v); t.mut_.extend([(v[0], k), (v[v.len() - 1], k)]); } } }
        t
    }
    /// Chỗ gần nhất mà đầu mút của nét tay nối tới được, để góc vẽ hở một chút vẫn kín.
    fn khe(&self) -> Vec<(P, P, f32)> {
        self.mut_.iter().filter_map(|(p, k)| { let mut best = (40.0f32, *p); let mut di = 0.0; let n = self.v.iter().filter(|s| s.2 == *k).map(|s| dist(s.0, s.1)).sum::<f32>(); let dau = self.v.iter().find(|s| s.2 == *k).is_some_and(|s| s.0 == *p);
            for s in &self.v { let l = dist(s.0, s.1); if s.2 == *k { let xa = if dau { di } else { n - di - l }; di += l; if xa < 90.0 { continue; } } let u = sub(s.1, s.0); let t = (dot(sub(*p, s.0), u) / dot(u, u).max(1e-6)).clamp(0.0, 1.0); let q = add(s.0, u, t); let d = dist(q, *p); if d < best.0 { best = (d, q); } } (best.0 > 0.01 && best.0 < 40.0).then_some((*p, best.1, best.0)) }).collect()
    }
}

// ---- loang màu ----
struct Loang { bien: Vec<Vec<P>>, /// nguồn của biên ngoài theo thứ tự đi quanh, và mọi nguồn chạm vào vùng
    quanh: Vec<u32>, cham: Vec<u32>, s: f32, sau: P, ho: Vec<(P, P)> }
/// Loang từ `tu` tới các nét chắn. Tràn ra ngoài `r` là vùng hở. Biên lấy ở mức cách tim nét một chút nên mép thẳng và trơn.
fn loang(v: &[(P, P, u32)], tu: P, r: Rect) -> Option<Loang> {
    let (x0, y0, x1, y1) = (r.x0 - 40.0, r.y0 - 40.0, r.x1 + 40.0, r.y1 + 40.0); if !(tu[0] > x0 && tu[0] < x1 && tu[1] > y0 && tu[1] < y1) || !((x1 - x0) * (y1 - y0) < 4e8) { return None; }
    let c = ((x1 - x0) * (y1 - y0) / 7e5).sqrt().max(3.0); let muc = c * 0.5 + 0.1; let xa = muc + c * 1.5; let (nx, ny) = (((x1 - x0) / c) as usize + 2, ((y1 - y0) / c) as usize + 2); let at = |i: usize| [x0 + (i % nx) as f32 * c, y0 + (i / nx) as f32 * c];
    let mut d = vec![xa; nx * ny]; let mut ai = vec![NONE; nx * ny];
    for &(a, b, k) in v {
        let (lo, hi) = (a[1].min(b[1]) - xa, a[1].max(b[1]) + xa); let (j0, j1) = (((lo - y0) / c).ceil().max(0.0) as usize, ((hi - y0) / c).floor().min(ny as f32 - 1.0)); if j1 < 0.0 { continue; }
        for j in j0..=j1 as usize { let y = y0 + j as f32 * c; let (mut p, mut q) = (a[0].min(b[0]), a[0].max(b[0])); let h = b[1] - a[1]; if h.abs() > 1e-3 { let at = |y: f32| a[0] + (b[0] - a[0]) * ((y - a[1]) / h).clamp(0.0, 1.0); let (u, w) = (at(y - xa), at(y + xa)); p = u.min(w); q = u.max(w); }
            let (i0, i1) = (((p - xa - x0) / c).ceil().max(0.0) as usize, ((q + xa - x0) / c).floor().min(nx as f32 - 1.0)); if i1 < 0.0 { continue; } for i in i0..=i1 as usize { let e = dist_seg([x0 + i as f32 * c, y], a, b); let n = j * nx + i; if e < d[n] { d[n] = e; ai[n] = k; } } }
    }
    let (ci, cj) = (((tu[0] - x0) / c).round() as i32, ((tu[1] - y0) / c).round() as i32); let mut goc = None; let mut gan = f32::MAX; for j in cj - 4..=cj + 4 { for i in ci - 4..=ci + 4 { if i < 1 || j < 1 || i as usize >= nx - 1 || j as usize >= ny - 1 { continue; } let n = j as usize * nx + i as usize; let e = dist(at(n), tu); if d[n] > muc && e < gan { gan = e; goc = Some(n); } } }
    let mut f = vec![false; nx * ny]; let mut hang = vec![goc?]; f[goc?] = true;
    while let Some(n) = hang.pop() { let (i, j) = (n % nx, n / nx); if i == 0 || j == 0 || i == nx - 1 || j == ny - 1 { return None; } for m in [n - 1, n + 1, n - nx, n + nx] { if !f[m] && d[m] > muc { f[m] = true; hang.push(m); } } }
    // chữ, dấu nhỏ nằm lọt trong vùng thì tô luôn phía dưới
    let mut xem = f.clone(); let nho = (62.0 * 62.0 / c / c) as usize; for i in 0..nx * ny { if xem[i] { continue; } let mut v = vec![i]; xem[i] = true; let mut k = 0; let mut ria = false; while k < v.len() { let n = v[k]; k += 1; let (x, y) = (n % nx, n / nx); if x == 0 || y == 0 || x == nx - 1 || y == ny - 1 { ria = true; continue; } for m in [n - 1, n + 1, n - nx, n + nx] { if !xem[m] { xem[m] = true; v.push(m); } } } if !ria && v.len() < nho { for n in v { f[n] = true; d[n] = xa; } } }
    let gt = |n: usize| if f[n] { (d[n] - muc).max(0.02) } else if d[n] > muc { -0.5 } else { (d[n] - muc).min(-0.02) };
    // đi vòng quanh từng ô để lấy đường biên
    let mut ke: HashMap<usize, usize> = HashMap::new(); for j in 0..ny - 1 { for i in 0..nx - 1 { let n = j * nx + i; let g = [n, n + 1, n + nx + 1, n + nx]; let s = g.map(|n| f[n]); if s.iter().all(|x| *x) || s.iter().all(|x| !*x) { continue; } let canh = [n * 2, (n + 1) * 2 + 1, (n + nx) * 2, n * 2 + 1];
        for a in 0..4 { if s[a] && !s[(a + 1) % 4] { for t in 1..4 { let b = (a + t) % 4; if !s[b] && s[(b + 1) % 4] { ke.insert(canh[a], canh[b]); break; } } } } } }
    let diem = |k: usize| { let (n, m) = (k / 2, k / 2 + if k % 2 == 0 { 1 } else { nx }); let (a, b) = (gt(n), gt(m)); let t = a / (a - b); (add(at(n), sub(at(m), at(n)), t), if d[n] < d[m] { ai[n] } else { ai[m] }) };
    let mut bien: Vec<(f32, Vec<P>, Vec<u32>)> = vec![]; while let Some(&dau) = ke.keys().min() { let (mut v, mut w) = (vec![], vec![]); let mut k = dau; while let Some(m) = ke.remove(&k) { let q = diem(k); v.push(q.0); w.push(q.1); k = m; } if v.len() > 2 { bien.push((dien_tich(&v), v, w)); } }
    bien.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs())); let s = bien.first()?.0.abs() * 2.0 - bien.iter().map(|b| b.0.abs()).sum::<f32>(); if s < 60.0 { return None; }
    let mut cham: Vec<u32> = bien.iter().flat_map(|b| b.2.iter().copied()).filter(|k| *k != NONE).collect(); cham.sort_unstable(); cham.dedup();
    // gộp nguồn của biên ngoài thành từng khúc, bỏ khúc quá ngắn ở góc
    let w = &bien[0].2; let mut khuc: Vec<(u32, usize)> = vec![]; for k in w { match khuc.last_mut() { Some(q) if q.0 == *k => q.1 += 1, _ => khuc.push((*k, 1)) } } if khuc.len() > 1 && khuc[0].0 == khuc[khuc.len() - 1].0 { let q = khuc.pop().unwrap(); khuc[0].1 += q.1; } let day = khuc.iter().any(|k| k.1 > 3); let mut quanh: Vec<u32> = khuc.iter().filter(|k| !day || k.1 > 2).map(|k| k.0).collect(); quanh.dedup(); while quanh.len() > 1 && quanh[0] == quanh[quanh.len() - 1] { quanh.pop(); }
    // chỗ sâu nhất bên trong
    let mut lop: Vec<usize> = (0..nx * ny).filter(|&n| f[n] && [n - 1, n + 1, n - nx, n + nx].iter().any(|m| !f[*m])).collect(); let mut con = f.clone(); for n in &lop { con[*n] = false; } let mut sau = lop.first().copied().unwrap_or(goc?); while !lop.is_empty() { sau = lop[lop.len() / 2]; let mut q = vec![]; for n in lop { for m in [n - 1, n + 1, n - nx, n + nx] { if con[m] { con[m] = false; q.push(m); } } } lop = q; }
    // đường nối tạm mà hai bên đều là màu thì thừa
    let co_mau = |p: P| { let (i, j) = (((p[0] - x0) / c).round(), ((p[1] - y0) / c).round()); i >= 0.0 && j >= 0.0 && (i as usize) < nx && (j as usize) < ny && f[j as usize * nx + i as usize] }; let ho = v.iter().filter(|s| s.2 == NOI).filter(|s| { let u = sub(s.1, s.0); let l = len(u).max(1e-3); let q = [-u[1] / l * (muc + c), u[0] / l * (muc + c)]; let m = add(s.0, u, 0.5); co_mau(add(m, q, 1.0)) && co_mau(add(m, q, -1.0)) }).map(|s| (s.0, s.1)).collect();
    Some(Loang { bien: bien.into_iter().map(|b| b.1).collect(), quanh, cham, s, sau: at(sau), ho })
}

/// Kết quả tô: hình sống mới, hoặc các vạch của một vật thường.
pub enum Them { Hinh(Geo), Net(Vec<Seg>) }
/// Điểm ẩn, dùng chung nếu đã có.
fn an(g: &mut Geo, k: K, i: [u32; 4], f: P, pen: Pen) -> u32 { let n = g.n.len(); let cu: Vec<bool> = g.n.iter().map(|n| n.vis).collect(); let q = g.push(k, i, f, pen); if q as usize == n { g.n[n].vis = false; } else { g.n[q as usize].vis = cu[q as usize]; } q }
fn ghi(g: &mut Geo, v: &Vung, i: [u32; 3], f: P, pen: Pen) -> u32 { let t = v.viet(); let k = g.tx.iter().position(|q| *q == t).unwrap_or_else(|| { g.tx.push(t); g.tx.len() - 1 }) as u32; g.push(K::To, [i[0], i[1], i[2], k], f, pen) }
/// Tô vùng kín quanh `w`. `r` là phần bảng đang nhìn thấy.
pub fn to_vung(b: &Board, w: P, r: Rect, pen: Pen) -> Option<Them> {
    let g0 = &*b.geo; let pos = g0.eval();
    if g0.has_space() { if let Some(v) = mat_khoi(g0, &pos, w) { let mut g = g0.clone(); let k = v.nut()[0]; let q = Geo::deps(&g.n[k as usize])[0]; ghi(&mut g, &v, [q; 3], [0.0; 2], pen); return Some(Them::Hinh(g)); } }
    let mut kq = None; for nho in [false, true] {
        let mut t = Tuong::bang(b, &r, &pos, nho); kq = loang(&t.v, w, r).filter(|k| k.s > 900.0 || nho).map(|k| (k, vec![])); let n = t.v.len();
        // nét kẻ ngang hình mà đầu nét hở một chút vẫn coi là đã chia đôi hình
        if let Some((k, _)) = &kq { t.v.extend(t.khe().iter().filter(|k| k.2 < 20.0).map(|k| (k.0, k.1, NOI))); if t.v.len() > n { if let Some(q) = loang(&t.v, w, r).filter(|q| q.s > 900.0 && q.s < k.s * 0.9) { kq = Some((q, vec![])); } } if kq.as_ref().is_some_and(|k| !k.0.cham.contains(&NOI)) { t.v.truncate(n); } }
        if kq.is_none() { let khe = t.khe();
            for m in [10.0, 20.0, 40.0] { t.v.truncate(n); t.v.extend(khe.iter().filter(|k| k.2 < m).map(|k| (k.0, k.1, NOI))); if let Some(k) = loang(&t.v, w, r) { let k = if k.ho.is_empty() { k } else { let h = k.ho.clone(); t.v.retain(|s| s.2 != NOI || !h.contains(&(s.0, s.1))); loang(&t.v, w, r).unwrap_or(k) }; kq = Some((k, vec![])); break; } } }
        if let Some(k) = &mut kq { k.1 = std::mem::take(&mut t.ng); break; }
    }
    let (k, ng) = kq?; if k.cham.iter().all(|c| *c != NOI && ng[*c as usize].0 != NONE) { if let Some(g) = song(g0, &pos, &k, &ng, pen) { return Some(Them::Hinh(g)); } }
    let mut o = vec![]; quet(&k.bien, [0.0; 2], &mut o); (!o.is_empty()).then_some(Them::Net(o))
}
/// Vùng chỉ gồm nét của hình sống: ghi lại cách dựng để kéo hình thì tô lại theo.
fn song(g0: &Geo, pos: &[P], k: &Loang, ng: &[(u32, u8)], pen: Pen) -> Option<Geo> {
    let gan = |v: &[Vec<P>]| { let s = v.iter().map(|q| dien_tich(q).abs()).enumerate().map(|(i, s)| if i == 0 { s } else { -s }).sum::<f32>(); let cv: f32 = k.bien.iter().map(|q| (0..q.len()).map(|i| dist(q[i], q[(i + 1) % q.len()])).sum::<f32>()).sum(); s > 0.0 && (s - k.s).abs() < k.s * 0.02 + cv * 2.2 };
    let mut g = g0.clone(); let q: Vec<(u32, u8)> = k.quanh.iter().map(|i| ng[*i as usize]).collect();
    if k.bien.len() == 1 { if let Some(v) = dinh(g0, &q, pos) { if gan(&[v]) { let a = Geo::deps(&g0.n[q[0].0 as usize])[0]; ghi(&mut g, &Vung::Canh(q), [a; 3], [0.0; 2], pen); return Some(g); } } }
    let mut nut: Vec<u32> = k.cham.iter().map(|i| ng[*i as usize].0).collect(); nut.sort_unstable(); nut.dedup(); let ax = g0.axes_of(nut[0]);
    let (i, f) = if ax != NONE && nut.iter().all(|n| g0.axes_of(*n) == ax) { ([ax; 3], g0.value(ax, k.sau, pos)) } else {
        let vao = |p: P| k.bien.iter().any(|v| v.iter().any(|q| dist(*q, p) < 6.0)); let mut c: Vec<u32> = (0..g0.n.len() as u32).filter(|&i| (g0.n[i as usize].k.is_point() && g0.n[i as usize].vis || nut.iter().any(|n| Geo::deps(&g0.n[*n as usize]).contains(&i))) && co(pos[i as usize]) && vao(pos[i as usize])).collect(); c.truncate(14);
        let mut best = (150.0, None); for x in 0..c.len() { for y in x + 1..c.len() { for z in y + 1..c.len() { let p = [c[x], c[y], c[z]]; let q = p.map(|i| pos[i as usize]); let s = cross(sub(q[1], q[0]), sub(q[2], q[0])).abs(); if s > best.0 { best = (s, Some(p)); } } } }
        if let Some(p) = best.1 { let q = p.map(|i| pos[i as usize]); let m = [(q[0][0] + q[1][0] + q[2][0]) / 3.0, (q[0][1] + q[1][1] + q[2][1]) / 3.0]; let m = if k.bien.iter().filter(|v| trong(v, m)).count() == 1 && k.bien[0].iter().all(|e| dist(*e, m) > 6.0) { m } else { k.sau }; let (u, w, e) = (sub(q[1], q[0]), sub(q[2], q[0]), sub(m, q[0])); let d = cross(u, w); (p, [cross(e, w) / d, cross(u, e) / d]) }
        else { let mut a: Vec<u32> = nut.iter().flat_map(|n| Geo::deps(&g0.n[*n as usize]).to_vec()).filter(|i| co(pos[*i as usize])).collect(); a.sort_unstable(); a.dedup(); let p = *a.first()?; let q = pos[p as usize]; let e = sub(k.sau, q); match a.iter().max_by(|x, y| dist(pos[**x as usize], q).total_cmp(&dist(pos[**y as usize], q))) { Some(&z) if dist(pos[z as usize], q) > 5.0 => { let u = sub(pos[z as usize], q); let l = dot(u, u); ([p, z, z], [dot(e, u) / l, cross(u, e) / l]) } _ => ([p; 3], e) } }
    };
    let id = ghi(&mut g, &Vung::Loang(nut), i, f, pen); gan(&bien(&g, &g.n[id as usize], pos)).then_some(g)
}
/// Mặt của khối dưới chỗ bấm. Nhiều mặt chồng lên nhau thì lấy mặt có tâm gần chỗ bấm nhất.
fn mat_khoi(g: &Geo, pos: &[P], w: P) -> Option<Vung> {
    let sp = g.space(); let mut best: Option<(f32, Vung)> = None; let mut xet = |v: &[P], q: Vung| { let s = dien_tich(v).abs(); if s < 300.0 || !trong(v, w) { return; } let n = v.len() as f32; let m = v.iter().fold([0.0; 2], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]); let e = dist(m, w) / s.sqrt(); if best.as_ref().is_none_or(|b| e < b.0) { best = Some((e, q)); } };
    for i in 0..g.n.len() as u32 { if g.n[i as usize].k == K::Cut && g.n[i as usize].vis { if let Some(v) = g.mat_cat(i, pos) { xet(&v, Vung::Cat(i)); } } }
    let s: Vec<(u32, u32, V, V, P, P)> = g.n.iter().enumerate().filter(|(_, n)| n.k == K::Seg && n.vis).filter_map(|(i, n)| { let (a, b) = (n.i[0] as usize, n.i[1] as usize); (sp.base[a] != NONE && sp.base[a] == sp.base[b] && vlen(vsub(sp.at[a], sp.at[b])) > 1.0 && co(pos[a]) && co(pos[b])).then(|| (i as u32, sp.base[a], sp.at[a], sp.at[b], pos[a], pos[b])) }).collect();
    let mut mp: Vec<(u32, V, f32)> = vec![];
    for x in 0..s.len() { for y in x + 1..s.len() { let (p, q) = (&s[x], &s[y]); if p.1 != q.1 || ![p.2, p.3].iter().any(|a| vlen(vsub(*a, q.2)) < 0.8 || vlen(vsub(*a, q.3)) < 0.8) { continue; }
        let (u, v) = (vsub(p.3, p.2), vsub(q.3, q.2)); let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; let l = vlen(n); if l < 0.02 * vlen(u) * vlen(v) { continue; } let n = [n[0] / l, n[1] / l, n[2] / l]; let e = vdot(n, p.2); if mp.iter().any(|m| m.0 == p.1 && (vdot(m.1, n).abs() > 0.9999) && (vdot(m.1, p.2) - m.2).abs() < 1.0) { continue; } mp.push((p.1, n, e));
        let nhom: Vec<(u32, P, P)> = s.iter().filter(|q| q.1 == p.1 && (vdot(n, q.2) - e).abs() < 1.0 && (vdot(n, q.3) - e).abs() < 1.0).map(|q| (q.0, q.4, q.5)).collect(); for (v, c) in o_kin(&nhom) { xet(&v, Vung::Canh(c.into_iter().map(|i| (i, 0)).collect())); }
    } }
    best.map(|b| b.1)
}
/// Các ô nhỏ nhất do những đoạn thẳng cùng mặt phẳng chia ra: đỉnh, và các đoạn đi quanh.
fn o_kin(s: &[(u32, P, P)]) -> Vec<(Vec<P>, Vec<u32>)> {
    let mut d: Vec<P> = vec![]; let mut so = |p: P| d.iter().position(|q| dist(*q, p) < 1.2).unwrap_or_else(|| { d.push(p); d.len() - 1 }); let mut ke: Vec<(usize, usize, u32)> = vec![];
    for (i, a) in s.iter().enumerate() { let u = sub(a.2, a.1); let l = len(u); if l < 1.0 { continue; } let mut t = vec![(0.0, a.1), (l, a.2)]; for (j, b) in s.iter().enumerate() { if i == j { continue; } let q = cross_pt(a.1, a.2, b.1, b.2); for q in [q, b.1, b.2] { if co(q) && dist_seg(q, a.1, a.2) < 0.8 && dist_seg(q, b.1, b.2) < 0.8 { t.push((dot(sub(q, a.1), u) / l, q)); } } } t.sort_by(|x, y| x.0.total_cmp(&y.0)); let v: Vec<usize> = t.iter().map(|q| so(q.1)).collect(); for w in v.windows(2) { if w[0] != w[1] && !ke.iter().any(|k| (k.0, k.1) == (w[0], w[1])) { ke.push((w[0], w[1], a.0)); ke.push((w[1], w[0], a.0)); } } }
    let goc = |a: usize, b: usize| { let u = sub(d[b], d[a]); u[1].atan2(u[0]) }; let mut da = vec![false; ke.len()]; let mut o = vec![];
    for i in 0..ke.len() { if da[i] { continue; } let (mut v, mut c, mut k) = (vec![], vec![], i); while !da[k] { da[k] = true; let (a, b, n) = ke[k]; v.push(d[a]); c.push(n); let t = goc(b, a); let Some(m) = (0..ke.len()).filter(|m| ke[*m].0 == b).min_by(|x, y| { let f = |m: usize| { let e = (goc(b, ke[m].1) - t).rem_euclid(std::f32::consts::TAU); if e < 1e-4 { 9.0 } else { e } }; f(*x).total_cmp(&f(*y)) }) else { break }; k = m; }
        // mặt ngoài quay ngược chiều, bỏ
        if dien_tich(&v) >= 0.0 { continue; } c.dedup(); while c.len() > 1 && c[0] == c[c.len() - 1] { c.pop(); } if c.len() > 2 { o.push((v, c)); } }
    o
}

// ---- tìm góc dưới chỗ bấm ----
/// Một đường thẳng có thể làm cạnh của góc. `n`: hai điểm của hình sống nằm trên nó; hệ trục là (nút trục, 1 hoặc 2).
#[derive(Clone)]
struct Vach { a: P, b: P, dai: bool, tay: bool, n: Option<[(u32, u8); 2]>, ax: u32, ch: u32 }
fn gap(v: &[P], eps: f32, o: &mut Vec<P>) { if v.len() > 2 { let (a, b) = (v[0], v[v.len() - 1]); let (k, e) = (1..v.len() - 1).map(|i| (i, dist_seg(v[i], a, b))).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap(); if e > eps { gap(&v[..=k], eps, o); gap(&v[k..], eps, o); return; } } o.push(v[v.len() - 1]); }
/// Viết tay hay lượn ở đỉnh góc: các khúc ngắn nằm giữa hai cạnh dài thì thay bằng giao điểm của hai cạnh đó.
fn bo_tron(q: &mut Vec<P>) {
    let mut i = 1; while i + 2 < q.len() {
        let l0 = dist(q[i - 1], q[i]); let (mut t, mut kq) = (0.0, None);
        for j in i + 1..q.len() - 1 { t += dist(q[j - 1], q[j]); let l1 = dist(q[j], q[j + 1]); if t > 110.0 || t > 0.6 * l0 { break; } if t > 0.6 * l1 { continue; }
            let re = |k: usize| cross(sub(q[k], q[k - 1]), sub(q[k + 1], q[k])); if (i..=j).any(|k| re(k) * re(i) <= 0.0) { break; } let (u, v) = (sub(q[i], q[i - 1]), sub(q[j], q[j + 1])); let x = cross_pt(q[i - 1], q[i], q[j], q[j + 1]);
            // hai cạnh phải thật sự gặp nhau ở phía đỉnh, không quá xa chỗ lượn
            if co(x) && dot(sub(x, q[i]), u) >= -0.01 && dot(sub(x, q[j]), v) >= -0.01 && dist(x, q[i]).max(dist(x, q[j])) < 1.5 * t + 10.0 { kq = Some((j, x)); } break; }
        if let Some((j, x)) = kq { q[i] = x; q.drain(i + 1..=j); } i += 1;
    }
}
fn vach(b: &Board, r: &Rect, pos: &[P]) -> Vec<Vach> {
    let g = &*b.geo; let nut: HashMap<u32, u32> = g.n.iter().enumerate().filter(|(_, n)| n.vis && n.item != NONE).map(|(i, n)| (n.item, i as u32)).collect(); let mut ids = vec![]; b.query(r, &mut ids); let mut o = vec![]; let mut ch = 0;
    for i in ids { let s = &b.strokes[i as usize]; if s.img != NONE || s.kind >= MARKER || s.count == 0 { continue; } let mut ax = NONE;
        if let Some(&k) = nut.get(&i) { let n = &g.n[k as usize]; let p = |k: usize| pos[n.i[k] as usize]; ax = g.axes_of(k); let mut put = |a: P, b: P, dai, n| if co(a) && co(b) && dist(a, b) > 1.0 { o.push(Vach { a, b, dai, tay: false, n: Some(n), ax, ch: NONE }) };
            match n.k { K::Seg => { put(p(0), p(1), false, [(n.i[0], 0), (n.i[1], 0)]); continue; } K::Half => { put(p(1), p(2), true, [(n.i[1], 0), (n.i[2], 0)]); continue; } K::Axes => { let q = pos[k as usize]; put(q, [q[0] + 55.0, q[1]], true, [(k, 0), (k, 1)]); put(q, [q[0], q[1] - 55.0], true, [(k, 0), (k, 2)]); continue; } K::Circle | K::Conic | K::Locus | K::Round => continue, q if !chan(q) => continue, _ => {} } }
        for v in chuoi(b.net(i)) { let l: f32 = v.windows(2).map(|w| dist(w[0], w[1])).sum(); if v.len() < 2 || l < 40.0 { continue; } let mut q = vec![v[0]]; gap(&v, 2.5 + 0.014 * l.min(900.0), &mut q); bo_tron(&mut q); let re = |i: usize| { let (x, y) = (sub(q[i], q[i - 1]), sub(q[i + 1], q[i])); cross(x, y).atan2(dot(x, y)).abs() };
            // gãy đều và nhẹ là đường cong, không phải các cạnh
            if q.len() > 4 && (1..q.len() - 1).all(|i| re(i) < 0.95) { continue; } ch += 1; for w in q.windows(2) { if dist(w[0], w[1]) > 30.0 { o.push(Vach { a: w[0], b: w[1], dai: false, tay: true, n: None, ax, ch }); } } } }
    o.truncate(500); o
}
#[derive(Clone)]
struct Tia { h: f32, l: f32, u: P, v: usize }
/// Tô góc có đỉnh gần `w` nhất mà `w` nằm giữa hai cạnh. Trả về hình mới và nút của hình quạt.
pub fn to_goc(b: &Board, w: P, r: Rect, co_: f32, pen: Pen) -> Option<(Geo, u32)> {
    let pos = b.geo.eval(); let v = vach(b, &r, &pos); let at = |x: &Vach, p: P| { let u = sub(x.b, x.a); let l = len(u); let u = [u[0] / l, u[1] / l]; (dot(sub(p, x.a), u), cross(u, sub(p, x.a)).abs(), l, u) }; let du = |x: &Vach| -> f32 { if x.tay { 18.0 } else { 1.5 } };
    let mut d: Vec<(f32, P)> = vec![]; for i in 0..v.len() { for j in i + 1..v.len() { let (x, y) = (&v[i], &v[j]); let q = cross_pt(x.a, x.b, y.a, y.b); if !co(q) { continue; } let s = du(x).max(du(y)); let ok = |x: &Vach| x.dai || { let (t, _, l, _) = at(x, q); t > -s && t < l + s }; let e = dist(q, w); if e < 1400.0 && ok(x) && ok(y) { d.push((e, q)); } } }
    d.sort_by(|a, b| a.0.total_cmp(&b.0)); let goc = (w[1], w[0]); let tau = std::f32::consts::TAU;
    for (e, o) in d { let a0 = (goc.0 - o[1]).atan2(goc.1 - o[0]); let mut t: Vec<Tia> = vec![];
        for (k, x) in v.iter().enumerate() { let (s, xa, l, u) = at(x, o); let m = if x.tay { 7.0 } else { 1.5 }; if xa > m || !x.dai && (s < -du(x) || s > l + du(x)) { continue; } let it = if x.tay { 20.0 } else { 3.0 }; for (l, u) in [(if x.dai { 2000.0 } else { s }, [-u[0], -u[1]]), (if x.dai { 2000.0 } else { l - s }, u)] { if l > it { t.push(Tia { h: (u[1].atan2(u[0]) - a0).rem_euclid(tau), l, u, v: k }); } } }
        if t.len() < 2 { continue; } t.sort_by(|a, b| a.h.total_cmp(&b.h)); let (x, y) = (t[0].clone(), t[t.len() - 1].clone()); let g = x.h + tau - y.h; if !(0.05..3.08).contains(&g) || e > x.l.max(y.l) * 1.03 { continue; }
        // hai nét đè lên cùng một cạnh: ưu tiên nét của hình dựng, rồi nét dài hơn
        let chon = |m: &Tia| t.iter().filter(|q| { let d = (q.h - m.h).abs(); d.min(tau - d) < 0.03 }).max_by(|a, b| (!v[a.v].tay, a.l).partial_cmp(&(!v[b.v].tay, b.l)).unwrap()).unwrap().clone(); let (x, y) = (chon(&y), chon(&x)); let (p, q) = (&v[x.v], &v[y.v]);
        // nét tay cong nhẹ ở chỗ hai khúc nối nhau thì không phải góc
        if p.tay && q.tay && p.ch == q.ch && g > 2.8 { continue; }
        if let Some(k) = goc_song(&b.geo, &pos, o, (p, x.u), (q, y.u), co_, pen) { return Some(k); }
        let mut h = (*b.geo).clone(); let ax = if p.ax != NONE { p.ax } else { q.ax }; let mut dat = |z: P| if ax != NONE { an(&mut h, K::Grid, [ax, 0, 0, 0], b.geo.value(ax, z, &pos), pen) } else { h.n.push(Node { k: K::Free, i: [0; 4], f: z, pen, line: 0, name: 0, item: NONE, vis: false }); h.n.len() as u32 - 1 };
        let i = [dat(add(o, x.u, x.l.min(900.0))), dat(o), dat(add(o, y.u, y.l.min(900.0)))]; let k = h.push(K::To, [i[0], i[1], i[2], NONE], [co_, TAY], pen); return Some((h, k));
    }
    None
}
fn goc_song(g0: &Geo, pos: &[P], o: P, x: (&Vach, P), y: (&Vach, P), r: f32, pen: Pen) -> Option<(Geo, u32)> {
    let (a, b) = (x.0.n?, y.0.n?); let mut g = g0.clone(); let mut nut = |q: (u32, u8)| match q.1 { 0 => q.0, k => { let o = g0.n[q.0 as usize].i[0]; an(&mut g, K::Off, [o, 0, 0, 0], if k == 1 { [55.0, 0.0] } else { [0.0, -55.0] }, pen) } }; let (a, b) = (a.map(&mut nut), b.map(&mut nut)); let po = g.eval();
    let v = match a.iter().chain(&b).find(|i| dist(po[**i as usize], o) < 1.0) { Some(i) => *i, None => an(&mut g, K::Inter, [a[0], a[1], b[0], b[1]], [0.0; 2], pen) }; let po = g.eval(); let q = po[v as usize]; if !co(q) || dist(q, o) > 2.0 { return None; } let _ = pos;
    let canh = |n: [u32; 2], u: P, dai: bool| { let f = |i: u32| dot(sub(po[i as usize], q), u); let (x, y) = (f(n[0]), f(n[1])); if !dai { let k = if x > y { n[0] } else { n[1] }; (k, 0) } else if x.abs() > y.abs() { (n[0], if x > 0.0 { 1 } else { 2 }) } else { (n[1], if y > 0.0 { 1 } else { 2 }) } };
    let ((i, s), (j, t)) = (canh(a, x.1, x.0.dai), canh(b, y.1, y.0.dai)); let k = g.push(K::To, [i, v, j, NONE], [r, (s + 4 * t) as f32], pen); let mut out = vec![]; build(&g, k, &g.eval(), &mut out); (!out.is_empty()).then_some((g, k))
}
/// Phần tô có sẵn ở đúng góc mà nút `id` vừa tô.
pub fn trung(g: &Geo, id: u32) -> Option<u32> {
    if g.n[id as usize].item != NONE { return Some(id); }
    let pos = g.eval(); let sp = g.has_space().then(|| g.space()); let q = quat(g, id, &pos, sp.as_ref())?; let u = |a: P| { let l = len(a).max(1e-6); [a[0] / l, a[1] / l] }; let gan = |a: P, b: P| dist(u(a), u(b)) < 0.05;
    (0..g.n.len() as u32).find(|&i| i != id && la_goc(&g.n[i as usize]) && g.n[i as usize].vis && g.n[i as usize].item != NONE && quat(g, i, &pos, sp.as_ref()).is_some_and(|k| dist(k.o, q.o) < 6.0 && (gan(k.a, q.a) && gan(k.b, q.b) || gan(k.a, q.b) && gan(k.b, q.a))))
}
/// Phần tô nằm ngay dưới `p`, nhỏ nhất trước: vật và nút của nó.
pub fn duoi(b: &Board, p: P) -> Vec<(u32, Option<u32>)> {
    let mut v = b.hit(p[0], p[1], 0.8); v.retain(|i| b.strokes[*i as usize].kind == TO); let s = |i: &u32| { let r = b.strokes[*i as usize].bbox; (r.x1 - r.x0) * (r.y1 - r.y0) }; v.sort_by(|x, y| s(x).total_cmp(&s(y))); v.into_iter().map(|i| (i, b.node_of(i))).collect()
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{stroke_from, Feel, Op, Pt, Xf, store::Lesson};
    const F: Feel = Feel { contrast: 0.5, direction: false, kind: 0 }; const PEN: Pen = Pen { color: 13, base: 3.0, feel: F }; const R: Rect = Rect { x0: 0.0, y0: 0.0, x1: 2500.0, y1: 2000.0 };
    fn tu(p: P) -> Snap { Snap::New(K::Free, [0; 4], p) }
    fn hinh(v: &[P], c: &[(usize, usize)]) -> Board { let mut g = Geo::default(); let i: Vec<u32> = v.iter().map(|p| g.push(K::Free, [0; 4], *p, PEN)).collect(); for (a, b) in c { g.seg(i[*a], i[*b], 0, PEN); } let mut b = Board::default(); b.set_geo(g, &[], Op::default()); b }
    fn muc(b: &mut Board, v: &[P]) { let mut p = vec![]; for w in v.windows(2) { let n = (dist(w[0], w[1]) / 6.0).ceil() as i32; for i in 0..=n { let t = i as f32 / n as f32; let k = p.len() as f32 * 0.09; p.push(Pt { x: w[0][0] + (w[1][0] - w[0][0]) * t + 1.5 * k.sin(), y: w[0][1] + (w[1][1] - w[0][1]) * t + 1.5 * (k * 1.3).cos(), p: 0.5 }); } } let s = stroke_from(&p, 3.0, F); b.add(0, 0, &s); }
    fn phu_kin(v: &[Seg]) -> f32 { v.iter().filter(|s| s.d[0] != 0.7).map(|s| dist(s.a, s.b) + 3.0).sum::<f32>() * BUOC }
    /// Diện tích phần tô của nút.
    fn s_nut(b: &Board, k: u32) -> f32 { let mut o = vec![]; build(&b.geo, k, &b.geo.eval(), &mut o); phu_kin(&o) }
    fn vung(b: &mut Board, w: P) -> Option<u32> { match to_vung(b, w, R, PEN)? { Them::Hinh(g) => { b.set_geo(g, &[], Op::default()); Some(b.geo.n.len() as u32 - 1) } Them::Net(v) => { b.add(13, TO, &v); None } } }
    fn gan(a: f32, b: f32, e: f32) { assert!((a - b).abs() < b * e, "{a} khác {b}"); }
    fn goc(b: &mut Board, w: P) -> Option<u32> { let (g, k) = to_goc(b, w, R, 66.0, PEN)?; b.set_geo(g, &[], Op::default()); Some(k) }
    fn mo_ta(b: &Board, k: u32) -> Vung { Vung::doc(&b.geo.tx[b.geo.n[k as usize].i[3] as usize]).unwrap() }

    #[test] fn a_plane_through_picked_points_follows_the_solid() {
        set_auto_name(false); let mut g = Geo::default(); let k = solid(&mut g, T::Pyr4, [400.0, 300.0], [1000.0, 900.0], PEN); let mut b = Board::default(); b.set_geo(g, &[], Op::default()); let g = b.geo.clone(); let v: Vec<u32> = (0..g.n.len() as u32).filter(|&i| g.n[i as usize].line == TOP).collect(); let e = g.n.iter().position(|n| n.k == K::Seg).unwrap() as u32; let c = Geo::deps(&g.n[e as usize]).to_vec();
        let at = |i: usize| Snap::At(v[i]); assert!(to_diem(&g, &[at(0), at(1)], None, PEN).is_none()); let (g1, t) = to_diem(&g, &[at(0), Snap::New(K::Mid, [c[0], c[1], 0, 0], [0.0; 2]), at(4)], None, PEN).unwrap(); b.set_geo(g1, &[], Op::default()); let s3 = s_nut(&b, t); assert!(s3 > 1000.0, "{s3}");
        // điểm thứ tư nới phần tô, xoay khối thì phần tô phải vẽ lại, Ctrl+Z về ba điểm
        let (g2, t2) = to_diem(&b.geo, &[at(2)], Some(t), PEN).unwrap(); assert_eq!(t, t2); let mut d = vec![false; g2.n.len()]; d[t as usize] = true; b.set_geo(g2, &d, Op::default()); assert_eq!(cac_diem(&b.geo, t).unwrap().len(), 4); let mut g3 = (*b.geo).clone(); let r = g3.drag(k, [0.0; 2], [120.0, 30.0]); assert!(g3.affected(&r)[t as usize]); b.undo(); assert_eq!(cac_diem(&b.geo, t).unwrap().len(), 3);
        // xóa hết khối thì phần tô mất theo
        let it: Vec<u32> = b.geo.n.iter().filter(|n| n.k == K::Seg && n.vis).map(|n| n.item).collect(); for i in &it { b.hide(*i); } b.commit_erase(it, vec![]); assert!(!b.geo.n[t as usize].vis);
        // chọn ở chỗ trống, chọn chéo thứ tự vẫn ra tứ giác kín
        let (g, t) = to_diem(&Geo::default(), &[tu([0.0, 0.0]), tu([300.0, 300.0]), tu([300.0, 0.0]), tu([0.0, 300.0])], None, PEN).unwrap(); let mut o = vec![]; build(&g, t, &g.eval(), &mut o); gan(phu_kin(&o), 90000.0, 0.08); let mut h = g.clone(); h.orphan(); assert!(h.n[t as usize].vis);
    }
    #[test] fn sector_sits_in_the_clicked_angle_and_follows() {
        let mut b = hinh(&[[400.0, 900.0], [1200.0, 900.0], [400.0, 300.0]], &[(0, 1), (1, 2), (2, 0)]); let k = goc(&mut b, [440.0, 860.0]).unwrap(); let n = b.geo.n[k as usize].clone(); assert_eq!(n.i[1], 0); gan(s_nut(&b, k), 66.0 * 66.0 * std::f32::consts::FRAC_PI_4, 0.12);
        // kéo đỉnh B xuống: góc thành tù, quạt đi theo
        let mut g = (*b.geo).clone(); let r = g.drag(1, [1200.0, 1500.0], [0.0; 2]); let d = g.affected(&r); assert!(d[k as usize]); b.set_geo(g, &d, Op::default()); let t = std::f32::consts::FRAC_PI_2 + (600.0f32 / 800.0).atan(); gan(s_nut(&b, k), 66.0 * 66.0 * t / 2.0, 0.12);
        // mỗi góc của tam giác đều nhận, bấm ra ngoài thì không
        let j = goc(&mut b, [1100.0, 1350.0]).unwrap(); assert_eq!(b.geo.n[j as usize].i[1], 1); assert!(to_goc(&b, [300.0, 960.0], R, 66.0, PEN).is_none());
    }
    #[test] fn rounded_handwritten_corner_uses_both_edges() {
        let mut b = Board::default(); let mut v = vec![[700.0, 200.0]]; for i in 0..=8 { let t = (180.0 - 11.25 * i as f32).to_radians(); v.push([735.0 + 35.0 * t.cos(), 665.0 + 35.0 * t.sin()]); } v.push([1150.0, 700.0]); muc(&mut b, &v); let k = goc(&mut b, [750.0, 650.0]).unwrap(); let o = b.geo.eval()[b.geo.n[k as usize].i[1] as usize]; assert!(dist(o, [700.0, 700.0]) < 20.0, "{o:?}"); gan(s_nut(&b, k), 66.0 * 66.0 * std::f32::consts::FRAC_PI_4, 0.2);
    }
    #[test] fn chord_with_a_small_gap_still_splits_the_region() {
        let mut b = hinh(&[[400.0, 400.0], [1000.0, 400.0], [1000.0, 1000.0], [400.0, 1000.0]], &[(0, 1), (1, 2), (2, 3), (3, 0)]); let k = vung(&mut b, [700.0, 500.0]).unwrap(); gan(s_nut(&b, k), 360000.0, 0.05);
        let mut b = hinh(&[[400.0, 400.0], [1000.0, 400.0], [1000.0, 1000.0], [400.0, 1000.0]], &[(0, 1), (1, 2), (2, 3), (3, 0)]); muc(&mut b, &[[402.0, 700.0], [984.0, 700.0]]); let n = b.segs.len(); assert!(vung(&mut b, [700.0, 500.0]).is_none()); gan(phu_kin(&b.segs[n..]), 180000.0, 0.08);
    }
    #[test] fn crossing_lines_give_four_angles() {
        let mut b = hinh(&[[300.0, 300.0], [900.0, 900.0], [300.0, 900.0], [900.0, 300.0]], &[(0, 1), (2, 3)]); let v: Vec<u32> = [[600.0, 540.0], [660.0, 600.0], [600.0, 660.0], [540.0, 600.0]].iter().map(|w| goc(&mut b, *w).unwrap()).collect(); for k in &v { assert_eq!(b.geo.n[b.geo.n[*k as usize].i[1] as usize].k, K::Inter); } assert_eq!(b.strokes.iter().filter(|s| s.alive && s.kind == TO).count(), 4);
        for (k, w) in v.iter().zip([[600.0, 560.0], [640.0, 600.0], [600.0, 640.0], [560.0, 600.0]]) { let d = duoi(&b, w); assert_eq!(d.len(), 1); assert_eq!(d[0].1, Some(*k)); }
    }
    #[test] fn angle_with_the_x_axis() {
        let mut g = Geo::default(); let ax = axes_at(&mut g, tu([800.0, 800.0]), [-300.0, -300.0], [300.0, 300.0], 55.0, [1.0, 1.0], PEN); let (p, q) = (g.push(K::Grid, [ax, 0, 0, 0], [1.0, 0.0], PEN), g.push(K::Grid, [ax, 0, 0, 0], [3.0, 2.0], PEN)); g.push(K::Half, [ax, p, q, 0], [0.0; 2], PEN); let mut b = Board::default(); b.set_geo(g, &[], Op::default());
        let k = goc(&mut b, [930.0, 780.0]).unwrap(); gan(s_nut(&b, k), 66.0 * 66.0 * std::f32::consts::FRAC_PI_8, 0.2); assert!(b.geo.n[k as usize].f[1] < TAY); let it = b.geo.n[k as usize].item; let x = b.strokes[it as usize].bbox.x0;
        let (_, _) = b.transform(&[it], Xf { k: 1.0, d: [100.0, 0.0] }, false, None); gan(b.strokes[b.geo.n[k as usize].item as usize].bbox.x0 - x, 100.0, 0.01);
    }
    #[test] fn hand_drawn_angle_and_region() {
        let mut b = Board::default(); muc(&mut b, &[[300.0, 800.0], [900.0, 806.0]]); muc(&mut b, &[[308.0, 790.0], [700.0, 400.0]]); let k = goc(&mut b, [380.0, 770.0]).unwrap(); assert!(b.geo.n[k as usize].f[1] >= TAY); gan(s_nut(&b, k), 66.0 * 66.0 * std::f32::consts::FRAC_PI_8, 0.2);
        assert!(vung(&mut b, [600.0, 700.0]).is_none()); assert!(to_vung(&b, [600.0, 700.0], R, PEN).is_none());
        // cạnh thứ ba hở mỗi đầu khoảng 9 đơn vị; chữ viết bên trong không làm hỏng vùng
        muc(&mut b, &[[708.0, 408.0], [896.0, 797.0]]); muc(&mut b, &[[600.0, 640.0], [620.0, 700.0], [640.0, 640.0]]); let n = b.strokes.len(); assert!(vung(&mut b, [560.0, 740.0]).is_none()); assert_eq!(b.strokes.len(), n + 1); let s = b.net(n as u32).to_vec(); gan(phu_kin(&s), 0.5 * 600.0 * 400.0, 0.06);
        assert_eq!(duoi(&b, [620.0, 655.0]).len(), 1); assert!(!b.undo().is_empty()); assert_eq!(duoi(&b, [620.0, 655.0]).len(), 0);
        // một nét khép kín, đầu cuối chưa chạm nhau
        let mut b = Board::default(); let v: Vec<P> = (0..=60).map(|i| { let t = i as f32 / 61.0 * std::f32::consts::TAU; [900.0 + 200.0 * t.cos(), 900.0 + 200.0 * t.sin()] }).collect(); muc(&mut b, &v); vung(&mut b, [900.0, 900.0]); gan(phu_kin(b.net(1)), 125600.0, 0.05);
        // chữ L viết liền một nét
        let mut b = Board::default(); muc(&mut b, &[[300.0, 300.0], [300.0, 700.0], [800.0, 700.0]]); assert!(goc(&mut b, [330.0, 670.0]).is_some());
    }
    #[test] fn regions_of_shapes_are_rebuilt_when_dragged() {
        // tam giác có trung tuyến: tô nửa bên trái
        let mut b = hinh(&[[400.0, 900.0], [1200.0, 900.0], [700.0, 300.0]], &[(0, 1), (1, 2), (2, 0)]); let mut g = (*b.geo).clone(); let m = g.push(K::Mid, [0, 1, 0, 0], [0.0; 2], PEN); g.seg(2, m, 1, PEN); b.set_geo(g, &[], Op::default());
        let k = vung(&mut b, [650.0, 700.0]).unwrap(); assert!(matches!(mo_ta(&b, k), Vung::Canh(ref v) if v.len() == 3)); gan(s_nut(&b, k), 120000.0, 0.03); let mut g = (*b.geo).clone(); let r = g.drag(2, [2000.0, 200.0], [0.0; 2]); let d = g.affected(&r); assert!(d[k as usize]); b.set_geo(g, &d, Op::default()); gan(s_nut(&b, k), 140000.0, 0.03);
        // đường tròn trong hình vuông: tô phần giữa, rồi tô hình tròn
        let mut b = hinh(&[[400.0, 400.0], [1000.0, 400.0], [1000.0, 1000.0], [400.0, 1000.0], [700.0, 700.0], [900.0, 700.0]], &[(0, 1), (1, 2), (2, 3), (3, 0)]); let mut g = (*b.geo).clone(); g.push(K::Circle, [4, 5, 0, 0], [0.0; 2], PEN); b.set_geo(g, &[], Op::default());
        let k = vung(&mut b, [430.0, 430.0]).unwrap(); gan(s_nut(&b, k), 360000.0 - 125664.0, 0.04); let k = vung(&mut b, [750.0, 700.0]).unwrap(); gan(s_nut(&b, k), 125664.0, 0.03); let mut g = (*b.geo).clone(); let r = g.drag(5, [800.0, 700.0], [0.0; 2]); let d = g.affected(&r); b.set_geo(g, &d, Op::default()); gan(s_nut(&b, k), 31416.0, 0.05);
        // phóng to cả hình thì phần tô to theo
        let it = b.geo.n[k as usize].item; b.transform(&[it], Xf { k: 2.0, d: [0.0; 2] }, false, None); gan(s_nut(&b, k), 125664.0, 0.05);
    }
    #[test] fn region_between_curve_and_axis() {
        let mut g = Geo::default(); let ax = axes_at(&mut g, tu([800.0, 800.0]), [-300.0, -300.0], [300.0, 300.0], 55.0, [1.0, 1.0], PEN); g.func(ax, "4 - x^2", 0, PEN).unwrap(); let mut b = Board::default(); b.set_geo(g, &[], Op::default()); let k = vung(&mut b, [840.0, 700.0]).unwrap(); let s = 16.0 / 3.0 * 55.0 * 55.0; gan(s_nut(&b, k), s, 0.06);
        let mut g = (*b.geo).clone(); let d = g.set_axes(ax, [900.0, 900.0], [500.0, 400.0, 1300.0, 1200.0], 80.0, [1.0, 1.0]); assert!(d[k as usize]); b.set_geo(g, &d, Op::default()); gan(s_nut(&b, k), 16.0 / 3.0 * 6400.0, 0.06);
    }
    #[test] fn faces_of_a_solid_turn_with_it() {
        let mut g = Geo::default(); make(&mut g, T::Pyr4, tu([500.0, 400.0]), tu([1000.0, 900.0]), 0, PEN); let mut b = Board::default(); b.set_geo(g, &[], Op::default()); let s = b.geo.space(); let mut n = 0; let ba = b.geo.n.iter().position(|n| n.k == K::Base).unwrap() as u32;
        let canh: Vec<(usize, usize)> = b.geo.n.iter().filter(|n| n.k == K::Seg).map(|n| (n.i[0] as usize, n.i[1] as usize)).collect(); let noi = |a: usize, c: usize| canh.contains(&(a, c)) || canh.contains(&(c, a)); let d: Vec<usize> = (0..b.geo.n.len()).filter(|i| s.base[*i] == ba && b.geo.n[*i].k.is_point()).collect(); let pos = b.geo.eval();
        for (i, &x) in d.iter().enumerate() { for (j, &y) in d.iter().enumerate().skip(i + 1) { for &z in &d[j + 1..] { if noi(x, y) && noi(y, z) && noi(x, z) { let m = [(pos[x][0] + pos[y][0] + pos[z][0]) / 3.0, (pos[x][1] + pos[y][1] + pos[z][1]) / 3.0]; let k = vung(&mut b, m).unwrap(); assert!(matches!(mo_ta(&b, k), Vung::Canh(ref v) if v.len() == 3), "{:?} {x} {y} {z} {canh:?} {pos:?}", mo_ta(&b, k)); let s = dien_tich(&[pos[x], pos[y], pos[z]]).abs(); gan(s_nut(&b, k), s, 0.08); n += 1; } } } } assert_eq!(n, 4);
        let mut g = (*b.geo).clone(); let r = g.drag(ba, [0.0; 2], [60.0, 20.0]); let d = g.affected(&r); assert!(d[b.geo.n.len() - 1]); let k = b.geo.n.len() as u32 - 1; let a = s_nut(&b, k); b.set_geo(g, &d, Op::default()); let c = s_nut(&b, k); assert!(c > 0.0 && (c - a).abs() > 1.0);
        // góc trong không gian là quạt dẹt
        let w = { let g = &b.geo; let p = g.eval(); let n = g.n.iter().find(|n| n.k == K::Seg).unwrap(); let (o, e) = (p[n.i[0] as usize], p[n.i[1] as usize]); let f = g.n.iter().filter(|m| m.k == K::Seg && m.i[0] == n.i[0] && m.i[1] != n.i[1] || m.k == K::Seg && m.i[1] == n.i[0]).map(|m| p[if m.i[0] == n.i[0] { m.i[1] } else { m.i[0] } as usize]).next().unwrap(); [o[0] + (e[0] + f[0] - 2.0 * o[0]) * 0.08, o[1] + (e[1] + f[1] - 2.0 * o[1]) * 0.08] }; let q = goc(&mut b, w); assert!(q.is_some());
    }
    #[test] fn erased_edges_and_saved_file() {
        let mut b = hinh(&[[400.0, 900.0], [1200.0, 900.0], [700.0, 300.0]], &[(0, 1), (1, 2), (2, 0)]); let k = vung(&mut b, [700.0, 700.0]).unwrap(); let a = goc(&mut b, [440.0, 880.0]).unwrap(); let mut l = Lesson::default(); l.pages[0].1 = b;
        let q = Lesson::parse(&l.full()).unwrap().0; assert!(!q.hurt); let c = &q.pages[0].1; assert_eq!(c.strokes.iter().filter(|s| s.alive && s.kind == TO).count(), 2); assert_eq!(mo_ta(c, k), mo_ta(&l.pages[0].1, k)); let mut b = std::mem::take(&mut l.pages[0].1);
        // phần tô nằm dưới các cạnh dù tô sau
        let mut v: Vec<u32> = (0..b.strokes.len() as u32).filter(|i| b.strokes[*i as usize].alive).collect(); b.xep(&mut v); assert!(v[..2].iter().all(|i| b.strokes[*i as usize].kind == TO)); assert_ne!(b.strokes[b.top_at([800.0, 899.0], 9.0).unwrap() as usize].kind, TO);
        let canh: Vec<u32> = b.geo.n.iter().filter(|n| n.k == K::Seg).map(|n| n.item).collect(); b.delete(&canh[..1]); assert!(b.geo.n[k as usize].vis && b.geo.n[a as usize].vis); b.delete(&canh[1..]); assert!(!b.geo.n[k as usize].vis && !b.geo.n[a as usize].vis); assert_eq!(b.alive, 0); b.undo(); b.undo(); assert_eq!(b.strokes.iter().filter(|s| s.alive && s.kind == TO).count(), 2);
    }
    #[test] fn broken_description_is_ignored() { let mut g = Geo::default(); let a = g.push(K::Free, [0; 4], [9.0, 9.0], PEN); for t in ["", "to-canh 1 2 99", "to-loang 0", "to-cat 0", "rác", "to-canh x"] { g.tx.push(t.into()); let k = g.tx.len() as u32 - 1; let id = g.push(K::To, [a, a, a, k], [1.0, 0.0], PEN); let mut o = vec![]; build(&g, id, &g.eval(), &mut o); assert!(o.is_empty()); mat(&g, id as usize); } g.push(K::To, [a, a, a, 77], [0.0; 2], PEN); g.affected(&[0]); }
}
