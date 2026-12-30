//! Đồ thị tốc độ phản ứng và cân bằng hóa học: nồng độ theo thời gian, tốc độ trung bình, tốc độ thuận nghịch, K_C, chuyển dịch cân bằng.
use crate::{geo::{Pen, P}, hoa::{Chat, Pt}, phanung::*};

const W: f32 = 620.0; const H: f32 = 380.0;
fn cong(f: impl Fn(f64) -> f64, x0: f32, x1: f32, top: f64) -> Vec<P> { (0..=90).map(|i| { let t = i as f64 / 90.0; [x0 + (x1 - x0) * t as f32, -(f(t) / top) as f32 * (H - 60.0)] }).collect() }
fn tat_ca(p: &Pt) -> Vec<&Chat> { p.trai.iter().chain(&p.phai).collect() }
/// Hệ số có dấu: chất đầu âm, sản phẩm dương.
fn nu(p: &Pt) -> Result<Vec<f64>, String> { let l = p.trai.len(); tat_ca(p).iter().enumerate().map(|(i, c)| he_so(c).map(|h| if i < l { -h } else { h })).collect() }
/// Chất rắn, chất lỏng nguyên chất không có mặt trong biểu thức K_C.
fn trong_kc(c: &Chat) -> Result<bool, String> {
    let t = trang_thai(c); if !t.is_empty() { return Ok(!matches!(t.as_str(), "s" | "l" | "r")); }
    let kl = c.dien == 0 && c.dem.iter().any(|d| matches!(d.0.as_str(), "Li" | "Na" | "K" | "Mg" | "Ca" | "Ba" | "Al" | "Zn" | "Fe" | "Cu" | "Ag" | "Pb" | "Cr" | "Mn" | "Ni" | "Sn" | "Si")) || matches!(c.thuan.as_str(), "C" | "S" | "P"); if kl { Err(format!("Ghi trạng thái của {0}: {0}(s) hoặc {0}(aq)", c.thuan)) } else { Ok(true) }
}
fn ban_dau(n: &Nhap, k: usize) -> Result<Vec<f64>, String> { let v = day_so(n.lay(&["bandau", "bd"]).ok_or("Thiếu dòng Ban đầu")?)?; if v.len() != k { return Err(format!("Ban đầu cần {k} số, mỗi chất một số")); } if v.iter().any(|x| *x < 0.0) { return Err("Nồng độ không âm".into()); } Ok(v) }
fn m(v: f64) -> String { nghia(v, 3) }

pub fn nong_do(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["bandau", "bd"])?; let p = phuong_trinh(n.dong_dau("Thiếu phương trình")?)?; if p.hai_chieu { return Err("Phản ứng thuận nghịch: dùng bài Cân bằng hóa học".into()); } let (v, c) = (nu(&p)?, tat_ca(&p)); let c0 = ban_dau(n, c.len())?;
    let het = (0..p.trai.len()).map(|i| c0[i] / -v[i]).fold(f64::MAX, f64::min); if het <= 0.0 { return Err("Nồng độ đầu của các chất phản ứng phải lớn hơn 0".into()); } let sau: Vec<f64> = (0..c.len()).map(|i| (c0[i] + v[i] * het).max(0.0)).collect();
    let mut b = Ban::moi(pen); do_thi_c(&mut b, &c, &c0, &sau, "t"); b.y = 60.0; b.pt(0.0, "", &nguon(&p))?; Ok(b.xong(""))
}
/// Viết lại phương trình với hệ số đã có để đưa sang `hoa::viet_dong`.
fn nguon(p: &Pt) -> String { let f = |v: &[Chat]| v.iter().map(|c| format!("{}{}{}", c.he, ten(c), match c.khi { '↑' => "^", '↓' => "v", _ => "" })).collect::<Vec<_>>().join(" + "); format!("{} {} {}", f(&p.trai), if p.hai_chieu { "<=>" } else { "->" }, f(&p.phai)) }
fn do_thi_c(b: &mut Ban, c: &[&Chat], c0: &[f64], sau: &[f64], truc: &str) {
    let top = c0.iter().chain(sau).fold(1e-9f64, |a, v| a.max(*v)); b.truc([0.0, 0.0], W + 40.0, H, truc, "C (M)"); b.ghi([-16.0, 20.0], 26.0, "O", 1); let mut ghi = vec![]; let mut dau: Vec<f32> = vec![];
    for i in 0..c.len() { let v = cong(|t| c0[i] + (sau[i] - c0[i]) * (1.0 - (-6.0 * t).exp()), 0.0, W, top); b.ke(&v); ghi.push((v[v.len() - 1][1].min(-14.0), format!("‹{}›: {} M", c[i].thuan, m(sau[i])))); let y = v[0][1]; if c0[i] > 0.0 && dau.iter().all(|d| (d - y).abs() > 26.0) { b.vach([0.0, y], false, &m(c0[i])); dau.push(y); } }
    // chừa mũi tên trục hoành
    b.ten_duong(W, ghi);
}

