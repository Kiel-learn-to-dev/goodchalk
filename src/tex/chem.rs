//! Công thức cấu tạo viết bằng gói chemfig: mạch, nhánh, vòng, liên kết đơn, đôi, ba, nét nêm.
use super::tikz::{Label, Pic, Stroke};
use super::{commas, In, P as Tex, Sty};

type P2 = [f32; 2];
const LEN: f32 = 0.95;
/// Một cm trong hình ứng với 2,2 lần cỡ chữ, nhãn cao 0,84 cỡ chữ.
const CM: f32 = 0.84 / 2.2;
fn pol(a: f32, r: f32) -> P2 { let (s, c) = a.to_radians().sin_cos(); [r * c, r * s] }
fn add(a: P2, b: P2) -> P2 { [a[0] + b[0], a[1] + b[1]] }
fn mix(a: P2, b: P2, k: f32) -> P2 { [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k] }

/// Cụm nguyên tử viết liền, ví dụ `CH_2`: tâm và nửa bề rộng từng nguyên tử.
#[derive(Clone, Default)]
struct Grp { at: Vec<(P2, f32)> }
impl Grp { fn pick(&self, n: Option<usize>, last: bool) -> (P2, f32) { let k = n.map(|n| n.max(1) - 1).unwrap_or(if last { self.at.len() - 1 } else { 0 }); self.at[k.min(self.at.len() - 1)] } }
/// Vòng đang vẽ: số cạnh, hướng cạnh sắp vẽ, tâm.
#[derive(Clone, Copy)]
struct Ring { n: usize, dir: f32, mid: P2, left: usize, first: P2 }

struct C<'a> { s: Vec<char>, i: usize, t: &'a mut Tex, o: Pic, hook: Vec<(String, P2, f32)>, bad: bool, depth: usize }

