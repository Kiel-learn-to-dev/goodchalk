//! Hệ bất phương trình bậc nhất hai ẩn: đọc chữ gõ vào, đặt lên hệ trục, gạch bỏ phần loại.
//! Mỗi vùng chỉ bị gạch một lượt, nên miền nghiệm là chỗ duy nhất còn sạch.
use crate::geo::*;

/// a·x + b·y (dấu) c. `op`: -1 là bé hơn, 1 là lớn hơn, 0 là bằng. `eq`: có dấu bằng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bpt { pub a: f32, pub b: f32, pub c: f32, pub op: i8, pub eq: bool }

/// Một vế: biểu thức bậc nhất của x, y, có ngoặc, phân số và căn của số. Trả về hệ số x, y và số tự do.
pub fn side(s: &str) -> Option<[f64; 3]> {
    struct D { c: Vec<char>, i: usize } type V = [f64; 3];
    fn so(v: V) -> Option<f64> { (v[0] == 0.0 && v[1] == 0.0).then_some(v[2]) }
    impl D {
        fn p(&self) -> char { self.c.get(self.i).copied().unwrap_or('\0') } fn eat(&mut self, c: char) -> bool { let q = self.p() == c; self.i += q as usize; q }
        fn sum(&mut self) -> Option<V> { let mut a = self.sign()?; loop { let k = if self.eat('+') { 1.0 } else if self.eat('-') { -1.0 } else { return Some(a); }; let b = self.prod()?; for i in 0..3 { a[i] += k * b[i]; } } }
        fn sign(&mut self) -> Option<V> { if self.eat('-') { return self.prod().map(|v| v.map(|x| -x)); } self.eat('+'); self.prod() }
        fn prod(&mut self) -> Option<V> { let mut a = self.pow()?; loop {
            if self.eat('/') { let d = if self.eat('-') { -so(self.pow()?)? } else { so(self.pow()?)? }; if d == 0.0 { return None; } a = a.map(|x| x / d); continue; }
            let sao = self.eat('*'); if !sao && !matches!(self.p(), 'x' | 'y' | '(' | '√' | 'π') { return Some(a); } let b = self.pow()?; a = if let Some(k) = so(a) { b.map(|x| k * x) } else { let k = so(b)?; a.map(|x| k * x) }; } }
        fn pow(&mut self) -> Option<V> { let a = self.atom()?; if !self.eat('^') { return Some(a); } let n = so(self.atom()?)?; if n == 1.0 { return Some(a); } let v = so(a)?.powf(n); v.is_finite().then_some([0.0, 0.0, v]) }
        fn atom(&mut self) -> Option<V> { let s = self.i; while self.p().is_ascii_digit() || self.p() == '.' { self.i += 1; } if self.i > s { return self.c[s..self.i].iter().collect::<String>().parse().ok().map(|v| [0.0, 0.0, v]); }
            if self.eat('x') { return Some([1.0, 0.0, 0.0]); } if self.eat('y') { return Some([0.0, 1.0, 0.0]); } if self.eat('π') { return Some([0.0, 0.0, std::f64::consts::PI]); } if self.eat('√') { let v = so(self.atom()?)?; return (v >= 0.0).then_some([0.0, 0.0, v.sqrt()]); } if self.eat('(') { let v = self.sum()?; return self.eat(')').then_some(v); } None }
    }
    let mut d = D { c: s.chars().collect(), i: 0 }; let v = d.sum()?; (d.i == d.c.len()).then_some(v)
}
/// Đọc một dòng, nhận cả dạng kẹp như 0 ≤ x ≤ 4. Lỗi thì trả lời nhắc cho người gõ.
fn line(s: &str) -> Result<Vec<Bpt>, &'static str> {
    let s: String = s.to_lowercase().replace("<=", "≤").replace("=<", "≤").replace(">=", "≥").replace("=>", "≥").replace(',', ".").replace(['−', '–'], "-").replace('·', "*").chars().filter(|c| !c.is_whitespace()).collect();
    let (mut parts, mut ops, mut last) = (vec![], vec![], 0);
    for (i, c) in s.char_indices() { if "≤≥<>=".contains(c) { parts.push(&s[last..i]); ops.push(c); last = i + c.len_utf8(); } } parts.push(&s[last..]);
    if ops.is_empty() { return Err("thiếu dấu ≤, ≥, < hoặc >"); }
    let v: Vec<[f32; 3]> = parts.iter().map(|p| side(p).map(|v| v.map(|x| x as f32))).collect::<Option<_>>().ok_or("chưa đọc được, ví dụ đúng: 2x + 3y ≤ 6")?; let mut o = vec![];
    for (i, c) in ops.iter().enumerate() { let (l, r) = (v[i], v[i + 1]); let q = Bpt { a: l[0] - r[0], b: l[1] - r[1], c: r[2] - l[2], op: match c { '≤' | '<' => -1, '=' => 0, _ => 1 }, eq: !matches!(c, '<' | '>') }; if q.a == 0.0 && q.b == 0.0 { return Err("cần có x hoặc y"); } o.push(q); }
    Ok(o)
}
/// Đọc cả hệ: mỗi dòng hoặc mỗi dấu chấm phẩy là một bất phương trình.
pub fn parse(t: &str) -> Result<Vec<Bpt>, String> {
    let mut o = vec![]; for (i, l) in t.split(['\n', ';']).map(str::trim).filter(|l| !l.is_empty()).enumerate() { o.extend(line(l).map_err(|e| format!("Dòng {}: {e}", i + 1))?); }
    if o.is_empty() { Err("Gõ mỗi dòng một bất phương trình".into()) } else { Ok(o) }
}
fn meet(p: &Bpt, q: &Bpt) -> Option<P> { let d = p.a * q.b - q.a * p.b; if d.abs() < 1e-6 { None } else { Some([(p.c * q.b - q.c * p.b) / d, (p.a * q.c - q.a * p.c) / d]) } }
/// Vạch chia tròn số: 1, 2, 5, 10, 20... sao cho không quá `n` vạch.
fn nice(span: f32, n: f32) -> f32 { let r = (span / n).max(1e-6); let m = 10f32.powf(r.log10().floor()); for k in [1.0, 2.0, 5.0, 10.0] { if k * m >= r * 0.999 { return k * m; } } 10.0 * m }

