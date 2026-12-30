//! Ô gõ của phần tọa độ phẳng: mỗi dòng một điểm, vectơ, đường, hay một phép dựng.
//! Tên chỉ có khi người gõ tự đặt, ví dụ `A(1; 2)`, `d: 2x - y + 3 = 0`, `(E): x^2/25 + y^2/9 = 1`.
use crate::{geo::*, oxy::{self, *}, Feel};

/// Đa thức bậc hai theo x, y cùng số hạng bậc nhất của t: 1, x, y, x², xy, y², t.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Da([f64; 7]);
impl Da {
    fn so(v: f64) -> Da { let mut c = [0.0; 7]; c[0] = v; Da(c) }
    fn bien(i: usize) -> Da { let mut c = [0.0; 7]; c[i] = 1.0; Da(c) }
    fn cong(self, o: Da, k: f64) -> Da { let mut c = self.0; for i in 0..7 { c[i] += k * o.0[i]; } Da(c) }
    fn hang(&self) -> Option<f64> { self.0[1..].iter().all(|v| *v == 0.0).then_some(self.0[0]) }
    fn nhan(self, o: Da) -> Option<Da> {
        if let Some(k) = self.hang() { return Some(Da(o.0.map(|v| v * k))); } if let Some(k) = o.hang() { return Some(Da(self.0.map(|v| v * k))); }
        let (a, b) = (self.0, o.0); if a[3..].iter().chain(&b[3..]).any(|v| *v != 0.0) { return None; } Some(Da([a[0] * b[0], a[0] * b[1] + a[1] * b[0], a[0] * b[2] + a[2] * b[0], a[1] * b[1], a[1] * b[2] + a[2] * b[1], a[2] * b[2], 0.0]))
    }
}
struct Bt<'a> { c: &'a [char], i: usize }
impl Bt<'_> {
    fn peek(&self) -> char { self.c.get(self.i).copied().unwrap_or('\0') }
    fn eat(&mut self, c: char) -> bool { if self.peek() == c { self.i += 1; true } else { false } }
    fn tong(&mut self, sau: u8) -> Option<Da> { if sau == 0 { return None; } let mut a = self.tich(sau)?; loop { if self.eat('+') { a = a.cong(self.tich(sau)?, 1.0); } else if self.eat('-') { a = a.cong(self.tich(sau)?, -1.0); } else { return Some(a); } } }
    fn tich(&mut self, sau: u8) -> Option<Da> {
        if self.eat('-') { return self.tich(sau).and_then(|a| a.nhan(Da::so(-1.0))); } if self.eat('+') { return self.tich(sau); }
        let mut a = self.mu(sau)?; loop { if self.eat('*') { a = a.nhan(self.mu(sau)?)?; } else if self.eat('/') { let k = self.mu(sau)?.hang().filter(|k| *k != 0.0)?; a = a.nhan(Da::so(1.0 / k))?; } else if matches!(self.peek(), 'x' | 'y' | 't' | '(' | '√' | 'π' | '0'..='9') { a = a.nhan(self.mu(sau)?)?; } else { return Some(a); } }
    }
    fn mu(&mut self, sau: u8) -> Option<Da> { let a = self.goc(sau)?; if self.eat('^') { let k = self.goc(sau)?.hang()?; if k == 2.0 { return a.nhan(a); } if k == 1.0 { return Some(a); } return Some(Da::so(a.hang()?.powf(k))); } Some(a) }
    fn goc(&mut self, sau: u8) -> Option<Da> {
        let c = self.peek(); if c.is_ascii_digit() || c == '.' { let s = self.i; while self.peek().is_ascii_digit() || self.peek() == '.' { self.i += 1; } return self.c[s..self.i].iter().collect::<String>().parse().ok().map(Da::so); }
        if self.eat('(') { let v = self.tong(sau - 1)?; return self.eat(')').then_some(v); } if self.eat('√') { return Some(Da::so(self.goc(sau)?.hang().filter(|v| *v >= 0.0)?.sqrt())); }
        if self.eat('π') { return Some(Da::so(std::f64::consts::PI)); } for (i, k) in [('x', 1), ('y', 2), ('t', 6)] { if self.eat(i) { return Some(Da::bien(k)); } } None
    }
}
fn da(s: &str) -> Option<Da> { let s = s.replace("sqrt", "√"); let c: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect(); let mut b = Bt { c: &c, i: 0 }; let v = b.tong(24)?; (b.i == c.len() && v.0.iter().all(|v| v.is_finite())).then_some(v) }
fn so(s: &str) -> Option<f64> { da(s)?.hang() }
/// Cặp số trong ngoặc: "(1; 2)" hoặc "(1, 2)".
fn cap(s: &str) -> Option<V2> { let s = s.trim().strip_prefix('(')?.strip_suffix(')')?; let (a, b) = s.split_once(';').or_else(|| s.split_once(", ")).or_else(|| if s.matches(',').count() == 1 { s.split_once(',') } else { None })?; Some([so(&a.replace(',', "."))?, so(&b.replace(',', "."))?]) }
fn cham(s: &str) -> String { let c: Vec<char> = s.chars().collect(); (0..c.len()).map(|i| if c[i] == ',' && i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) { '.' } else { c[i] }).collect() }