pub fn so_lieu(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["chat", "t", "c", "khoang", "donvi"])?; let p = phuong_trinh(n.dong_dau("Thiếu phương trình")?)?; let c = tat_ca(&p); let i = match n.lay(&["chat"]) { Some(s) => tim_chat(&c, s)?, None => 0 }; let v = nu(&p)?[i];
    let (t, y) = (day_so(n.lay(&["t"]).ok_or("Thiếu dòng t")?)?, day_so(n.lay(&["c"]).ok_or("Thiếu dòng C")?)?); if t.len() != y.len() || t.len() < 2 || t.len() > 20 { return Err("Dòng t và dòng C cần cùng số giá trị, ít nhất 2".into()); } if t[0] < 0.0 || t.windows(2).any(|w| w[0] >= w[1]) { return Err("Thời gian phải tăng dần".into()); } if y.iter().any(|v| *v < 0.0) || y.iter().all(|v| *v == 0.0) { return Err("Nồng độ không âm".into()); }
    let k = match n.lay(&["khoang"]) { Some(s) => { let k = day_so(s)?; if k.len() != 2 { return Err("Khoảng cần hai thời điểm, ví dụ: 0 6".into()); } let f = |x: f64| t.iter().position(|q| (q - x).abs() < 1e-9).ok_or_else(|| format!("Không có thời điểm {} trong dòng t", so(x, 3))); (f(k[0])?, f(k[1])?) } None => (0, t.len() - 1) }; if k.0 >= k.1 { return Err("Khoảng: thời điểm đầu phải nhỏ hơn thời điểm sau".into()); }
    let dv = n.lay(&["donvi"]).unwrap_or("s").to_string(); if dv.len() > 8 { return Err("Đơn vị thời gian: s, min, h".into()); }
    let ten = &c[i].thuan; let mut b = Ban::moi(pen); let (tm, cm) = (t[t.len() - 1], y.iter().fold(0.0f64, |a, v| a.max(*v))); let at = |a: f64, c: f64| -> P { [(a / tm) as f32 * (W - 40.0), -(c / cm) as f32 * (H - 60.0)] };
    b.truc([0.0, 0.0], W + 30.0, H, &format!("t ({dv})"), &format!("C_{{‹{ten}›}} (M)"));
    // trơn và không vượt quá các điểm đo
    let q: Vec<P> = t.iter().zip(&y).map(|(a, c)| at(*a, *c)).collect(); b.ke(&don_dieu(&q)); for g in &q { b.net.cham(*g, 5.0 + pen.base * 0.5); }
    let (mut xt, mut yt): (Vec<f32>, Vec<f32>) = (vec![], vec![]); for (g, (a, c)) in q.iter().zip(t.iter().zip(&y)) { if xt.iter().all(|x| (x - g[0]).abs() > 46.0) { b.vach([g[0], 0.0], true, &so(*a, 3)); xt.push(g[0]); } if yt.iter().all(|x| (x - g[1]).abs() > 26.0) && g[1] < -14.0 { b.vach([0.0, g[1]], false, &so(*c, 4)); yt.push(g[1]); } }
    for g in [q[k.0], q[k.1]] { if g[0] > 1.0 { b.dut(&[[g[0], 0.0], g, [0.0, g[1]]]); } }
    let tb = (y[k.1] - y[k.0]) / (t[k.1] - t[k.0]) / v; if tb < 0.0 { return Err(format!("Nồng độ {ten} thay đổi ngược với phương trình")); }
    b.y = 70.0; let dau = if v < 0.0 { "−" } else { "" }; let a = v.abs(); let mut ps = vec![Manh::C("v_{tb} =".into())]; let he = |ps: &mut Vec<Manh>| { if a != 1.0 { ps.push(Manh::C(dau.into())); ps.push(Manh::Ps("1".into(), so(a, 2))); ps.push(Manh::C("⋅".into())); } else if !dau.is_empty() { ps.push(Manh::C(dau.into())); } };
    he(&mut ps); ps.push(Manh::Ps(format!("ΔC_{{‹{ten}›}}"), "Δt".into())); ps.push(Manh::C("=".into())); he(&mut ps); ps.push(Manh::Ps(format!("{} − {}", so(y[k.1], 5), so(y[k.0], 5)), format!("{} − {}", so(t[k.1], 3), so(t[k.0], 3)))); ps.push(Manh::C(format!("= {} M/{dv}", nghia(tb, 3)))); b.loi_ps(0.0, &ps); Ok(b.xong(""))
}
/// Đường cong đơn điệu giữa các điểm đo (nội suy Hermite, độ dốc theo trung bình điều hòa).
fn don_dieu(q: &[P]) -> Vec<P> {
    let n = q.len(); let s: Vec<f32> = q.windows(2).map(|w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0])).collect(); let mut d = vec![0.0; n]; d[0] = s[0]; d[n - 1] = s[n - 2]; for i in 1..n - 1 { d[i] = if s[i - 1] * s[i] <= 0.0 { 0.0 } else { 2.0 * s[i - 1] * s[i] / (s[i - 1] + s[i]) }; }
    if n > 2 { d[0] = (1.5 * s[0] - 0.5 * d[1]).clamp(s[0].min(0.0) * 3.0, s[0].max(0.0) * 3.0); d[n - 1] = (1.5 * s[n - 2] - 0.5 * d[n - 2]).clamp(s[n - 2].min(0.0) * 3.0, s[n - 2].max(0.0) * 3.0); }
    let mut o = vec![q[0]]; for i in 0..n - 1 { let h = q[i + 1][0] - q[i][0]; for k in 1..=16 { let t = k as f32 / 16.0; let (t2, t3) = (t * t, t * t * t); o.push([q[i][0] + h * t, (2.0 * t3 - 3.0 * t2 + 1.0) * q[i][1] + (t3 - 2.0 * t2 + t) * h * d[i] + (3.0 * t2 - 2.0 * t3) * q[i + 1][1] + (t3 - t2) * h * d[i + 1]]); } } o
}