/// Vẽ cả hệ. Có sẵn hệ trục thì vẽ tiếp vào đó, chưa có thì dựng hệ trục vừa đủ thấy miền nghiệm quanh `mid`.
pub fn draw(g: &mut Geo, v: &[Bpt], axes: Option<u32>, mid: P, mode: u8, pen: Pen) -> u32 {
    let ax = axes.unwrap_or_else(|| {
        let mut p: Vec<P> = vec![[0.0; 2]]; for (i, q) in v.iter().enumerate() { if q.a != 0.0 { p.push([q.c / q.a, 0.0]); } if q.b != 0.0 { p.push([0.0, q.c / q.b]); } for r in &v[..i] { p.extend(meet(q, r)); } }
        // đỉnh thật sự của miền nghiệm luôn phải thấy; điểm cắt xa tít thì bỏ
        let ok = |p: &P| v.iter().all(|q| { let e = q.a * p[0] + q.b * p[1] - q.c; e * q.op as f32 >= -1e-3 * (q.c.abs() + 1.0) });
        let core: Vec<P> = p.iter().copied().filter(ok).collect(); let r = |i: usize| core.iter().chain(&p[..1]).map(|p| p[i].abs()).fold(0.0, f32::max); let lim = [r(0).max(1.0) * 2.5, r(1).max(1.0) * 2.5];
        let far = core.len() > 1; p.retain(|p| ok(p) || !far || (p[0].abs() <= lim[0] && p[1].abs() <= lim[1]));
        let (mut lo, mut hi) = ([0.0f32; 2], [0.0f32; 2]); for p in &p { for i in 0..2 { lo[i] = lo[i].min(p[i]); hi[i] = hi[i].max(p[i]); } }
        let mut st = [nice(hi[0] - lo[0], 11.0), nice(hi[1] - lo[1], 9.0)]; for i in 0..2 { if hi[i] - lo[i] >= 2.0 { st[i] = st[i].max(1.0); } } let (a, b) = (st[0].min(st[1]), st[0].max(st[1])); if b / a < 4.9 { st = [b, b]; } if hi[0] - lo[0] < 1e-6 { st[0] = st[1]; }
        let t = |x: f32, i: usize, up: bool| { let k = x / st[i]; if up { (k + 1.6).ceil() } else { (k - 1.6).floor() } }; let (x0, x1, y0, y1) = (t(lo[0], 0, false), t(hi[0], 0, true).max(3.0), t(lo[1], 1, false), t(hi[1], 1, true).max(3.0));
        let u = if (x1 - x0).max(y1 - y0) <= 9.0 { 82.5 } else { 55.0 }; let g55 = |x: f32| (x / 55.0).round() * 55.0; let o = [g55(mid[0] - (x0 + x1) / 2.0 * u), g55(mid[1] + (y0 + y1) / 2.0 * u).max(y1 * u + 30.0)];
        axes_at(g, Snap::New(K::Free, [0; 4], o), [x0 * u, -y1 * u], [x1 * u, -y0 * u], u, st, pen)
    });
    let st = g.steps(ax);
    for q in v {
        // hai điểm để kẻ đường: giao với hai trục, như cách làm trong bài giảng
        let (p, r) = if q.a == 0.0 { ([0.0, q.c / q.b], [st[0] * 2.0, q.c / q.b]) } else if q.b == 0.0 { ([q.c / q.a, 0.0], [q.c / q.a, st[1] * 2.0]) } else if q.c == 0.0 { let k = -q.a / q.b; let mut x = st[0]; for n in 1..=4 { let y = k * st[0] * n as f32 / st[1]; if (y - y.round()).abs() < 1e-3 { x = st[0] * n as f32; break; } } ([0.0, 0.0], [x, k * x]) } else { ([0.0, q.c / q.b], [q.c / q.a, 0.0]) };
        let (i, j) = (g.push(K::Grid, [ax, 0, 0, 0], p, pen), g.push(K::Grid, [ax, 0, 0, 0], r, pen)); let h = g.push(K::Half, [ax, i, j, 0], [0.0; 2], pen); g.n[h as usize].line = !q.eq as u8;
        if q.op == 0 { continue; }
        // phía loại, tính theo chiều i sang j trên màn hình (trục y hướng xuống)
        let n = [q.a * q.op as f32, q.b * q.op as f32]; let d = [(r[0] - p[0]) / st[0], -(r[1] - p[1]) / st[1]]; let bad = [-n[0] * st[0], n[1] * st[1]]; let s = if d[0] * bad[1] - d[1] * bad[0] > 0.0 { 1.0 } else { -1.0 };
        strike(g, h, s, mode, pen);
    }
    ax
}