const SAI: &str = "chưa đọc được. Ví dụ: A(1; 2), d: 2x - y + 3 = 0, (C): x^2 + y^2 = 25, góc(d, a)";
type R<X> = Result<X, String>;
struct Doc<'a> { g: &'a mut Geo, ax: u32, pen: Pen }
impl Doc<'_> {
    /// Trong sách, điểm C và đường tròn (C) hay đi cùng nhau, nên tìm theo đúng loại đang cần.
    fn tim_loai(&self, s: &str, loai: impl Fn(K) -> bool) -> Option<u32> { let s = s.trim().trim_start_matches('(').trim_end_matches(')').trim(); let s = if s.eq_ignore_ascii_case("delta") { "Δ" } else { s }; if s == "O" { return Some(self.g.n[self.ax as usize].i[0]); } let k = goi(s)?; (0..self.g.n.len() as u32).rev().find(|&i| { let n = &self.g.n[i as usize]; n.vis && loai(n.k) && (self.g.axes_of(i) == self.ax || n.k == K::Seg || n.k.is_point()) && oxy::ten(n) == k }) }
    fn diem_moi(&mut self, v: V2, hien: bool) -> u32 { oxy::moc(self.g, Snap::New(K::Grid, [self.ax, 0, 0, 0], [v[0] as f32, v[1] as f32]), self.pen, hien) }
    /// Một điểm: tên đã có, hay cặp tọa độ.
    fn diem(&mut self, s: &str) -> R<u32> { if let Some(v) = cap(s) { return Ok(self.diem_moi(v, true)); } let i = self.tim_loai(s, K::is_point); i.ok_or(format!("chưa có điểm {}", s.trim())) }
    /// Đường, đoạn hay vectơ theo tên, hoặc hai chữ tên điểm như AB.
    fn duong(&mut self, s: &str) -> R<u32> { let s = s.trim(); if s.eq_ignore_ascii_case("ox") || s.eq_ignore_ascii_case("oy") { let o = self.g.n[self.ax as usize].i[0]; let b = self.diem_moi(if s.ends_with(['x', 'X']) { [1.0, 0.0] } else { [0.0, 1.0] }, false); let cu = self.g.n.len(); let h = self.g.push(K::Half, [self.ax, o, b, 0], [0.0; 2], self.pen); if h as usize >= cu { self.g.n[h as usize].line = 0; } return Ok(h); }
        if let Some(i) = self.tim_loai(s, |k| matches!(k, K::Half | K::Seg)) { return Ok(i); } if let Some([a, b]) = self.doi(s) { return Ok(match self.g.n.iter().position(|n| n.vis && (n.k == K::Seg && [n.i[0], n.i[1]] == [a, b] || n.k == K::Half && [n.i[1], n.i[2]] == [a, b])) { Some(i) => i as u32, None => self.g.seg(a, b, 0, self.pen) }); }
        if s.contains('=') { return self.pt(s, 0); } Err(format!("chưa có đường {s}")) }
    fn doi(&self, s: &str) -> Option<[u32; 2]> { let c: Vec<char> = s.trim().chars().filter(|c| !c.is_whitespace()).collect(); let mut v = vec![]; let mut i = 0; while i < c.len() { if !c[i].is_ascii_uppercase() { return None; } let mut t = c[i].to_string(); i += 1; if i < c.len() && (c[i].is_ascii_digit() || c[i] == '\'') { t.push(c[i]); i += 1; } v.push(self.tim_loai(&t, K::is_point)?); } if v.len() == 2 && v[0] != v[1] { Some([v[0], v[1]]) } else { None } }
    fn vec(&mut self, s: &str) -> R<u32> { let s = s.trim(); if let Some(i) = self.tim_loai(s, |k| k == K::Seg) { return Ok(i); } if let Some([a, b]) = self.doi(s) { return Ok(vecto(self.g, self.ax, a, b, self.pen, true)); } if let Some(v) = cap(s) { let o = self.g.n[self.ax as usize].i[0]; let b = self.diem_moi(v, false); return Ok(vecto(self.g, self.ax, o, b, self.pen, true)); } Err(format!("chưa có vectơ {s}")) }
    /// `ten` đặt cho đường vừa dựng.
    fn dat(&mut self, i: u32, ten: u32) -> u32 { if ten != 0 { let n = &mut self.g.n[i as usize]; match n.k { K::Half => n.i[3] = ten, K::Seg => n.i[2] = ten, K::Conic => n.i[3] = n.i[3] & 0xff | ten << 8, _ => {} } } i }
    /// Phương trình bậc nhất hoặc bậc hai.
    fn pt(&mut self, s: &str, ten: u32) -> R<u32> {
        let s = cham(s); let (l, r) = s.split_once('=').ok_or(SAI)?; let q = da(l).zip(da(r)).map(|(a, b)| a.cong(b, -1.0)).ok_or(SAI)?; let [c, a, b, xx, xy, yy, t] = q.0; if t != 0.0 { return Err("phương trình tham số viết như x = 1 + 2t; y = 3 - t".into()); } let e = |v: f64| v.abs() < 1e-12;
        if e(xx) && e(yy) && e(xy) { if e(a) && e(b) { return Err("cần có x hoặc y".into()); }
            // hai điểm có tọa độ tròn nếu được, để kéo và đọc cho dễ
            let v = toi_gian(&[a, b, c]).unwrap_or(vec![a, b, c]); let (a, b, c) = (v[0], v[1], v[2]); let l = a.hypot(b); let p = if e(b) { [-c / a, 0.0] } else { (0..60).flat_map(|k| [k as f64, -(k as f64)]).map(|x| [x, (-c - a * x) / b]).find(|p| (p[1] - p[1].round()).abs() < 1e-9).unwrap_or([0.0, -c / b]) }; let u = if v.iter().all(|v| v.fract() == 0.0) { [b, -a] } else { [b / l, -a / l] }; let u = if u[0] < 0.0 { [-u[0], -u[1]] } else { u };
            let (p, q) = (self.diem_moi(p, false), self.diem_moi([p[0] + u[0], p[1] + u[1]], false)); let i = oxy::duong(self.g, self.ax, p, q, 0, self.pen); return Ok(self.dat(i, ten)); }
        if !e(xy) { return Err("chưa vẽ được đường có số hạng xy".into()); }
        let bad = || Err("phương trình này không phải đường tròn, elip, hypebol hay parabol".to_string()); let (t, tam, f) = if e(yy) { if e(b) { return bad(); } let x0 = -a / (2.0 * xx); (PARA_D, [x0, (xx * x0 * x0 - c) / b], [-b / xx, 0.0]) } else if e(xx) { if e(a) { return bad(); } let y0 = -b / (2.0 * yy); (PARA, [(yy * y0 * y0 - c) / a, y0], [-a / yy, 0.0]) }
            else { let (x0, y0) = (-a / (2.0 * xx), -b / (2.0 * yy)); let k = xx * x0 * x0 + yy * y0 * y0 - c; if e(xx - yy) && k / xx <= 1e-9 { return Err("vế phải R² phải dương: đây không phải đường tròn".into()); } if e(k) { return bad(); } let (p, q) = (k / xx, k / yy); match (p > 0.0, q > 0.0) { (true, true) => (if (p - q).abs() < 1e-9 * p { TRON } else { ELIP }, [x0, y0], [p, q]), (true, false) => (HYP, [x0, y0], [p, -q]), (false, true) => (HYP_D, [x0, y0], [-p, q]), _ => return bad() } };
        let o = if tam == [0.0; 2] { self.g.n[self.ax as usize].i[0] } else { self.diem_moi(tam, t == TRON) }; let i = cong(self.g, self.ax, t, o, None, f, 0, self.pen).ok_or("số quá lớn hoặc quá nhỏ")?; Ok(self.dat(i, ten))
    }
    fn dong(&mut self, dong: &str) -> R<()> {
        let s = dong.trim().replace(['−', '–'], "-").replace('·', "*").replace('²', "^2").replace("⃗", ""); let s = (0..10).fold(s, |s, k| s.replace(&format!("_({k})"), &k.to_string()).replace(&format!("_{k}"), &k.to_string())); let (ax, pen) = (self.ax, self.pen); let low = s.to_lowercase(); if low.len() != s.len() || dong.chars().count() > 300 { return Err(SAI.into()); }
        // tên đường đứng trước dấu hai chấm
        let (ten, than) = match s.split_once(':') { Some((a, b)) => { let a = a.trim(); let q = a.trim_start_matches('(').trim_end_matches(')').trim(); let q = if q.eq_ignore_ascii_case("delta") { "Δ" } else { q }; match goi(q) { Some(t) => (t, b.trim().to_string()), None => return Err(format!("tên {a} nên là một chữ, có thể kèm một chữ số")) } } None => (0, s.clone()) }; let thuong = than.to_lowercase();
        // phép dựng gọi bằng tên: góc(a, b), d(A, d), ...
        let ham = |keys: &[&str]| -> Option<Vec<String>> { keys.iter().find_map(|k| { let r = low.strip_prefix(k)?.trim_start(); let r = s[s.len() - r.len()..].trim(); let r = r.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(r); let mut sau = 0; let mut o = vec![String::new()]; let has = r.contains(';') && !r.contains('('); for c in r.chars() { match c { '(' => sau += 1, ')' => sau -= 1, _ => {} } if sau == 0 && (c == ',' && !has || c == ';') { o.push(String::new()); } else { o.last_mut().unwrap().push(c); } } let o: Vec<String> = o.into_iter().map(|q| q.trim().to_string()).filter(|q| !q.is_empty()).collect(); (o.len() > 1).then_some(o) }) };
        if ten == 0 {
            if let Some(v) = ham(&["góc", "goc"]) { let (a, b) = (self.canh(&v[0])?, self.canh(&v[1])?); let p = self.g.eval(); if Oxy::new(self.g, ax, &p).goc(a, b).is_none() { return Err("hai đường này song song, góc bằng 0°".into()); } net(self.g, ax, ve::GOC, [a, b, ax], pen, true); return Ok(()); }
            if let Some(v) = ham(&["khoảng cách", "khoang cach", "kc", "d"]) { let mut q = [0; 2]; for k in 0..2 { q[k] = match self.diem(&v[k]) { Ok(i) => i, Err(e) => self.duong(&v[k]).map_err(|_| e)? }; } return khoang(self.g, ax, q[0], q[1], pen).map_err(nho); }
            if let Some(v) = ham(&["vị trí", "vi tri", "vttđ"]) { let a = self.duong_cong(&v[0])?; let b = self.duong_cong(&v[1])?; let co = |s: &Self, i: u32| s.g.n[i as usize].k == K::Conic; let (a, b) = if co(self, a) { (b, a) } else { (a, b) }; if co(self, a) { return Err("chọn một đường thẳng và một đường cong, hoặc hai đường thẳng".into()); } vi_tri(self.g, ax, a, b, pen); return Ok(()); }
            if let Some(v) = ham(&["phân giác", "phan giac"]) { let (a, b) = (self.duong(&v[0])?, self.duong(&v[1])?); phan_giac(self.g, ax, a, b, pen); return Ok(()); }
            for (k, vuong) in [("vtcp", false), ("vtpt", true), ("vectơ chỉ phương", false), ("vectơ pháp tuyến", true)] { if let Some(r) = low.strip_prefix(k) { let h = self.duong(s[s.len() - r.len()..].trim())?; if self.g.n[h as usize].k != K::Half { return Err("cần một đường thẳng, ví dụ vtpt d".into()); } net(self.g, ax, if vuong { ve::PT } else { ve::CP }, [h, ax, ax], pen, true); return Ok(()); } }
            for (k, v) in [("tiêu điểm", 0), ("tieu diem", 0), ("đường chuẩn", 1), ("duong chuan", 1)] { if let Some(r) = low.strip_prefix(k) { let c = self.conic(&s[s.len() - r.len()..])?; if self.g.n[c as usize].i[3] & 0xff == TRON { return Err("đường tròn không có tiêu điểm và đường chuẩn".into()); } if v == 0 { tieu(self.g, ax, c, pen, true); } else { net(self.g, ax, ve::CHUAN, [c, ax, ax], pen, false); } return Ok(()); } }
        }
        for k in ["trung trực", "trung truc"] { if let Some(r) = thuong.strip_prefix(k) { let [a, b] = self.doi(&than[than.len() - r.len()..]).ok_or("viết như trung trực AB, sau khi đã có A và B")?; let i = trung_truc(self.g, ax, a, b, pen); self.dat(i, ten); return Ok(()); } }
        for k in ["tiếp tuyến", "tiep tuyen"] { if let Some(r) = thuong.strip_prefix(k) { let r = &than[than.len() - r.len()..]; let (c, m) = [" tại ", " tai ", " qua "].iter().find_map(|k| r.split_once(k)).ok_or("viết như tiếp tuyến (C) tại M, hoặc tiếp tuyến (C) qua M")?; let c = self.conic(c)?; let m = self.diem(m)?; let p = self.g.eval(); let on = { let o = Oxy::new(self.g, ax, &p); o.conic(c).is_some_and(|q| q.lech(o.tri(m)).abs() < 1e-4) }; if on { let i = tiep_tai(self.g, ax, c, m, pen); self.dat(i, ten); } else if r.contains(" qua ") { if !tiep_tu(self.g, ax, c, m, pen) { return Err("điểm nằm bên trong nên không có tiếp tuyến".into()); } } else { return Err("điểm này không nằm trên đường".into()); } return Ok(()); } }
        if let Some(r) = thuong.strip_prefix("qua ") { return self.qua(&than[than.len() - r.len()..], ten); }
        for k in ["tâm ", "tam "] { if let Some(r) = thuong.strip_prefix(k).filter(|r| !r.starts_with("gi")) { return self.tam(&than[than.len() - r.len()..], ten); } }
        for k in ["đoạn ", "doan ", "tam giác ", "tam giac ", "đa giác ", "da giac "] { if let Some(r) = low.strip_prefix(k) { let r: Vec<char> = s[s.len() - r.len()..].chars().filter(|c| !c.is_whitespace()).collect(); let mut v: Vec<u32> = vec![]; let mut i = 0; while i < r.len() { let mut t = r[i].to_string(); i += 1; if i < r.len() && (r[i].is_ascii_digit() || r[i] == '\'') { t.push(r[i]); i += 1; } v.push(self.diem(&t)?); } if v.len() < 2 { return Err(SAI.into()); } for i in 0..if v.len() == 2 { 1 } else { v.len() } { self.g.seg(v[i], v[(i + 1) % v.len()], 0, pen); } return Ok(()); } }
        // phương trình tham số
        let ts = than.replace('{', "").replace('}', ""); if ts.contains('t') && ts.matches('=').count() == 2 { let v: Vec<&str> = if ts.contains(';') { ts.split(';').collect() } else if ts.contains(" và ") { ts.split(" và ").collect() } else if ts.contains(", ") { ts.split(", ").collect() } else { ts.split(',').collect() }; let mut p = [[0.0; 2]; 2]; let mut co = [false; 2]; for e in &v { let e = cham(e.trim()); let (l, r) = e.split_once('=').ok_or(SAI)?; let k = match l.trim() { "x" => 0, "y" => 1, _ => return Err(SAI.into()) }; let q = da(r).ok_or(SAI)?.0; if q[1..6].iter().any(|v| *v != 0.0) { return Err(SAI.into()); } p[0][k] = q[0]; p[1][k] = q[6]; co[k] = true; }
            if co != [true; 2] || p[1] == [0.0; 2] { return Err("viết như x = 1 + 2t; y = 3 - t".into()); } let (a, b) = (self.diem_moi(p[0], false), self.diem_moi([p[0][0] + p[1][0], p[0][1] + p[1][1]], false)); let i = oxy::duong(self.g, ax, a, b, 0, pen); if let Some(n) = self.g.n.iter_mut().find(|n| n.k == K::Nhan && n.i[1] == i) { n.i[2] = 1; } self.dat(i, ten); return Ok(()); }
        // điểm A(1; 2), vectơ u(2; 3) tại A
        if ten == 0 { if let Some(k) = s.find('(') { let q = s[..k].trim().trim_end_matches('=').trim(); let q = ["vectơ ", "vecto ", "vt ", "điểm ", "→"].iter().find_map(|k| q.strip_prefix(k)).unwrap_or(q).trim(); if let Some(t) = goi(q) { let (r, tai) = [" tại ", " tai "].iter().find_map(|k| s.split_once(k)).unwrap_or((&s[..], "")); let r = &r[k.min(r.len())..]; if let Some(v) = cap(r) {
            if q.starts_with(|c: char| c.is_ascii_uppercase()) { if t >> 8 != 0 && t >> 8 != b'\'' as u32 { return Err("tên điểm là một chữ in hoa, có thể thêm dấu phẩy trên".into()); } let i = match self.tim_loai(q, K::is_point) { Some(i) if self.g.n[i as usize].k == K::Grid => { self.g.n[i as usize].f = [v[0] as f32, v[1] as f32]; i } _ => self.diem_moi(v, true) }; self.g.n[i as usize].name = (t & 0x7f) as u8 | if t >> 8 != 0 { 0x80 } else { 0 }; ghi(self.g, ax, i, 0, pen); return Ok(()); }
            let o = if tai.is_empty() { self.g.n[ax as usize].i[0] } else { self.diem(tai)? }; let b = if tai.is_empty() { self.diem_moi(v, false) } else { let p = self.g.eval(); let m = Oxy::new(self.g, ax, &p).tri(o); self.diem_moi([m[0] + v[0], m[1] + v[1]], false) }; let i = vecto(self.g, ax, o, b, pen, true); self.dat(i, t); return Ok(()); } } } }
        if than.contains(['x', 'y']) && than.contains('=') { return self.pt(&than, ten).map(|_| ()); }
        // tổ hợp vectơ: u + v, 2u - 3v, AB + AC, u = AB - AC
        let (dat, bt) = match than.split_once('=') { Some((a, b)) => (goi(a.trim()).ok_or(SAI)?, b.trim()), None => (ten, &than[..]) }; let i = self.to_hop(bt)?; self.dat(i, dat); Ok(())
    }
    fn conic(&self, s: &str) -> R<u32> { self.tim_loai(s, |k| k == K::Conic).ok_or(format!("chưa có đường cong {}", s.trim())) }
    fn duong_cong(&mut self, s: &str) -> R<u32> { if let Ok(c) = self.conic(s) { return Ok(c); } self.duong(s) }
    /// Cạnh của góc: vectơ hoặc đường thẳng. Hai chữ in hoa thì hiểu là vectơ.
    fn canh(&mut self, s: &str) -> R<u32> { if let Some([a, b]) = self.doi(s) { if self.g.n.iter().any(|n| n.k == K::Half && n.vis && [n.i[1], n.i[2]] == [a, b]) { return self.duong(s); } return Ok(match self.g.n.iter().position(|n| n.k == K::Seg && n.vis && n.line == 2 && [n.i[0], n.i[1]] == [a, b]) { Some(i) => i as u32, None => vecto(self.g, self.ax, a, b, self.pen, true) }); } self.duong(s) }
    fn to_hop(&mut self, s: &str) -> R<u32> {
        let mut v: Vec<(f64, u32)> = vec![]; let mut k = 1.0; let mut t = String::new(); let mut sau = 0; for c in s.chars().chain(['+']) { match c { '(' => sau += 1, ')' => sau -= 1, _ => {} } if sau == 0 && (c == '+' || c == '-') { let q = t.trim().trim_start_matches("vectơ ").trim_start_matches("vecto ").trim_start_matches("vt ").trim_start_matches('→').trim().to_string(); if !q.is_empty() { let j = q.find(|c: char| c.is_ascii_alphabetic()).or_else(|| if q.contains(';') { q.rfind('(') } else { q.find('(') }).ok_or(SAI)?; let h = q[..j].trim().trim_end_matches('*').to_string(); let h = if h.is_empty() { 1.0 } else { so(&cham(&h)).ok_or(SAI)? }; let i = self.vec(&q[j..])?; v.push((k * h, i)); } else if !v.is_empty() || c == '+' && !t.is_empty() { return Err(SAI.into()); } k = if c == '-' { -1.0 } else { 1.0 }; t.clear(); } else { t.push(c); } }
        if v.is_empty() || v.len() > 4 { return Err(SAI.into()); } let (ax, pen) = (self.ax, self.pen); let nhan = |s: &mut Self, (k, i): (f64, u32)| -> u32 { if k == 1.0 { return i; } let (a, b) = { let n = &s.g.n[i as usize]; (n.i[0], n.i[1]) }; let e = moc(s.g, Snap::New(K::Par, [a, a, b, 0], [k as f32, 0.0]), pen, false); vecto(s.g, ax, a, e, pen, true) };
        if v.len() == 2 && v[1].0 == -1.0 { let a = nhan(self, v[0]); return Ok(tong_vec(self.g, ax, a, v[1].1, true, pen)); } let mut a = nhan(self, v[0]); for q in &v[1..] { let b = nhan(self, *q); a = tong_vec(self.g, ax, a, b, false, pen); } Ok(a)
    }
    /// "qua A, vtpt (2; 3)", "qua A, B", "qua A song song d", "qua A vuông góc d", "qua A hệ số góc 2", "qua A, B, C" (đường tròn).
    fn qua(&mut self, s: &str, ten: u32) -> R<()> {
        let (ax, pen) = (self.ax, self.pen); let low = s.to_lowercase(); let i = 'a: {
            for (k, loai) in [("vtpt", 0), ("vtcp", 1), ("song song", 2), ("//", 2), ("vuông góc", 3), ("vuong goc", 3), ("⊥", 3), ("hệ số góc", 4), ("he so goc", 4)] { let Some(j) = low.find(k) else { continue }; let m = self.diem(s[..j].trim().trim_end_matches(','))?; let r = s[j + k.len()..].trim(); let r = ["với ", "voi ", "n", "u", "k"].iter().fold(r, |r, k| r.strip_prefix(k).unwrap_or(r).trim()).trim_start_matches('=').trim();
                if loai == 2 || loai == 3 { let h = self.duong(r)?; let h = { let p = self.g.eval(); Oxy::new(self.g, ax, &p).hai(h).unwrap() }; break 'a qua(self.g, ax, m, h, loai == 3, pen); }
                let v = if loai == 4 { [1.0, so(&cham(r)).ok_or("hệ số góc viết như qua A, hệ số góc 2")?] } else { let v = cap(r).ok_or("viết như qua A, vtpt (2; 3)")?; if loai == 0 { [-v[1], v[0]] } else { v } }; if v == [0.0; 2] { return Err("vectơ phải khác vectơ không".into()); } let p = self.g.eval(); let a = Oxy::new(self.g, ax, &p).tri(m); let b = self.diem_moi([a[0] + v[0], a[1] + v[1]], false); break 'a oxy::duong(self.g, ax, m, b, 0, pen); }
            let mut v = vec![]; let mut sau = 0; let mut t = String::new(); for c in s.replace(" và ", ",").chars().chain([',']) { match c { '(' => sau += 1, ')' => sau -= 1, _ => {} } if sau == 0 && (c == ',' || c == ' ' || c == ';') { if !t.trim().is_empty() { v.push(std::mem::take(&mut t)); } t.clear(); } else { t.push(c); } }
            if v.len() == 1 { let q: Vec<char> = v[0].chars().collect(); if (2..=3).contains(&q.len()) && q.iter().all(|c| c.is_ascii_uppercase()) { v = q.iter().map(|c| c.to_string()).collect(); } } let p: Vec<u32> = v.iter().map(|q| self.diem(q)).collect::<R<_>>()?;
            match p[..] { [a, b] if a != b => oxy::duong(self.g, ax, a, b, 0, pen), [a, b, c] => tron3(self.g, ax, [a, b, c], 0, pen).ok_or("ba điểm này thẳng hàng")?, _ => return Err("viết như d: qua A, B hoặc d: qua A, vtpt (2; 3)".into()) } };
        self.dat(i, ten); Ok(())
    }
    /// "tâm I, bán kính 3", "tâm I qua A", "tâm I tiếp xúc d".
    fn tam(&mut self, s: &str, ten: u32) -> R<()> {
        let low = s.to_lowercase(); let ax = self.ax; for (k, loai) in [("bán kính", 0), ("ban kinh", 0), ("qua", 1), ("tiếp xúc", 2), ("tiep xuc", 2)] { let Some(j) = low.find(k) else { continue }; let o = self.diem(s[..j].trim().trim_end_matches(','))?; let r = s[j + k.len()..].trim(); let r = r.strip_prefix("với ").unwrap_or(r);
            let i = match loai { 0 => { let r = so(&cham(r.trim_start_matches(['R', 'r']).trim().trim_start_matches('='))).filter(|r| *r > 0.0).ok_or("bán kính phải là số dương")?; cong(self.g, ax, TRON, o, None, [r * r, 0.0], 0, self.pen) } 1 => { let a = self.diem(r)?; cong(self.g, ax, TRON, o, Some(a), [0.0; 2], 0, self.pen) }
                _ => { let h = self.duong(r)?; let h = { let p = self.g.eval(); Oxy::new(self.g, ax, &p).hai(h).unwrap() }; let c = moc(self.g, Snap::New(K::Loc, [ax, o, h[0], h[1]], [0.0, loc::CHAN]), self.pen, true); cong(self.g, ax, TRON, o, Some(c), [0.0; 2], 0, self.pen) } }.ok_or("bán kính phải khác 0")?; self.dat(i, ten); return Ok(()); }
        Err("viết như (C): tâm I, bán kính 3".into())
    }
}
fn nho(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |a| a.to_lowercase().collect::<String>() + c.as_str()) }