pub fn yeu_to(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["khi", "yeuto"])?; let p = phuong_trinh(n.dong_dau("Thiếu phương trình")?)?; let k = n.lay(&["khi"]).ok_or("Thiếu dòng Khí")?; let i = tim_chat(&p.phai.iter().collect::<Vec<_>>(), k)?; let ten = &p.phai[i].thuan;
    let (a, c) = match gon(n.lay(&["yeuto"]).unwrap_or("xúc tác")).as_str() { "xuctac" | "xt" => ("có xúc tác", "không có xúc tác"), "nhietdo" => ("nhiệt độ cao", "nhiệt độ thấp"), "bemat" | "dientichbemat" => ("dạng bột", "dạng viên"), _ => return Err("Yếu tố: xúc tác, nhiệt độ hoặc bề mặt".into()) };
    let mut b = Ban::moi(pen); b.truc([0.0, 0.0], W, H, "t", &format!("V_{{‹{ten}›}}")); b.ghi([-16.0, 20.0], 26.0, "O", 1); let f = |k: f64| move |t: f64| 1.0 - (-k * t).exp(); let (u, v) = (cong(f(13.0), 0.0, W - 30.0, 1.0), cong(f(4.6), 0.0, W - 30.0, 1.0)); let y = -(H - 60.0);
    b.ke(&u); b.ke(&v); b.dut(&[[0.0, y], [W - 30.0, y]]); // tên ghi sát đường: đường nhanh ở phía trên, đường chậm ở phía dưới
    let g = v[24]; b.manh(&[[g[0] + 6.0, g[1] + 6.0], [g[0] + 46.0, g[1] + 46.0]]); b.ghi([g[0] + 54.0, g[1] + 56.0], 27.0, c, -1); let g = u[15]; b.manh(&[[g[0] - 2.0, g[1] - 7.0], [g[0] + 28.0, y - 26.0]]); b.ghi([g[0] + 38.0, y - 34.0], 27.0, a, -1); b.y = 60.0; b.pt(0.0, "", &nguon(&p))?; b.loi(0.0, "Lượng khí thu được như nhau, thời gian phản ứng khác nhau."); Ok(b.xong(""))
}