impl C<'_> {
    fn peek(&self) -> Option<char> { self.s.get(self.i).copied() }
    fn bond(&self) -> bool { matches!(self.peek(), Some('-' | '=' | '~' | '>' | '<')) }
    fn group(&mut self, a: char, b: char) -> String { let mut d = 0; let s = self.i + 1; while let Some(c) = self.peek() { self.i += 1; if c == a { d += 1; } else if c == b { d -= 1; if d == 0 { return self.s[s..self.i - 1].iter().collect(); } } } self.bad = true; String::new() }
    /// Đọc cụm nguyên tử, tách theo chữ hoa như chemfig.
    fn atoms(&mut self) -> Vec<String> {
        let mut o: Vec<String> = vec![]; let mut hooks = vec![]; while let Some(c) = self.peek() { match c {
            '-' | '=' | '~' | '>' | '<' | '(' | ')' | '*' => break, '|' => { self.i += 1; o.push(String::new()); } '?' => { self.i += 1; let n = if self.peek() == Some('[') { self.group('[', ']') } else { String::new() }; hooks.push(n.split(',').next().unwrap_or("").to_string()); } '@' => { self.i += 1; if self.peek() == Some('{') { self.group('{', '}'); } }
            '!' => { self.bad = true; return o; } '[' => { self.group('[', ']'); }
            '^' | '_' => { self.i += 1; let mut t = String::from(c); if self.peek() == Some('{') { t += &format!("{{{}}}", self.group('{', '}')); } else if let Some(c) = self.peek() { self.i += 1; t.push(c); if c == '\\' { while let Some(c) = self.peek().filter(|c| c.is_ascii_alphabetic()) { t.push(c); self.i += 1; } } } match o.last_mut() { Some(l) => l.push_str(&t), None => o.push(t) } }
            '{' => { let g = self.group('{', '}'); match o.last_mut() { Some(l) if !l.is_empty() => l.push_str(&g), Some(l) => *l = g, None if g.is_empty() => {} None => o.push(g) } }
            '\\' => { self.i += 1; let mut n = String::new(); while let Some(c) = self.peek().filter(|c| c.is_ascii_alphabetic()) { n.push(c); self.i += 1; }
                match n.as_str() { "lewis" | "charge" | "Charge" | "chembelow" | "chemabove" | "Lewis" => { let a = if self.peek() == Some('[') { self.group('[', ']'); String::new() } else { String::new() }; let a2 = self.group('{', '}'); let b = self.group('{', '}'); let main = if n.starts_with("chem") { &a2 } else { &b }; let sup = if n == "chemabove" { b.clone() } else if n.eq_ignore_ascii_case("charge") { a2.split(['=', ':']).next_back().unwrap_or("").trim_start_matches("\\").replace("ominus", "-").replace("oplus", "+").replace(['$', '"', '|'], "") } else { a }; o.push(if matches!(sup.trim(), "+" | "-" | "2+" | "2-") { format!("{main}^{{{sup}}}") } else { main.clone() }); }
                    "color" | "textcolor" => { self.group('{', '}'); } "" => { self.i += 1; } _ => { let t = format!("\\{n} "); match o.last_mut() { Some(l) => l.push_str(&t), None => o.push(t) } } } }
            c if c.is_whitespace() => self.i += 1, c => { self.i += 1; if c.is_ascii_uppercase() && o.last() != Some(&String::new()) || o.is_empty() { o.push(c.into()); } else { o.last_mut().unwrap().push(c); } } } }
        for h in hooks { self.hook.push((h, [f32::NAN; 2], 0.0)); } o
    }
    fn ink(&mut self, l: Vec<P2>, dash: u8) { self.o.lines.push(Stroke { l, dash, hi: false }); }
    /// Đặt một cụm sao cho nguyên tử thứ `k` nằm tại `p`.
    fn put(&mut self, v: &[String], p: P2, k: usize) -> Grp {
        if v.is_empty() { self.hooked(p, 0.0); return Grp { at: vec![(p, 0.0)] }; } let k = k.min(v.len() - 1); let w: Vec<f32> = v.iter().map(|s| (crate::de::cong_thuc(&format!("${}$", tex(s)), 100.0).1[0] / 100.0 * CM).max(0.12)).collect();
        let tot: f32 = w.iter().sum(); let x0 = p[0] - w[..k].iter().sum::<f32>() - w[k] / 2.0; let mut at = vec![]; let mut x = x0; for w in &w { at.push(([x + w / 2.0, p[1]], w / 2.0)); x += w; }
        let m = self.t.mlist(&v.iter().map(|s| tex(s)).collect::<String>()); self.o.labels.push(Label { at: [x0 + tot / 2.0, p[1]], side: [0, 0], t: vec![In::Math(m, false)], frame: 4, hi: false }); self.hooked(at[at.len() - 1].0, at[at.len() - 1].1); Grp { at }
    }
    fn hooked(&mut self, p: P2, w: f32) { for k in 0..self.hook.len() { if self.hook[k].1[0].is_nan() { self.hook[k].1 = p; self.hook[k].2 = w; if let Some(j) = (0..k).find(|j| self.hook[*j].0 == self.hook[k].0) { let (a, b) = (self.hook[j].clone(), self.hook[k].clone()); self.join('-', (a.1, a.2), (b.1, b.2), None); } } } }
    /// Vẽ liên kết giữa hai nguyên tử, chừa chỗ cho chữ.
    fn join(&mut self, k: char, a: (P2, f32), b: (P2, f32), mid: Option<P2>) {
        let d = [b.0[0] - a.0[0], b.0[1] - a.0[1]]; let l = d[0].hypot(d[1]).max(1e-3); let u = [d[0] / l, d[1] / l]; let off = |w: f32| if w <= 0.0 { 0.0 } else { let (x, y) = (w + 0.07, 0.29); (x / u[0].abs().max(1e-3)).min(y / u[1].abs().max(1e-3)) };
        let (p, q) = (add(a.0, pol(d[1].atan2(d[0]).to_degrees(), off(a.1))), add(b.0, pol((-d[1]).atan2(-d[0]).to_degrees(), off(b.1)))); let n = [-u[1], u[0]]; let mv = |p: P2, k: f32| [p[0] + n[0] * k, p[1] + n[1] * k]; let g = 0.055;
        match (k, mid) {
            ('=', Some(m)) => { let c = mix(p, q, 0.5); let s = if (m[0] - c[0]) * n[0] + (m[1] - c[1]) * n[1] > 0.0 { 1.0 } else { -1.0 }; self.ink(vec![p, q], 0); let (e, f) = (if a.1 > 0.0 { 0.04 } else { 0.13 }, if b.1 > 0.0 { 0.04 } else { 0.13 }); self.ink(vec![mv(mix(p, q, e), s * g * 2.4), mv(mix(p, q, 1.0 - f), s * g * 2.4)], 0); }
            ('=', _) => for s in [g, -g] { self.ink(vec![mv(p, s), mv(q, s)], 0); }, ('~', _) => for s in [0.0, 0.1, -0.1] { self.ink(vec![mv(p, s), mv(q, s)], 0); },
            // nét nêm: đầu nhọn ở phía mắt nhìn vào trong mặt giấy
            ('>' | '<', _) => { let (p, q) = if k == '<' { (p, q) } else { (q, p) }; self.ink(vec![p, mv(q, 0.09), mv(q, -0.09), p], 0); for s in [0.045, 0.0, -0.045] { self.ink(vec![mix(p, q, 0.12), mv(q, s)], 0); } }
            (':' | ';', _) => { let (p, q) = if k == ':' { (p, q) } else { (q, p) }; for i in 1..=6 { let t = i as f32 / 6.0; let c = mix(p, q, t); self.ink(vec![mv(c, 0.1 * t), mv(c, -0.1 * t)], 0); } }
            (' ', _) => {} _ => self.ink(vec![p, q], 0),
        }
    }
    /// Đọc một mạch. `g` là cụm đứng trước, `dir` hướng của liên kết trước đó.
    fn chain(&mut self, mut g: Option<Grp>, mut dir: Option<f32>, mut ring: Option<Ring>, branch: Option<f32>) {
        self.depth += 1; if self.depth > 40 { self.bad = true; } if g.is_none() { let v = self.atoms(); g = Some(self.put(&v, [0.0; 2], 0)); } let mut g = g.unwrap(); let mut fresh = branch;
        while let Some(c) = self.peek() { if self.bad { break; } match c {
            ')' => break, '(' => { let s = self.group('(', ')'); let out = match ring { Some(r) => { let p = g.at[0].0; Some((p[1] - r.mid[1]).atan2(p[0] - r.mid[0]).to_degrees()) } None => None }; let (q, i) = (std::mem::replace(&mut self.s, s.chars().collect()), std::mem::take(&mut self.i)); if self.bond() || self.peek() == Some('*') || self.peek() == Some('[') { self.chain(Some(g.clone()), out.or(dir), None, out); } else { self.bad = true; } self.s = q; self.i = i; }
            '*' => { self.i += 1; let mut circle = false; if self.peek() == Some('*') { self.i += 1; circle = true; if self.peek() == Some('[') { self.group('[', ']'); } } let mut n = 0usize; while let Some(d) = self.peek().and_then(|c| c.to_digit(10)) { n = n * 10 + d as usize; self.i += 1; } if !(3..=12).contains(&n) || self.peek() != Some('(') { self.bad = true; break; }
                let s = self.group('(', ')'); let step = 360.0 / n as f32; let first = match dir { Some(t) => t - 90.0 + step / 2.0, None => if n == 6 { -30.0 } else { 0.0 } }; let p = g.at[g.at.len() - 1].0; let r = LEN * 0.9 / 2.0 / (step / 2.0).to_radians().sin(); let mid = add(p, pol(first + 90.0 - step / 2.0, r));
                if circle { self.ink((0..=48).map(|i| add(mid, pol(i as f32 * 7.5, r * 0.58))).collect(), 0); } let one = Grp { at: vec![g.at[g.at.len() - 1]] }; let (q, i) = (std::mem::replace(&mut self.s, s.chars().collect()), std::mem::take(&mut self.i)); self.chain(Some(one), None, Some(Ring { n, dir: first, mid, left: n, first: p }), None); self.s = q; self.i = i; }
            '-' | '=' | '~' | '>' | '<' => {
                self.i += 1; let mut k = c; if matches!(c, '>' | '<') && matches!(self.peek(), Some(':' | '|')) { if self.peek() == Some(':') { k = if c == '<' { ':' } else { ';' }; } self.i += 1; } while matches!(self.peek(), Some('^' | '_')) { self.i += 1; } let o = if self.peek() == Some('[') { self.group('[', ']') } else { String::new() }; let o = commas(&o); let f = |k: usize| o.get(k).map(|s| s.trim()).filter(|s| !s.is_empty()); let mut a = match (&ring, fresh) { (Some(r), _) => r.dir, (_, Some(b)) => b, _ => if branch.is_some() { dir.unwrap_or(0.0) } else { 0.0 } };
                if ring.is_none() { if let Some(s) = f(0) { let v = |s: &str| s.trim().parse::<f32>().ok(); let r = if let Some(q) = s.strip_prefix("::") { v(q).map(|q| dir.unwrap_or(0.0) + q) } else if let Some(q) = s.strip_prefix(':') { v(q) } else { v(s).map(|q| q * 45.0) }; match r { Some(r) => a = r, None => { self.bad = true; break; } } } }
                if o.iter().any(|s| s.contains("draw=none")) { k = ' '; } let len = f(1).and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0) * LEN * if ring.is_some() { 0.9 } else { 1.0 }; let n = |k: usize| f(k).and_then(|s| s.parse::<usize>().ok()); let turn = ((a + 540.0).rem_euclid(360.0) - 180.0).abs(); let fwd = turn < 89.0;
                let from = g.pick(n(2), fwd); let mut to = add(from.0, pol(a, len)); fresh = None;
                if let Some(r) = &mut ring { r.left = r.left.saturating_sub(1); r.dir += 360.0 / r.n as f32; if r.left == 0 { to = r.first; let end = self.ring_start(to); self.join(k, from, end, Some(r.mid)); break; } }
                let v = self.atoms(); let at = n(3).map(|k| k.max(1) - 1).unwrap_or(if fwd || turn < 91.0 { 0 } else { v.len().max(1) - 1 });
                // chữ dài nằm ngang thì đẩy ra để liên kết không bị nuốt mất
                if ring.is_none() && turn.min(180.0 - turn) < 80.0 && !v.is_empty() { let w = |s: &String| crate::de::cong_thuc(&format!("${}$", tex(s)), 100.0).1[0] / 200.0 * CM; let need = from.1 + w(&v[at.min(v.len() - 1)]) + 0.14 + 0.42 * len / LEN; let c = a.to_radians().cos().abs(); if c > 0.94 && len < need { to = add(from.0, pol(a, need)); } }
                g = self.put(&v, to, at); let e = g.at[at.min(g.at.len() - 1)]; self.join(k, from, e, ring.map(|r| r.mid)); dir = Some(a);
            }
            _ => { let v = self.atoms(); if !v.is_empty() || !self.bond() { self.bad = true; } }
        } }
        self.depth -= 1;
    }
    fn ring_start(&self, p: P2) -> (P2, f32) { let near = self.o.labels.iter().any(|l| (l.at[1] - p[1]).abs() < 0.01 && (l.at[0] - p[0]).abs() < 0.6); (p, if near { 0.16 } else { 0.0 }) }
}
/// Nguyên tử viết đứng, chỉ số giữ nguyên.
fn tex(s: &str) -> String { let mut o = String::new(); let mut w = String::new(); let mut skip = 0; let c: Vec<char> = s.chars().collect(); let mut i = 0; while i < c.len() { let q = c[i]; if q == '\\' { while i < c.len() && (i == 0 || c[i] == '\\' || c[i].is_ascii_alphabetic()) { o.push(c[i]); i += 1; } o.push(' '); continue; } if q == '{' { skip += 1; } if q == '}' { skip -= 1; } if q.is_alphabetic() && skip == 0 { w.push(q); } else { if !w.is_empty() { o += &format!("\\text{{{w}}}"); w.clear(); } o.push(q); } i += 1; } if !w.is_empty() { o += &format!("\\text{{{w}}}"); } o }