#[cfg(test)]
mod tests {
    use super::*; use crate::{Feel, Seg};
    const PEN: Pen = Pen { color: 13, base: 3.0, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn reads_what_a_teacher_types() {
        let one = |s: &str| parse(s).unwrap()[0]; let b = |a: f32, b: f32, c: f32, op: i8, eq: bool| Bpt { a, b, c, op, eq };
        assert_eq!(one("2x + 3y <= 6"), b(2.0, 3.0, 6.0, -1, true)); assert_eq!(one("x>=0"), b(1.0, 0.0, 0.0, 1, true)); assert_eq!(one("-x+y<4"), b(-1.0, 1.0, 4.0, -1, false)); assert_eq!(one("y ≤ 1/2x + 3"), b(-0.5, 1.0, 3.0, -1, true));
        assert_eq!(one("X − 2Y > −4"), b(1.0, -2.0, -4.0, 1, false)); assert_eq!(one("x/2 + 0,5y ≥ 1"), b(0.5, 0.5, 1.0, 1, true)); assert_eq!(one("3 ≥ x"), b(-1.0, 0.0, -3.0, 1, true));
        assert_eq!(one("((1)/(2))x+((y-1)/(4))≤√(4)"), b(0.5, 0.25, 2.25, -1, true)); assert_eq!(one("2(x-1)>3y"), b(2.0, -3.0, 2.0, 1, false)); assert!(parse("x*y<1").is_err() && parse("x^2<1").is_err() && parse("x/(□)<1").is_err()); assert_eq!(parse("0 <= x <= 4; y > 0").unwrap().len(), 3); for bad in ["2x+3y", "x ? 3", "2 > 1", "", "x++y<3", "x 2 y < 1"] { assert!(parse(bad).is_err(), "{bad}"); }
    }
    /// Rải điểm khắp hệ trục: điểm nào không thỏa thì phải có nét gạch gần đó, điểm thỏa thì sạch.
    #[test] fn strikes_out_exactly_the_wrong_part() {
        for t in ["x+y<=4\nx>=0\ny>=0", "2x+3y<=6;x-2y<2", "x-y>=0; x+y>-2; x<=5", "x+y<=400;x>=0;y>=0;2x+y<=600", "x<=10;y<=400;x>=0;y>=0;40x+y<=500"] { for mode in [0, 1] {
            let v = parse(t).unwrap(); let mut g = Geo::default(); let ax = draw(&mut g, &v, None, [900.0, 900.0], mode, PEN); let pos = g.eval(); let mut s: Vec<Seg> = vec![]; for i in 0..g.n.len() { if g.n[i].k == K::Hatch { g.build(i as u32, &pos, &mut s); } } assert!(s.len() < 4000, "{}", s.len());
            let (f, st) = (g.frame(ax, &pos), g.steps(ax)); let (mut inside, mut out) = (0, 0); let o = pos[g.n[ax as usize].i[0] as usize]; let u = g.n[ax as usize].f[0];
            for i in 1..40 { for j in 1..40 { let p = [f[0] + (f[2] - f[0]) * i as f32 / 40.0, f[1] + (f[3] - f[1]) * j as f32 / 40.0]; let (x, y) = ((p[0] - o[0]) / u * st[0], (o[1] - p[1]) / u * st[1]);
                let e: Vec<f32> = v.iter().map(|q| (q.a * x + q.b * y - q.c) * q.op as f32 / (q.a * st[0]).hypot(q.b * st[1]) * u).collect(); if e.iter().any(|e| e.abs() < 9.0) { continue; } let good = e.iter().all(|e| *e > 0.0);
                let d = s.iter().map(|s| crate::dist_seg(p, s.a, s.b)).fold(1e9, f32::min); if good { inside += 1; assert!(d > 4.0, "{t}: gạch nhầm ({x}, {y})"); } else if mode == 0 { out += 1; assert!(d < 24.0, "{t}: sót ({x}, {y}) {d}"); } } }
            assert!(inside > 10, "{t}: miền nghiệm quá nhỏ {inside}"); assert!(mode == 1 || out > 100);
        } }
    }
    #[test] fn corners_of_the_region() {
        let mut g = Geo::default(); let v = parse("x+y<=4;x>=0;y>=0;x<=3").unwrap(); let ax = draw(&mut g, &v, None, [900.0, 900.0], 0, PEN); let c = corners(&mut g, ax, PEN); let pos = g.eval();
        let mut q: Vec<(i32, i32)> = c.iter().map(|&i| { let v = g.value(ax, pos[i as usize], &pos); (v[0].round() as i32, v[1].round() as i32) }).collect(); q.sort(); assert_eq!(q, [(0, 0), (0, 4), (3, 0), (3, 1)]);
    }
    #[test] fn dragging_an_end_moves_the_hatching() {
        let mut g = Geo::default(); let v = parse("x+y<=4;x>=0").unwrap(); draw(&mut g, &v, None, [900.0, 900.0], 0, PEN); let i = g.n.iter().position(|n| n.k == K::Grid).unwrap() as u32; let p = g.eval()[i as usize]; let r = g.drag(i, [p[0] + 4.0, p[1] - 57.0], [0.0; 2]); let d = g.affected(&r);
        assert!((g.n[i as usize].f[1] - 5.0).abs() < 0.6 && g.n[i as usize].f[0].abs() < 0.1); assert_eq!(g.n.iter().zip(&d).filter(|(n, d)| n.k == K::Hatch && **d).count(), 2);
    }
}