pub fn thuan_nghich(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&[])?; let p = phuong_trinh(n.dong_dau("Thiếu phương trình")?)?; if !p.hai_chieu { return Err("Phản ứng thuận nghịch viết bằng dấu <=>".into()); }
    let mut b = Ban::moi(pen); b.truc([0.0, 0.0], W, H, "t", "v"); b.ghi([-16.0, 20.0], 26.0, "O", 1); let e = 0.42; let k = 6.0; let (t, d) = (cong(|t| e + (1.0 - e) * (-k * t).exp(), 0.0, W - 30.0, 1.0), cong(|t| e * (1.0 - (-k * t).exp()), 0.0, W - 30.0, 1.0)); b.ke(&t); b.ke(&d);
    let x = 0.72 * (W - 30.0); let y = -(H - 60.0) * e as f32; b.dut(&[[x, 0.0], [x, y]]); b.ghi([x, 26.0], 27.0, "t_{cb}", 0); b.ghi([t[14][0] + 14.0, t[14][1] - 18.0], 30.0, "v_{t}", -1); b.ghi([d[14][0] + 14.0, d[14][1] + 26.0], 30.0, "v_{n}", -1); b.ghi([x + 6.0, y - 26.0], 28.0, "v_{t} = v_{n}", -1);
    b.y = 64.0; b.pt(0.0, "", &nguon(&p))?; b.loi(0.0, "Từ thời điểm t_{cb}: v_{t} = v_{n} ≠ 0, phản ứng đạt trạng thái cân bằng."); Ok(b.xong(""))
}