/// Dựng hình của `\chemfig{...}`. None nếu có cú pháp chưa hiểu.
pub(super) fn read(t: &mut Tex, raw: &str) -> Option<Pic> {
    let mut c = C { s: raw.trim().chars().collect(), i: 0, t, o: Pic { run: true, ..Default::default() }, hook: vec![], bad: false, depth: 0 }; if c.peek() == Some('[') { c.group('[', ']'); } c.chain(None, None, None, None);
    let fine = !c.bad && c.i >= c.s.len() && c.o.lines.iter().flat_map(|l| &l.l).chain(c.o.labels.iter().map(|l| &l.at)).all(|p| p[0].is_finite() && p[1].is_finite()); if fine && !(c.o.lines.is_empty() && c.o.labels.is_empty()) { Some(c.o) } else { None }
}
/// Mạch thẳng không nhánh, không góc: viết như công thức thu gọn.
pub(super) fn plain(raw: &str) -> Option<String> { if raw.contains(['(', '*', '[', '?', '<', '>', '\\', '!', '@']) { None } else { Some(raw.replace('_', "").replace('~', "#").replace(['|', '{', '}'], "")) } }

impl Tex {
    pub(super) fn chemfig(&mut self, raw: &str) {
        if let Some(s) = plain(raw) { let m = self.ce(&s); self.cur.push(In::Math(m, false)); return; }
        match if self.depth > 40 { None } else { read(self, raw) } { Some(p) => self.cur.push(In::Pic(p)), None => { self.d.unknown.insert("\\chemfig".into()); let s: String = raw.chars().filter(|c| c.is_alphanumeric() || "-=#()".contains(*c)).collect(); self.cur.push(In::Word(s, Sty::default())); } }
    }
    /// Sơ đồ phản ứng: các chất nối bằng `\arrow`.
    pub(super) fn scheme(&mut self, raw: &str) {
        let r = raw.replace("\\+", " $+$ "); let mut o = String::new(); let mut s = &r[..]; while let Some(i) = s.find("\\arrow") { o.push_str(&s[..i]); let mut q = self.sub(&s[i + 6..]); if q.peek() == Some('(') { q.group('(', ')'); } let a = q.try_arg().unwrap_or_default(); q.opt(); let k = q.i; let a = if a.contains('-') || a.contains('<') { a } else { "->".into() }; o += &format!(" \\ce{{{a}}} "); let rest = &s[i + 6..]; let b = rest.char_indices().nth(k).map_or(rest.len(), |x| x.0); s = &rest[b..]; } o.push_str(s); self.run(&o);
    }
}