/// Dựng mọi dòng lên hệ trục `ax`. Dòng nào sai thì trả về lời nhắc, và không đổi gì.
pub fn doc(g: &mut Geo, ax: u32, t: &str, pen: Pen) -> Result<(), String> {
    let v: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect(); if v.is_empty() { return Err("Mỗi dòng một điểm, vectơ hoặc đường".into()); } let cu = g.clone(); let n = v.len();
    for (i, l) in v.iter().enumerate() { if let Err(e) = (Doc { g, ax, pen }).dong(l) { *g = cu; return Err(if n > 1 { format!("Dòng {}: {e}", i + 1) } else { let mut c = e.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) }); } } Ok(())
}
/// Khoảng tọa độ vừa đủ thấy mọi thứ trong `t`: trái, phải, dưới, trên, rồi bước chia.
pub fn khung(t: &str) -> Result<([f64; 4], [f64; 2]), String> {
    let pen = Pen { color: 0, base: 2.0, feel: Feel { contrast: 0.0, direction: false, kind: 0 } }; let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [0.0; 2]), [-4000.0, -4000.0], [4000.0, 4000.0], 40.0, [1.0, 1.0], pen); doc(&mut g, ax, t, pen)?;
    let pos = g.eval(); let o = Oxy::new(&g, ax, &pos); let mut b = [0.0f64, 0.0, 0.0, 0.0]; let mut them = |p: V2| if p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1e4 && p[1].abs() < 1e4 { b[0] = b[0].min(p[0]); b[1] = b[1].max(p[0]); b[2] = b[2].min(p[1]); b[3] = b[3].max(p[1]); };
    for (i, n) in g.n.iter().enumerate() { let i = i as u32; match n.k { K::Seg => for d in Geo::deps(n) { them(o.tri(*d)); }, K::Half => if let Some([a, b, c]) = o.abc(i) { if a != 0.0 && b != 0.0 { let (x, y) = (-c / a, -c / b); if x.abs() < 15.0 { them([x, 0.0]); } if y.abs() < 15.0 { them([0.0, y]); } } else { them(if a == 0.0 { [0.0, -c / b] } else { [-c / a, 0.0] }); } },
        K::Conic => if let Some(c) = o.conic(i) { let (a, b) = (c.a.abs().sqrt(), c.b.abs().sqrt()); match c.t { TRON | ELIP => for s in [1.0, -1.0] { them([c.c[0] + s * a, c.c[1] + s * b]); }, HYP | HYP_D => { let (a, b) = (a.max(1.0), b.max(1.0)); for s in [1.7, -1.7] { them([c.c[0] + s * a, c.c[1] + s * b]); } } _ => { them(c.c); for f in c.tieu() { them(f); } for s in [1.0, -1.0] { them(c.tai(s * c.a.abs().max(2.5).min(8.0))); } } } }, K::Oxy if n.f[0] == ve::CHUAN => if let Some((c, (_, d))) = o.conic(n.i[1]).and_then(|c| c.sai().map(|s| (c, s))) { if d.abs() < 14.0 { let up = matches!(c.t, HYP_D | PARA_D) || c.t == ELIP && c.b > c.a; for s in if matches!(c.t, PARA | PARA_D) { [1.0, 1.0] } else { [1.0, -1.0] } { them(if up { [c.c[0], c.c[1] + s * d] } else { [c.c[0] + s * d, c.c[1]] }); } } }, k if k.is_point() && n.vis => them(o.tri(i)), _ => {} } }
    let one = |a: f64, b: f64| { let w = b - a; let st = if w <= 16.0 { 1.0 } else { let r = w / 16.0; let m = 10f64.powf(r.log10().floor()); *[1.0, 2.0, 5.0, 10.0].iter().find(|k| **k * m >= r * 0.999).unwrap() * m }; let (mut a, mut b) = ((a / st - 1.4).floor(), (b / st + 1.6).ceil()); while b - a < 8.0 { b += 1.0; if b - a < 8.0 { a -= 1.0; } } (a, b, st) };
    let (mut x, mut y) = (one(b[0], b[1]), one(b[2], b[3])); let st = x.2.max(y.2); for (q, l, h) in [(&mut x, b[0], b[1]), (&mut y, b[2], b[3])] { if q.2 != st { q.0 = (l / st - 1.4).floor(); q.1 = (h / st + 1.6).ceil(); } } Ok(([x.0, x.1, y.0, y.1], [st, st]))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bang() -> (Geo, u32, Pen) { let pen = Pen { color: 0, base: 3.0, feel: Feel { contrast: 0.5, direction: false, kind: 0 } }; let mut g = Geo::default(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [800.0, 800.0]), [-550.0, -550.0], [550.0, 550.0], 55.0, [1.0, 1.0], pen); (g, ax, pen) }
    /// Mọi nhãn đang có trên hình, viết bằng LaTeX.
    fn nhan(t: &str) -> Vec<String> { let (mut g, ax, pen) = bang(); doc(&mut g, ax, t, pen).unwrap_or_else(|e| panic!("{t}: {e}")); let p = g.eval(); let o = Oxy::new(&g, ax, &p); g.n.iter().filter(|n| n.k == K::Nhan && n.vis).map(|n| o.chu(n.i[1], n.i[2]).unwrap_or("?".into())).collect() }
    fn co(t: &str, w: &str) { let v = nhan(t); assert!(v.iter().any(|s| s == w), "{t}\n  cần {w}\n  có {v:?}"); }
    /// Đầu mút dùng để kẻ đường thẳng không hiện trên bảng; bấm trúng nó vẫn là chọn đường thẳng.
    #[test] fn khoang_cach_uu_tien_duong_thang() {
        use crate::oxy::{bat, cham, keo}; let (mut g, ax, pen) = bang(); let at = |g: &Geo, v: P| { let p = g.eval(); g.at_value(ax, v, &p) };
        let (a, b, c) = (at(&g, [-4., -2.]), at(&g, [4., 2.]), at(&g, [-3., 5.])); let p = g.eval(); let (sa, sb) = (bat(&g, &p, a, 18.).unwrap(), bat(&g, &p, b, 18.).unwrap()); keo(&mut g, T::ODg, sa, sb, 0, pen);
        let mut got = vec![]; cham(&mut g, T::OKc, c, 18., 0, pen, &mut got).unwrap(); cham(&mut g, T::OKc, b, 18., 0, pen, &mut got).unwrap();
        let v: Vec<f32> = g.n.iter().filter(|n| n.k == K::Oxy).map(|n| n.f[0]).collect(); assert!(v.contains(&ve::KC) && !v.contains(&ve::DAI), "{v:?}");
    }
    /// Mọi cách nhập ghi trong hướng dẫn sử dụng đều phải vẽ được.
    #[test] fn huong_dan_su_dung() {
        for t in ["w(2; 3)", "u + v", "f: 2x - y + 3 = 0", "f: qua A, B", "qua A, vtpt (2; 3)", "x = 1 + 2t; y = 3 - t", "(T): tâm I, bán kính 3", "(T): (x-1)^2 + (y-2)^2 = 9", "(F): x^2/25 + y^2/9 = 1", "x^2/4 - y^2 = 1", "y^2 = 8x", "tiếp tuyến (C) tại M", "phân giác(d, e)", "góc(d, e)", "khoảng cách(M, d)", "vị trí(d, C)", "tiêu điểm (E)"] {
            for t in [t.to_string(), crate::congthuc::Soan::co_chu(t, 3).chuoi()] { let (mut g, ax, pen) = bang(); doc(&mut g, ax, &format!("A(1; 2)\nB(5; 4)\nI(0; 1)\nM(3; 1)\nu(1; 2)\nv(3; 1)\n(C): x^2 + (y-1)^2 = 9\n(E): x^2/25 + y^2/9 = 1\nd: x - 2y = 0\ne: x + y - 3 = 0\n{t}"), pen).unwrap_or_else(|e| panic!("{t}: {e}")); } }
        for t in ["y = x^3 - 3x + 1", "sin x [0; 2π]"] { let c = crate::congthuc::Soan::new(t, 3).chuoi(); crate::dothi::doc(&c).unwrap_or_else(|e| panic!("{c}: {e}")); }
        assert!(crate::bpt::parse(&crate::congthuc::Soan::new("x + 2y <= 6", 3).chuoi()).is_ok()); assert!(crate::trucso::doc(&crate::congthuc::Soan::new("2x - 3 <= 5", 3).chuoi()).is_ok());
    }
    #[test] fn duong_thang() {
        co("d: 2x - 4y + 6 = 0", "d:\\ x-2y+3=0"); co("y = 2x + 1", "2x-y+1=0"); co("A(1; 2)\nB(3; 5)\nd: qua A, B", "d:\\ 3x-2y+1=0"); co("A(1;2)\nqua A, vtpt (2; 3)", "2x+3y-8=0"); co("A(1;2)\nqua A, vtcp (3; -2)", "2x+3y-8=0");
        co("x = 1 + 2t; y = 3 - t", "\\begin{cases}x=1+2t\\\\y=3-t\\end{cases}"); co("A(1;2)\nd: x - y = 0\ne: qua A vuông góc với d", "e:\\ x+y-3=0"); co("A(1;2)\nd: x - y = 0\nqua A song song d", "x-y+1=0"); co("A(0;0)\nB(4;2)\ntrung trực AB", "2x+y-5=0"); co("x/3 + y/2 = 1", "2x+3y-6=0"); co("A(1;2)\nqua A, hệ số góc 2", "2x-y=0"); co("x = 3", "x-3=0");
        co("d: 3x+4y-5=0\nvtpt d\nvtcp d", "\\vec{n}=(3;\\,4)"); co("Δ: x - y + 1 = 0", "\\Delta:\\ x-y+1=0"); co("d1: x=1\nd2: y=2\nvị trí(d1, d2)", "d_1\\text{ vuông góc với }d_2\\text{ tại }(1;\\,2)");
        co("d: x-y=0\ne: x-y+2=0\nvị trí(d, e)\nd(d, e)", "d=\\sqrt{2}"); co("d: x-y=0\ne: x-y+2=0\nvị trí(d, e)", "d\\text{ song song với }e");
    }
    #[test] fn vecto_goc_khoang_cach() {
        co("u(2; 3)", "\\vec{u}=(2;\\,3)"); co("A(1; 1)\nB(4; 5)\nAB", "\\vec{AB}=(3;\\,4)"); co("u(2;1)\nv(1;3)\nw = 2u - v", "\\vec{w}=(3;\\,-1)"); co("u(2;1)\nv(1;3)\nu + v", "(3;\\,4)"); co("A(1;1)\nB(3;1)\nC(3;4)\nAB + BC", "\\vec{AC}=(2;\\,3)"); co("u(1;0)\nv(1;1)\ngóc(u, v)", "45^\\circ"); co("u(1;0)\nv(-1;1)\ngóc(u, v)", "135^\\circ"); co("d: x = 0\ne: y = x\ngóc(d, e)", "45^\\circ");
        co("A(1;1)\nB(4;5)\nd(A, B)", "5"); co("A(1; 2)\nd: 3x + 4y - 1 = 0\nd(A, d)", "d=2"); co("A(1; 2)\nd: x + 2y = 0\nkc(A, d)", "d=\\sqrt{5}"); co("A(1; 2)\nd: x + 2y - 2 = 0\nkhoảng cách(A, d)", "d=\\dfrac{3\\sqrt{5}}{5}"); co("A(1;1)\nu(2;-1) tại A", "\\vec{u}=(2;\\,-1)"); co("A(1,5; -2)", "A(\\dfrac{3}{2};\\,-2)");
    }
    /// Chuỗi do ô công thức đưa sang: ngoặc lồng nhau, số mũ trong ngoặc.
    #[test] fn doc_chuoi_tu_o_cong_thuc() {
        use crate::congthuc::Soan; for t in ["(E): x^2/25 + y^2/9 = 1", "d: √3x - 2y + 1 = 0", "A(1/2; -3/4)", "d: x/3 + y/2 = 1", "(C): (x-1)^2 + (y+2)^2 = 9", "u(2;1)\nv(1;3)\nw = 1/2u - 3v", "x = 1 + t/2; y = 3 - 2t", "A(1;2)\nd_1: x - y = 0\nkc(A, d_1)", "A(1;2)\nB(3;4)\nd: qua A, B\ne: trung trực AB\nvị trí(d, e)", "I(1;1)\n(C): tâm I, bán kính 3/2\nM(5;5)\ntiếp tuyến (C) qua M", "A(1;2)\nqua A, hệ số góc -1/2", "y = x^2/4", "9x²+25y²=225"] { let s = Soan::co_chu(t, 6).chuoi(); assert_eq!(nhan(t), nhan(&s), "{t} -> {s}"); if t.contains('√') || t.contains("1/2u") { continue; } let mut g = Soan::co_chu("", 6); for c in t.chars() { if c == '\n' { g.xuong_dong(); } else { g.go(c); } } assert_eq!(nhan(t), nhan(&g.chuoi()), "gõ {t} -> {}", g.chuoi()); }
    }
    #[test] fn duong_tron_va_conic() {
        co("(C): (x-1)^2 + (y+2)^2 = 9", "(C):\\ (x-1)^2+(y+2)^2=9"); co("(C): x^2 + y^2 - 2x + 4y - 4 = 0", "(C):\\ (x-1)^2+(y+2)^2=9"); co("I(1;-2)\n(C): tâm I, bán kính 3", "(C):\\ (x-1)^2+(y+2)^2=9"); co("A(3;4)\nI(0;0)\ntâm I qua A", "x^2+y^2=25"); co("A(0;0)\nB(4;0)\nC(0;2)\n(C): qua A, B, C\ne: qua A, C", "e:\\ x=0"); co("I(1;1)\nd: x + y = 0\ntâm I tiếp xúc d", "(x-1)^2+(y-1)^2=2"); co("A(0;0)\nB(4;0)\nC(0;2)\nqua A, B, C", "(x-2)^2+(y-1)^2=5");
        co("(C): x²+y²=25\nM(3;4)\nd: tiếp tuyến (C) tại M", "d:\\ 3x+4y-25=0"); co("(C): x²+y²=4\nM(2;5)\ntiếp tuyến (C) qua M", "x-2=0"); co("(E): x^2/25 + y^2/9 = 1\ntiêu điểm (E)", "(-4;\\,0)"); co("(E): 9x^2 + 25y^2 = 225", "(E):\\ \\dfrac{x^2}{25}+\\dfrac{y^2}{9}=1"); co("(H): x^2/16 - y^2/9 = 1\ntiêu điểm (H)", "(5;\\,0)"); co("(P): y^2 = 4x\ntiêu điểm (P)", "(1;\\,0)"); co("y = x^2", "x^2=y"); co("x^2 - y^2 = 1", "x^2-y^2=1");
        co("(C): x²+y²=25\nd: 3x+4y-25=0\nvị trí(d, C)", "d\\text{ tiếp xúc }(C)\\text{ tại }(3;\\,4)"); co("(C): x²+y²=1\nd: x=2\nvị trí(C, d)", "d\\text{ không cắt }(C)"); co("(C): x²+y²=25\nd: x = 3\nvị trí(d, C)", "d\\text{ cắt }(C)\\text{ tại }(3;\\,4),\\ (3;\\,-4)");
        co("(E): x^2/4 + y^2 = 1\nd: x = 9", "(E):\\ \\dfrac{x^2}{4}+y^2=1");
    }
    #[test] fn yeu_to_conic() {
        let t = |s: &str, k: u32| { let (mut g, ax, pen) = bang(); doc(&mut g, ax, s, pen).unwrap(); let p = g.eval(); let i = g.n.iter().position(|n| n.k == K::Conic).unwrap(); Oxy::new(&g, ax, &p).chu(i as u32, k).unwrap() };
        assert_eq!(t("x^2/25+y^2/9=1", 1), "a=5,\\ b=3,\\ c=4"); assert_eq!(t("x^2/25+y^2/9=1", 2), "e=\\dfrac{4}{5},\\ x=\\pm \\dfrac{25}{4}"); assert_eq!(t("x^2/9-y^2/16=1", 1), "a=3,\\ b=4,\\ c=5"); assert_eq!(t("x^2/9-y^2/16=1", 2), "e=\\dfrac{5}{3},\\ x=\\pm \\dfrac{9}{5}"); assert_eq!(t("y^2=8x", 1), "p=4,\\ F(2;\\,0)"); assert_eq!(t("y^2=8x", 2), "e=1,\\ \\Delta:\\ x=-2"); assert_eq!(t("x^2+y^2=9", 1), "x^2+y^2-9=0");
        // định nghĩa chung: khoảng cách tới tiêu điểm chia khoảng cách tới đường chuẩn bằng tâm sai
        for (ty, a, b) in [(ELIP, 25.0, 9.0), (HYP, 9.0, 16.0), (PARA, 8.0, 0.0)] { let (mut g, ax, pen) = bang(); let o = g.n[ax as usize].i[0]; let c = cong(&mut g, ax, ty, o, None, [a, b], 0, pen).unwrap(); let p = g.eval(); let q = Oxy::new(&g, ax, &p).conic(c).unwrap(); let (e, d) = q.sai().unwrap(); let f = *q.tieu().last().unwrap(); for t in [0.3, 0.9, -1.1] { let m = q.tai(t); let mf = (m[0] - f[0]).hypot(m[1] - f[1]); assert!((mf / (m[0] - d).abs() - e).abs() < 1e-9); } }
    }
    #[test] fn keo_mot_diem_thi_moi_thu_chay_theo() {
        let (mut g, ax, pen) = bang(); doc(&mut g, ax, "A(1;1)\nB(3;2)\nd: qua A, B\nM(0;4)\nd(M, d)", pen).unwrap(); let b = g.n.iter().position(|n| n.name == b'B').unwrap() as u32; let to = { let p = g.eval(); g.at_value(ax, [1.0, 5.0], &p) }; let r = g.drag(b, to, [0.0; 2]); let m = g.affected(&r); let p = g.eval(); let o = Oxy::new(&g, ax, &p); let d = g.n.iter().position(|n| n.k == K::Half).unwrap(); assert_eq!(o.chu(d as u32, 0).unwrap(), "d:\\ x-1=0"); assert!(m[d]); let k = g.n.iter().position(|n| n.k == K::Oxy).unwrap(); assert!(m[k]); assert_eq!(o.chu(k as u32, 0).unwrap(), "d=1");
        // đổi khung và bước chia thì số không đổi
        let q = p[ax as usize]; g.set_axes(ax, [q[0] + 90.0, q[1]], [q[0] - 300.0, q[1] - 300.0, q[0] + 500.0, q[1] + 300.0], 30.0, [1.0, 2.0]); let p = g.eval(); assert_eq!(Oxy::new(&g, ax, &p).chu(k as u32, 0).unwrap(), "d=1");
    }
    /// Hệ số dạng a + √b phải nằm trong ngoặc, và chỉ viết căn khi đúng thật.
    #[test] fn he_so_co_can() {
        co("d: x - 2y - 4 = 0\ne: 2x + 2y + 23 = 0\nphân giác(d, e)", "x+(3+\\sqrt{10})y+38{,}17\\approx 0"); co("d: x - 2y - 4 = 0\ne: 2x + 2y + 23 = 0\nphân giác(d, e)", "x-(\\sqrt{10}-3)y+5{,}49\\approx 0");
        co("d: y = 0\ne: x - y = 0\nphân giác(d, e)", "x-(1+\\sqrt{2})y=0"); co("d: x - 2y = 0\ne: 2x - y = 0\nphân giác(d, e)", "x-y=0");
    }
    /// Hình thường gặp trên lớp thì chữ không đè lên nét, lên trục hay lên chữ khác.
    #[test] fn chu_khong_de_len_hinh() {
        let bai = ["A(1; 2)\nB(5; 4)\nd: qua A, B\nvtcp d\nvtpt d\nM(-1; 6)\nkc(M, d)", "u(4; 1)\nv(1; 3)\nw = u + v\ngóc(u, v)", "d: x - 2y + 2 = 0\ne: 3x + y - 8 = 0\ngóc(d, e)\nvị trí(d, e)", "(C): (x-1)^2 + (y-1)^2 = 9\nM(7; 3)\ntiếp tuyến (C) qua M", "(E): x^2/25 + y^2/9 = 1\ntiêu điểm (E)\nđường chuẩn (E)", "(H): x^2/9 - y^2/4 = 1\ntiêu điểm (H)", "(P): y^2 = 4x\ntiêu điểm (P)\nđường chuẩn (P)", "A(-2; 1)\nB(4; 3)\nC(1; -3)\ntam giác ABC\n(C): qua A, B, C", "(E): x^2/25+y^2/9=1\nd: x-2y+3=0\nM(3; -5)\nkc(M, d)", "A(-3; 1)\nB(3; 4)\nAB\nd: 2x+3y-6=0\ne: x-2y-4=0\ngóc(d, e)", "A(-3; 1)\nB(1; 3)\nd: qua A, B\nI(4; -2)\nkc(I, d)", "A(1; 2)\nd: 2x - y - 3 = 0\n(E): x^2/16 + y^2/4 = 1\nkc(A, d)"];
        let (mut n, mut xau) = (0, vec![]); for t in bai { let (k, s) = khung(t).unwrap(); let k = k.map(|x| x as f32 * 55.0); let (mut g, _, pen) = bang(); let ax = axes_at(&mut g, Snap::New(K::Free, [0; 4], [900.0, 800.0]), [k[0], -k[3]], [k[1], -k[2]], 55.0, s.map(|v| v as f32), pen); doc(&mut g, ax, t, pen).unwrap(); let p = g.eval(); let o = Oxy::new(&g, ax, &p); for i in 0..g.n.len() as u32 { let q = &g.n[i as usize]; if q.k == K::Nhan && q.vis { n += 1; let v = o.de_len(i); if v > 24.0 { xau.push((v, o.chu(q.i[1], q.i[2]).unwrap())); } } } }
        eprintln!("{} trên {n}: {xau:?}", xau.len()); assert!(xau.len() * 12 <= n, "{} trên {n}: {xau:?}", xau.len());
    }
    #[test] fn khong_tu_dat_ten() { let (mut g, ax, pen) = bang(); doc(&mut g, ax, "qua (1;2), (3;4)\n(C): tâm (1;1), bán kính 2\nd: y = x", pen).unwrap(); assert!(g.n.iter().all(|n| n.name == 0 || n.name == b'O')); }
    #[test] fn go_sai_thi_bao_va_khong_doi_hinh() {
        for t in ["", "abc", "A(1)", "d: ", "x + y", "xy = 1", "x^2 + y^2 = -1", "góc(a, b)", "d(A, d)", "x^3 + y = 1", "qua A", "tiếp tuyến (C) tại M", "(C): tâm I, bán kính 0", "u +", "=", "(((((", "A(1;2)\nd: qua A, A", "x = 1 + 2t; y = ", "0x + 0y = 0", "1/0 x + y = 1", "AB CD", "trung trực", "vtpt", "2u"] { let (mut g, ax, pen) = bang(); let n = g.n.len(); assert!(doc(&mut g, ax, t, pen).is_err(), "{t}"); assert_eq!(g.n.len(), n, "{t}"); }
        let c: Vec<char> = "AdxyuMC(1;2)=+-^/t√,: góc qua tâm d\n".chars().collect(); let mut r = crate::Rng(77); for _ in 0..30000 { let t: String = (0..(r.f() * 24.0) as usize).map(|_| c[(r.f() * c.len() as f32) as usize % c.len()]).collect(); let (mut g, ax, pen) = bang(); let _ = doc(&mut g, ax, &t, pen); }
    }
    #[test] fn khung_vua_du() { let (k, s) = khung("(E): x^2/25 + y^2/9 = 1").unwrap(); assert!(k[0] <= -6.0 && k[1] >= 6.0 && k[2] <= -4.0 && k[3] >= 4.0 && k[1] < 10.0, "{k:?}"); assert_eq!(s, [1.0, 1.0]); }
}