struct Can { p: Pt, nu: Vec<f64>, co: Vec<bool>, c0: Vec<f64>, cb: Vec<f64>, k: f64 }
fn doc_can(n: &Nhap) -> Result<Can, String> {
    let p = phuong_trinh(n.dong_dau("Thiếu phương trình")?)?; if !p.hai_chieu { return Err("Phản ứng thuận nghịch viết bằng dấu <=>".into()); } let c = tat_ca(&p); let nu = nu(&p)?; let co: Vec<bool> = c.iter().map(|c| trong_kc(c)).collect::<Result<_, _>>()?; let c0 = ban_dau(n, c.len())?;
    let s = n.lay(&["canbang", "cb"]).ok_or("Thiếu dòng Cân bằng, ví dụ: Cân bằng: NH3 0,8")?; let (i, x) = chat_so(&c, s)?; if !co[i] { return Err("Chọn chất khí hoặc chất tan".into()); } let xi = (x - c0[i]) / nu[i]; let cb: Vec<f64> = (0..c.len()).map(|j| c0[j] + nu[j] * xi).collect();
    if let Some(j) = (0..c.len()).find(|&j| co[j] && cb[j] <= 1e-12) { return Err(format!("Nồng độ {} lúc cân bằng phải lớn hơn 0, xem lại số liệu", c[j].thuan)); } if xi.abs() < 1e-12 { return Err("Nồng độ lúc cân bằng trùng với ban đầu".into()); } let k = kc(&nu, &co, &cb); if !co.contains(&true) || !k.is_finite() || k <= 0.0 { return Err("Không tính được hằng số cân bằng".into()); } Ok(Can { nu, co, c0, cb, k, p })
}
/// "NH3 0,8" hoặc "NH3 = 0,8".
fn chat_so(c: &[&Chat], s: &str) -> Result<(usize, f64), String> { let s = s.replace('=', " "); let (a, b) = s.trim().split_once(' ').ok_or("Cần một chất và một số, ví dụ: NH3 0,8")?; Ok((tim_chat(c, a)?, doc_so(b.trim().trim_end_matches('M'))?)) }
fn kc(nu: &[f64], co: &[bool], c: &[f64]) -> f64 { (0..c.len()).filter(|&i| co[i]).map(|i| nu[i] * c[i].ln()).sum::<f64>().exp() }
fn bieu_thuc(q: &Can) -> [Manh; 2] {
    let c = tat_ca(&q.p); let mu = |h: f64| if h == 1.0 { String::new() } else { format!("^{{{}}}", so(h, 2)) }; let f = |s: f64, so_: bool| { let v: Vec<String> = (0..c.len()).filter(|&i| q.co[i] && q.nu[i] * s > 0.0).map(|i| if so_ { format!("{}{}", m(q.cb[i]), mu(q.nu[i].abs())) } else { format!("[‹{}›]{}", c[i].thuan, mu(q.nu[i].abs())) }).collect(); if v.is_empty() { "1".into() } else { v.join("⋅") } };
    if (0..c.len()).all(|i| !q.co[i] || q.nu[i] > 0.0) { return [Manh::C(f(1.0, false)), Manh::C(f(1.0, true))]; } [Manh::Ps(f(1.0, false), f(-1.0, false)), Manh::Ps(f(1.0, true), f(-1.0, true))]
}
/// Chỉ giữ các chất có nồng độ thay đổi.
fn loc<T: Clone>(q: &Can, v: &[T]) -> Vec<T> { v.iter().zip(&q.co).filter(|a| *a.1).map(|a| a.0.clone()).collect() }

pub fn can_bang(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["bandau", "bd", "canbang", "cb"])?; let q = doc_can(n)?; let c = tat_ca(&q.p); let mut b = Ban::moi(pen); do_thi_c(&mut b, &loc(&q, &c), &loc(&q, &q.c0), &loc(&q, &q.cb), "t"); let x = 0.72 * W; b.dut(&[[x, 0.0], [x, -(H - 40.0)]]); b.ghi([x, 26.0], 27.0, "t_{cb}", 0);
    b.y = 64.0; b.pt(0.0, "", &nguon(&q.p))?; let [u, v] = bieu_thuc(&q); b.loi_ps(0.0, &[Manh::C("K_{C} =".into()), u, Manh::C("=".into()), v, Manh::C(format!("{} {}", if (doc_so(&nghia(q.k, 3)).unwrap_or(0.0) - q.k).abs() < 1e-9 { "=" } else { "≈" }, nghia(q.k, 3)))]); Ok(b.xong(""))
}

pub fn chuyen_dich(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    n.chi(&["bandau", "bd", "canbang", "cb", "them", "bot", "nen", "gian"])?; let q = doc_can(n)?; let c = tat_ca(&q.p); let mut sau = q.cb.clone(); let mot = ["them", "bot", "nen", "gian"].iter().filter(|k| n.lay(&[k]).is_some()).count(); if mot != 1 { return Err("Cần đúng một dòng: Thêm, Bớt, Nén hoặc Giãn".into()); }
    let (noi, ly) = if let Some(s) = n.lay(&["them"]) { let (i, x) = chat_so(&c, s)?; if x <= 0.0 { return Err("Lượng thêm phải dương".into()); } if !q.co[i] { return Err("Thêm chất rắn, chất lỏng không làm chuyển dịch cân bằng".into()); } sau[i] += x; (format!("thêm ‹{}›", c[i].thuan), format!("tăng nồng độ ‹{}›", c[i].thuan)) }
        else if let Some(s) = n.lay(&["bot"]) { let (i, x) = chat_so(&c, s)?; if x <= 0.0 { return Err("Lượng bớt phải dương".into()); } if !q.co[i] { return Err("Bớt chất rắn, chất lỏng không làm chuyển dịch cân bằng".into()); } sau[i] -= x; if sau[i] <= 0.0 { return Err(format!("Chỉ còn {} M, không bớt được {} M", m(q.cb[i]), m(x))); } (format!("bớt ‹{}›", c[i].thuan), format!("giảm nồng độ ‹{}›", c[i].thuan)) }
        else { if let Some(c) = c.iter().zip(&q.co).find(|c| *c.1 && matches!(trang_thai(c.0).as_str(), "aq" | "dd")) { return Err(format!("{} ở trong dung dịch, áp suất không ảnh hưởng đáng kể", c.0.thuan)); } let (nen, k) = match n.so(&["nen"])? { Some(k) => (true, k), None => (false, n.so(&["gian"])?.unwrap_or(2.0)) }; if !(k > 1.0 && k <= 20.0) { return Err("Số lần nén, giãn từ 1 đến 20".into()); } for i in 0..sau.len() { if q.co[i] { sau[i] *= if nen { k } else { 1.0 / k }; } } if nen { ("tăng áp suất".into(), "tăng áp suất".to_string()) } else { ("giảm áp suất".into(), "giảm áp suất".to_string()) } };
    // tìm cân bằng mới: nồng độ mới sau + ν·x sao cho Q = K
    let (mut lo, mut hi) = (-1e12f64, 1e12f64); for i in 0..sau.len() { if q.co[i] { let e = -sau[i] / q.nu[i]; if q.nu[i] > 0.0 { lo = lo.max(e); } else { hi = hi.min(e); } } } if lo < -1e11 || hi > 1e11 { let r = sau.iter().fold(1.0f64, |a, v| a.max(*v)) * 1e3; lo = lo.max(-r); hi = hi.min(r); } let (l0, h0) = (lo, hi); let f = |x: f64| { let v: Vec<f64> = (0..sau.len()).map(|i| (sau[i] + q.nu[i] * x).max(1e-300)).collect(); (0..v.len()).filter(|&i| q.co[i]).map(|i| q.nu[i] * v[i].ln()).sum::<f64>() - q.k.ln() }; for _ in 0..200 { let x = (lo + hi) / 2.0; if f(x) > 0.0 { hi = x; } else { lo = x; } } let x = ((lo + hi) / 2.0).clamp(l0, h0); let moi: Vec<f64> = (0..sau.len()).map(|i| sau[i] + q.nu[i] * x).collect(); let lon = sau.iter().fold(0.0f64, |a, v| a.max(*v)); let dung = x.abs() < 1e-6 * lon;
    let (c2, cb, s2, m2) = (loc(&q, &c), loc(&q, &q.cb), loc(&q, &sau), loc(&q, &moi)); let c1 = loc(&q, &q.c0); let top = c1.iter().chain(&cb).chain(&s2).chain(&m2).fold(0.0f64, |a, v| a.max(*v)); let mut b = Ban::moi(pen); let (w, x1) = (820.0, 380.0); b.truc([0.0, 0.0], w + 40.0, H, "t", "C (M)"); b.ghi([-16.0, 20.0], 26.0, "O", 1); b.dut(&[[x1, 0.0], [x1, -(H - 40.0)]]); b.ghi([x1, 27.0], 27.0, &noi, 0);
    let mut ghi = vec![]; let mut dau: Vec<f32> = vec![]; for i in 0..c2.len() { let g = |a: f64, z: f64| move |t: f64| a + (z - a) * (1.0 - (-7.0 * t).exp()); let u = cong(g(c1[i], cb[i]), 0.0, x1, top); let v = cong(g(s2[i], m2[i]), x1, w, top); let mut l = u.clone(); if (s2[i] - cb[i]).abs() > 1e-9 { l.push(v[0]); } l.extend(&v[1..]); b.ke(&l); ghi.push((v[v.len() - 1][1].min(-14.0), format!("‹{}›: {} M", c2[i].thuan, m(m2[i])))); if c1[i] > 0.0 && dau.iter().all(|d| (d - u[0][1]).abs() > 26.0) { b.vach([0.0, u[0][1]], false, &m(c1[i])); dau.push(u[0][1]); } } b.ten_duong(w, ghi);
    b.y = 64.0; b.pt(0.0, "", &nguon(&q.p))?; b.loi(0.0, &format!("Cân bằng thứ nhất: {}.", (0..c2.len()).map(|i| format!("[‹{}›] = {} M", c2[i].thuan, m(cb[i]))).collect::<Vec<_>>().join("; ")));
    b.loi(0.0, &if dung { format!("Khi {ly}, cân bằng không chuyển dịch vì tổng số mol khí hai vế bằng nhau.") } else { format!("Khi {ly}, cân bằng chuyển dịch theo chiều {}. K_{{C}} không đổi.", if x > 0.0 { "thuận" } else { "nghịch" }) }); Ok(b.xong(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feel;
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: Feel { contrast: 0.6, direction: false, kind: 0 } };
    #[test] fn tinh_kc() { let k = kc(&[-1.0, -3.0, 2.0], &[true; 3], &[0.6, 1.8, 0.8]); assert!((k - 0.64 / (0.6 * 5.832)).abs() < 1e-9, "{k}"); assert!((kc(&[-1.0, 1.0, 1.0], &[false, false, true], &[1.0, 1.0, 0.02]) - 0.02).abs() < 1e-12); }
    #[test] fn bao_loi() {
        for (k, t, e) in [(7, "CaCO3 <=> CaO + CO2\nBan đầu: 1 0 0\nCân bằng: CO2 0,1", "trạng thái"), (7, "N2 + 3H2 <=> 2NH3\nBan đầu: 1 3 0\nCân bằng: NH3 2", "lớn hơn 0"), (8, "H2(g) + I2(g) <=> 2HI(g)\nBan đầu: 1 1 0\nCân bằng: HI 1\nThêm: H2 1\nNén: 2", "đúng một dòng"), (3, "N2 + 2H2 -> 2NH3\nBan đầu: 1 1 0", "chưa cân bằng"), (4, "A -> B\nt: 0 1\nC: 1 0,5", "")] { let r = dung(k, t, PEN); let r = r.err().unwrap_or_else(|| panic!("{t}")); assert!(r.contains(e), "{t}: {r}"); }
        assert!(dung(8, "H2(g) + I2(g) <=> 2HI(g)\nBan đầu: 1 1 0\nCân bằng: HI 1\nNén: 2", PEN).is_ok()); assert!(dung(8, "CaCO3(s) <=> CaO(s) + CO2(g)\nBan đầu: 1 0 0\nCân bằng: CO2 0,1\nGiãn: 2", PEN).is_ok());
    }
}
