//! Nhóm "Nguyên tử, liên kết" của nút Hóa: danh sách bài, bảng hình học phân tử, liên kết ion, kim loại, hydrogen.
//! Các phần khác: `bankinh.rs`, `orbital.rs`, và `phantu.rs` (phân tử xoay được). Xem thử không cần Windows: `cargo run --example soat_lienket -- /tmp`
use crate::{bankinh::{self, la_kim_loai, ten_hat}, geo::{Pen, P}, hinhmau::cung, hoa, nguyento::{self, NT}, orbital, phantu::{self, DANG}, phanung::*};

pub const BAI: [Bai; 19] = [
    Bai { ten: "Bán kính nguyên tử", mau: "Chu kì: 1-6\nSố liệu: sách giáo khoa", nhac: "Chu kì: 1-6, 2-4 hoặc 3. Số liệu: sách giáo khoa, hoặc cộng hóa trị", ve: bankinh::bang },
    Bai { ten: "So sánh bán kính", mau: "Na Mg Al Si P S Cl", nhac: "Nhập các nguyên tử hoặc ion. Thêm số liệu (pm): Fe: 126", ve: bankinh::so_sanh },
    Bai { ten: "Nguyên tử và ion", mau: "Na Na+ Cl Cl-", nhac: "Nhập các nguyên tử và ion: Mg Mg2+ O O2-", ve: bankinh::so_sanh },
    Bai { ten: "Ion cùng số electron", mau: "O2- F- Na+ Mg2+ Al3+", nhac: "Nhập các ion: S2- Cl- K+ Ca2+", ve: bankinh::so_sanh },
    Bai { ten: "Xu hướng biến đổi", mau: "Tính chất: tất cả", nhac: "Tất cả, bán kính, độ âm điện, năng lượng ion hóa, tính kim loại hoặc tính phi kim", ve: bankinh::xu_huong },
    Bai { ten: "Đồ thị theo Z", mau: "Đại lượng: năng lượng ion hóa\nZ: 1-20", nhac: "Đại lượng: bán kính, độ âm điện hoặc năng lượng ion hóa. Z từ 1 đến 56", ve: bankinh::do_thi },
    Bai { ten: "Mức năng lượng", mau: "Fe", nhac: "Nhập kí hiệu nguyên tố, từ H đến Kr", ve: bankinh::muc },
    Bai { ten: "Mô hình nguyên tử", mau: "", nhac: "", ve: orbital::mo_hinh },
    Bai { ten: "Hình dạng orbital", mau: "s px py pz", nhac: "Nhập các orbital cần vẽ: s, px, py, pz", ve: orbital::hinh_dang },
    Bai { ten: "Lai hóa sp", mau: "BeH2\nVẽ: cả hai", nhac: "BeH2, BeCl2, CO2, C2H2. Vẽ: hình, ô (ô orbital) hoặc cả hai", ve: orbital::lai_hoa },
    Bai { ten: "Lai hóa sp²", mau: "C2H4\nVẽ: cả hai", nhac: "BF3, BCl3, C2H4, C6H6, HCHO. Vẽ: hình, ô (ô orbital) hoặc cả hai", ve: orbital::lai_hoa },
    Bai { ten: "Lai hóa sp³", mau: "CH4\nVẽ: cả hai", nhac: "CH4, NH3, H2O, C2H6, CCl4, SiH4. Vẽ: hình, ô (ô orbital) hoặc cả hai", ve: orbital::lai_hoa },
    Bai { ten: "Xen phủ orbital", mau: "s-s, s-p, p-p, bên", nhac: "Chọn kiểu, cách nhau bằng dấu phẩy: s-s, s-p, p-p, bên", ve: orbital::xen_phu },
    Bai { ten: "Liên kết σ, π", mau: "C2H4", nhac: "H2, HCl, Cl2, O2, N2, CH4, NH3, H2O, C2H4, C2H2", ve: orbital::trong_phan_tu },
    Bai { ten: "Phân cực liên kết", mau: "H-H\nH-Cl\nNa-Cl", nhac: "Mỗi dòng một liên kết, dùng độ âm điện Pauling", ve: bankinh::phan_cuc },
    Bai { ten: "Hình học phân tử", mau: "CO2 BF3 SO2 CH4 NH3 H2O\nS và O: cho - nhận", nhac: "Có cả PCl5, SF4, ClF3, XeF2, SF6, BrF5, XeF4, SO3, H2S, PH3. S và O: cho - nhận, hoặc nối đôi", ve: hinh_hoc },
    Bai { ten: "Liên kết ion", mau: "NaCl", nhac: "NaCl, MgO, CaCl2, Na2O, KF, Al2O3...", ve: lien_ket_ion },
    Bai { ten: "Liên kết kim loại", mau: "Na", nhac: "Nhập kim loại nhóm A: Na, Mg, Al, K, Ca", ve: kim_loai },
    Bai { ten: "Liên kết hydrogen", mau: "H2O", nhac: "H2O, HF, NH3, C2H5OH, hoặc hai chất: C2H5OH H2O. Nhiệt độ sôi: nhập \"nhiệt độ sôi\"", ve: hydrogen },
];

fn hinh_hoc(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập các chất, ví dụ CH4 NH3 H2O")?; n.chi(&["svao"])?; let doi = match n.lay(&["svao"]).map(gon).as_deref() { None => crate::lewis::noi_doi(), Some("cho-nhan" | "cho−nhan" | "chonhan") => false, Some("noidoi" | "doi") => true, _ => return Err("S và O: cho - nhận hoặc nối đôi".into()) }; let mut v = vec![];
    for t in s.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()) { let i = phantu::tim(t, doi).ok_or_else(|| format!("Chưa có {t}. Có các chất: {}", DANG[..20].iter().map(|q| q.ten).collect::<Vec<_>>().join(", ")))?; if !v.contains(&i) { v.push(i); } } if v.is_empty() { return Err("Nhập các chất, ví dụ CH4 NH3 H2O".into()); } if v.len() > 12 { return Err("Nhiều nhất 12 chất".into()); }
    let mut b = Ban::moi(pen); let cot = if v.len() == 4 { 4 } else { v.len().min(6) }; let w = 370.0; let h = 480.0;
    for (k, i) in v.iter().enumerate() { let o = [(k % cot) as f32 * w, (k / cot) as f32 * h]; let q = &DANG[*i]; phantu::ve_dang(&mut b.net, *i, o); let mut y = o[1] + 178.0; let mut l = vec![format!("‹{}›: {}", q.ten, q.cong), q.dang.to_string(), format!("góc {}", q.goc)]; if !q.lai.is_empty() { l.push(format!("lai hóa {}", q.lai)); } for t in l { b.ghi([o[0], y], 27.0, &t, 0); y += 38.0; } }
    b.y = (v.len().div_ceil(cot) - 1) as f32 * h + 340.0; if v.iter().any(|i| DANG[*i].cong.contains('E')) { b.loi(-150.0, "A: nguyên tử trung tâm, X: nguyên tử liên kết với A, E: cặp electron riêng của A."); b.loi(-150.0, "Cặp electron riêng chiếm khoảng không gian rộng hơn nên đẩy mạnh hơn, làm góc liên kết nhỏ lại."); } else { b.loi(-150.0, "A: nguyên tử trung tâm, X: nguyên tử liên kết với A."); } Ok(b.xong(""))
}

/// Vỏ electron theo lớp quanh hạt nhân. Trả về bán kính ngoài cùng.
fn vo(b: &mut Ban, o: P, z: usize, lop: &[u8], them: &[bool]) -> f32 {
    b.ke(&cung(o[0], o[1], 25.0, 25.0, 0.0, 360.0)); b.ghi(o, 22.0, &format!("+{z}"), 0); let mut r = 25.0;
    for (i, k) in lop.iter().enumerate() { r = 50.0 + 25.0 * i as f32; b.manh(&cung(o[0], o[1], r, r, 0.0, 360.0)); let ngoai = i + 1 == lop.len();
        for j in 0..*k as usize { let g = if *k <= 8 { let cap = (j % 4) as f32 * 90.0 - 90.0; let le = if *k as usize > 4 && j % 4 + 4 < *k as usize { 6.5 / r } else { 0.0 }; cap.to_radians() + if j < 4 { -le } else { le } } else { std::f32::consts::TAU * j as f32 / *k as f32 }; let p = [o[0] + r * g.cos(), o[1] + r * g.sin()]; if ngoai && them.get(j) == Some(&true) { b.manh(&cung(p[0], p[1], 8.0, 8.0, 0.0, 360.0)); } else { b.cham(p, 4.6); } } }
    r
}
fn so_lop(z: usize) -> Vec<u8> { let mut o: Vec<u8> = vec![]; for (n, _, k) in nguyento::phan_lop(z) { if o.len() < n as usize { o.resize(n as usize, 0); } o[n as usize - 1] += k; } o }
fn he(k: i64) -> String { if k == 1 { String::new() } else { k.to_string() } }
fn lien_ket_ion(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập một hợp chất ion, ví dụ NaCl")?; n.chi(&[])?; let c = hoa::chat(s)?; if c.dem.len() != 2 || c.dien != 0 || c.mo { return Err("Nhập hợp chất của kim loại nhóm A với phi kim, ví dụ MgO".into()); }
    let z = |i: usize| nguyento::tim(&c.dem[i].0).ok_or("Chưa đọc được công thức"); let ((a, na), (x, nx)) = ((z(0)?, c.dem[0].1), (z(1)?, c.dem[1].1)); let hoa = |z: usize| { let (c, _) = nguyento::cho(z); if c < 2 { c as i64 + 1 } else if c > 11 { c as i64 - 9 } else { 0 } }; let (p, q) = (hoa(a), 8 - hoa(x)); if !la_kim_loai(a) || !(1..=3).contains(&p) || a > 20 || la_kim_loai(x) || !(1..=3).contains(&q) || x > 18 || x < 7 { return Err("Vẽ được với Li, Na, K, Be, Mg, Ca, Al và N, O, F, P, S, Cl".into()); }
    if p * na != q * nx { let g = |mut a: i64, mut b: i64| { while b != 0 { (a, b) = (b, a % b); } a }; let k = p * q / g(p, q); return Err(format!("Công thức đúng là {}{}{}{}", NT[a - 1].0, he(k / p), NT[x - 1].0, he(k / q))); } if NT[a - 1].3 as f64 + 1.7 > NT[x - 1].3 as f64 + 1e-6 { return Err(format!("Hiệu độ âm điện của {} và {} nhỏ hơn 1,7, không phải liên kết ion điển hình", NT[a - 1].0, NT[x - 1].0)); }
    let mut b = Ban::moi(pen); let (la, lx) = (so_lop(a), so_lop(x)); let (ra, rx) = (25.0 + 25.0 * la.len() as f32, 25.0 + 25.0 * lx.len() as f32); let mut o = 0.0; let hh = ra.max(rx) + 34.0;
    // trước khi cho nhận: nguyên tử trung hòa
    let cho = |b: &mut Ban, x: &mut f32, k: i64, r: f32| { if k > 1 { b.ghi([*x, 0.0], 40.0, &k.to_string(), -1); *x += 38.0; } *x += r; }; cho(&mut b, &mut o, na, ra); vo(&mut b, [o, 0.0], a, &la, &[]); b.ghi([o, hh], 30.0, NT[a - 1].0, 0); o += ra + 36.0; b.ghi([o, 0.0], 38.0, "+", 0); o += 36.0; cho(&mut b, &mut o, nx, rx); vo(&mut b, [o, 0.0], x, &lx, &[]); b.ghi([o, hh], 30.0, NT[x - 1].0, 0); o += rx + 34.0; b.mui([o, 0.0], [o + 110.0, 0.0], 0.9); o += 150.0;
    let ngoac = |b: &mut Ban, o: P, r: f32, t: &str| { for s in [-1.0f32, 1.0] { let x = o[0] + s * (r + 16.0); b.ke(&[[x - 10.0 * s, -r - 8.0], [x, -r - 8.0], [x, r + 8.0], [x - 10.0 * s, r + 8.0]]); } b.ghi([o[0] + r + 24.0, -r - 10.0], 30.0, t, -1); }; let dien = |k: i64, d: char| format!("{}{d}", he(k)); let la2: Vec<u8> = la[..la.len() - 1].to_vec(); let ra2 = 25.0 + 25.0 * la2.len() as f32; let mut lx2 = lx.clone(); *lx2.last_mut().unwrap() += q as u8; let moi: Vec<bool> = (0..8).map(|i| i >= 8 - q as usize).collect();
    o += 10.0; cho(&mut b, &mut o, na, ra2 + 20.0); vo(&mut b, [o, 0.0], a, &la2, &[]); ngoac(&mut b, [o, 0.0], ra2, &dien(p, '+')); b.ghi([o, hh], 30.0, &ten_hat(a, p), 0); o += ra2 + 86.0; cho(&mut b, &mut o, nx, rx + 20.0); vo(&mut b, [o, 0.0], x, &lx2, &moi); ngoac(&mut b, [o, 0.0], rx, &dien(q, '−')); b.ghi([o, hh], 30.0, &ten_hat(x, -q), 0);
    b.y = hh + 44.0; let (sa, sx) = (NT[a - 1].0, NT[x - 1].0); b.loi(0.0, &format!("{sa} → {} + {}e", ten_hat(a, p), he(p))); b.loi(0.0, &format!("{sx} + {}e → {}", he(q), ten_hat(x, -q))); b.loi(0.0, &format!("{}{} + {}{} → ‹{}›", he(na), ten_hat(a, p), he(nx), ten_hat(x, -q), c.thuan)); b.loi(0.0, "Liên kết ion: lực hút tĩnh điện giữa các ion mang điện tích trái dấu."); Ok(b.xong("Vòng tròn nhỏ là electron nhận thêm"))
}

fn kim_loai(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập một kim loại, ví dụ Na")?; n.chi(&[])?; let z = nguyento::tim(s).filter(|z| la_kim_loai(*z)).ok_or("Nhập kí hiệu một kim loại, ví dụ Mg")?; let (c, _) = nguyento::cho(z); let p = if c < 2 { c as i64 + 1 } else if ["Al", "Ga", "In"].contains(&s) { 3 } else { return Err("Nhập kim loại nhóm A: Li, Na, K, Be, Mg, Ca, Ba, Al".into()) };
    let mut b = Ban::moi(pen); let (w, h) = (118.0, 104.0); for i in 0..3 { for j in 0..5 { let o = [j as f32 * w + if i % 2 == 1 { w / 2.0 } else { 0.0 }, i as f32 * h]; b.ke(&cung(o[0], o[1], 33.0, 33.0, 0.0, 360.0)); b.ghi(o, 25.0, &ten_hat(z, p), 0); } }
    // số electron tự do đúng bằng tổng điện tích dương
    let mut cho: Vec<P> = vec![]; for i in 0..4 { for j in 0..6 { let le = i % 2 == 1; let o = [j as f32 * w + if le { 0.0 } else { w / 2.0 } - w * 0.5, i as f32 * h - h * 0.5]; cho.push([o[0] + if (i + j) % 2 == 0 { 9.0 } else { -9.0 }, o[1] + if j % 2 == 0 { 7.0 } else { -8.0 }]); } } for i in 0..3 { for j in 0..6 { cho.push([j as f32 * w - w / 2.0 + if i % 2 == 1 { w / 2.0 } else { 0.0 }, i as f32 * h + if j % 2 == 0 { 9.0 } else { -9.0 }]); } }
    let ion = |p: P| (0..3).any(|i| (0..5).any(|j| (p[0] - (j as f32 * w + if i % 2 == 1 { w / 2.0 } else { 0.0 })).hypot(p[1] - i as f32 * h) < 41.0)); cho.retain(|p| !ion(*p)); let can = 15 * p as usize; let mut them: Vec<P> = cho.iter().map(|q| [q[0] + 17.0, q[1] + 3.0]).filter(|p| !ion(*p)).collect(); let k = cho.len(); let buoc = if can < k { k as f32 / can as f32 } else { 1.0 }; let mut e: Vec<P> = (0..can.min(k)).map(|i| cho[(i as f32 * buoc) as usize]).collect(); them.truncate(can - e.len()); e.extend(them); let du = e.len(); for q in &e { b.cham(*q, 4.6); } debug_assert!(du <= can);
    let x = 5.0 * w + 50.0; b.ke(&cung(x, 40.0, 16.0, 16.0, 0.0, 360.0)); b.ghi([x + 30.0, 40.0], 27.0, "ion dương kim loại", -1); b.cham([x, 100.0], 4.6); b.ghi([x + 30.0, 100.0], 27.0, "electron hóa trị tự do", -1); b.y = 2.0 * h + 100.0; b.loi(-40.0, "Liên kết kim loại: lực hút tĩnh điện giữa các electron hóa trị tự do và các ion dương kim loại ở nút mạng."); b.loi(-40.0, "Nhờ electron tự do, kim loại dẫn điện, dẫn nhiệt, dẻo và có ánh kim."); Ok(b.xong(""))
}

fn hydrogen(n: &Nhap, pen: Pen) -> Result<Ra, String> {
    let s = n.dong_dau("Nhập H2O, HF, NH3 hoặc C2H5OH")?; if gon(s).starts_with("nhietdosoi") { n.chi(&[])?; return nhiet_do_soi(pen); } n.chi(&[])?; let v: Vec<&str> = s.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()).collect(); let co = |t: &str| ["H2O", "HF", "NH3", "C2H5OH", "CH3OH"].contains(&t); if v.is_empty() || v.len() > 2 || !v.iter().all(|t| co(t)) { return Err("Nhập một hoặc hai chất trong: H2O, HF, NH3, CH3OH, C2H5OH".into()); }
    let mut b = Ban::moi(pen); let noi = |b: &mut Ban, a: P, c: P| { let d = [c[0] - a[0], c[1] - a[1]]; let l = d[0].hypot(d[1]); let u = [d[0] / l, d[1] / l]; b.ke(&[[a[0] + u[0] * 22.0, a[1] + u[1] * 22.0], [c[0] - u[0] * 22.0, c[1] - u[1] * 22.0]]); }; let cham = |b: &mut Ban, a: P, c: P| { let d = [c[0] - a[0], c[1] - a[1]]; let l = d[0].hypot(d[1]); let m = ((l - 44.0) / 11.0).round().max(2.0); for i in 0..=m as i32 { let t = (22.0 + (l - 44.0) * i as f32 / m) / l; b.cham([a[0] + d[0] * t, a[1] + d[1] * t], 2.8); } };
    let hat = |t: &str| match t { "HF" => "F", "NH3" => "N", _ => "O" }; let m = 4; let (bk, bh) = (76.0, 100.0); let xich: Vec<&str> = (0..m).map(|i| v[i % v.len()]).collect(); let mut x = 0.0; let mut truoc: Option<P> = None;
    // chuỗi X-H...Y: mỗi phân tử đưa một H sang cặp electron riêng của phân tử kế tiếp
    for (i, t) in xich.iter().enumerate() { let y = if *t == "HF" { if i % 2 == 0 { 0.0 } else { 62.0 } } else { 0.0 }; let a = [x, y]; if let Some(h) = truoc { cham(&mut b, h, a); } b.ghi(a, 38.0, hat(t), 0); b.ghi([a[0] + 6.0, a[1] - 38.0], 21.0, "δ−", 0);
        let h = if *t == "HF" { let d = if i % 2 == 0 { 1.0 } else { -1.0 }; [x + bk * 0.86, y + bk * 0.38 * d] } else { [x + bk, y] }; noi(&mut b, a, h); b.ghi(h, 38.0, "H", 0); b.ghi([h[0] + 4.0, h[1] - 38.0], 21.0, "δ+", 0);
        match *t { "H2O" => { let q = [x - 20.0, y + 73.0]; noi(&mut b, a, q); b.ghi(q, 38.0, "H", 0); } "NH3" => for s in [-32.0, 32.0] { let q = [x + s, y + 72.0]; noi(&mut b, a, q); b.ghi(q, 38.0, "H", 0); }, "HF" => {} _ => { let q = [x - 10.0, y + 73.0]; noi(&mut b, a, q); b.ghi([q[0], q[1]], 32.0, if *t == "CH3OH" { "‹CH3›" } else { "‹C2H5›" }, 0); } }
        truoc = Some(h); x = h[0] + bh; }
    cham(&mut b, truoc.unwrap(), [truoc.unwrap()[0] + 78.0, truoc.unwrap()[1]]); b.y = 160.0; b.loi(-40.0, "Liên kết hydrogen (dấu ⋅⋅⋅): giữa H đã liên kết với nguyên tử có độ âm điện lớn (F, O, N)"); b.loi(-40.0, "và nguyên tử F, O, N khác còn cặp electron riêng."); if v == ["H2O"] { b.loi(-40.0, "Nhờ liên kết hydrogen, nước có nhiệt độ sôi cao hơn hẳn ‹H2S›, ‹H2Se›, ‹H2Te›."); } Ok(b.xong(""))
}
/// Nhiệt độ sôi (°C) ở áp suất khí quyển, làm tròn. Nguồn: bảng của M. Chaplin (Water Structure and Science).
const SOI: [[(&str, f64); 4]; 2] = [[("H2O", 100.0), ("H2S", -60.0), ("H2Se", -41.0), ("H2Te", -2.0)], [("HF", 19.5), ("HCl", -85.0), ("HBr", -67.0), ("HI", -35.0)]];
fn nhiet_do_soi(pen: Pen) -> Result<Ra, String> {
    let mut b = Ban::moi(pen); let k = 2.4; let at = |i: usize, t: f64| -> P { [150.0 + 200.0 * i as f32, -(t as f32 + 125.0) * k] }; b.truc([0.0, 0.0], 860.0, 600.0, "Chu kì", "Nhiệt độ sôi (°C)"); for t in [-100.0, -50.0, 0.0, 50.0, 100.0] { b.vach([0.0, at(0, t)[1]], false, &so(t, 0)); } for i in 0..4 { b.vach([at(i, 0.0)[0], 0.0], true, &(i + 2).to_string()); }
    for (j, d) in SOI.iter().enumerate() { let v: Vec<P> = d.iter().enumerate().map(|(i, q)| at(i, q.1)).collect(); b.net.net(&v, 0.85, j as u8); for (i, (t, g)) in d.iter().enumerate() { b.cham(v[i], 5.0); let (d, c) = match (j, i) { (0, 0) => ([16.0, -6.0], -1), (1, 0) => ([-14.0, 0.0], 1), (0, 1) => ([24.0, -40.0], -1), (0, _) => ([-24.0, -28.0], 0), _ => ([14.0, 26.0], 0) }; b.ghi([v[i][0] + d[0], v[i][1] + d[1]], 24.0, &format!("‹{t}› ({})", so(*g, 1)), c); } }
    b.y = 70.0; b.loi(0.0, "‹H2O›, ‹HF› có liên kết hydrogen giữa các phân tử nên nhiệt độ sôi cao bất thường."); b.loi(0.0, "Từ chu kì 3 đến chu kì 5: phân tử khối tăng, tương tác van der Waals tăng, nhiệt độ sôi tăng."); Ok(b.xong(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{hinhmau::khung, Seg};
    const PEN: Pen = Pen { color: 0, base: 3.4, feel: crate::Feel { contrast: 0.6, direction: false, kind: 0 } };
    fn ve(k: usize, t: &str) -> Result<Vec<Vec<Seg>>, String> { dung(LIEN_KET + k, t, PEN).map(|r| r.vat) }
    #[test] fn moi_bai_mau() { for (k, q) in BAI.iter().enumerate() { let v = ve(k, q.mau).unwrap_or_else(|e| panic!("{}: {e}", q.ten)); let n: usize = v.iter().map(|v| v.len()).sum(); assert!(n < 40000, "{} {n}", q.ten); for g in v.iter().flatten() { assert!(g.a.iter().chain(&g.b).all(|c| c.is_finite() && *c > -20.0) && g.b[0] <= crate::PAGE_W, "{}", q.ten); } assert!(khung(&v[0]).x1 > 100.0); } }
    /// Chất nào được nhắc trong ô nhập thì phải vẽ được.
    #[test] fn chat_da_nhac() {
        for t in ["BeH2", "BeCl2", "CO2", "C2H2", "BF3", "BCl3", "C2H4", "C6H6", "HCHO", "CH4", "NH3", "H2O", "C2H6", "CCl4", "SiH4"] { ve(9, t).unwrap(); ve(9, &format!("{t}\nVẽ: hình")).unwrap(); ve(9, &format!("{t}\nVẽ: ô")).unwrap(); } for t in ["H2", "HCl", "HF", "Cl2", "O2", "N2", "CH4", "NH3", "H2O", "C2H4", "C2H2"] { ve(13, t).unwrap(); } for q in DANG { ve(15, q.ten).unwrap(); } ve(15, "SO2 SO3\nS và O: nối đôi").unwrap();
        for t in ["NaCl", "MgO", "CaCl2", "Na2O", "KF", "Al2O3", "Li2O", "K2O", "MgCl2", "CaO", "NaF"] { ve(16, t).unwrap_or_else(|e| panic!("{t}: {e}")); } for t in ["Na", "Mg", "Al", "K", "Ca", "Li", "Ba"] { ve(17, t).unwrap(); } for t in ["H2O", "HF", "NH3", "C2H5OH", "C2H5OH H2O", "NH3 H2O", "nhiệt độ sôi"] { ve(18, t).unwrap(); } for t in ["bán kính", "độ âm điện", "năng lượng ion hóa", "tính kim loại", "tính phi kim"] { ve(4, &format!("Tính chất: {t}")).unwrap(); if t.starts_with("tính") { continue; } for z in ["1-20", "3-10", "1-56", "19-36"] { ve(5, &format!("Đại lượng: {t}\nZ: {z}")).unwrap_or_else(|e| panic!("{t} {z}: {e}")); } } for z in 1..=36 { ve(6, NT[z - 1].0).unwrap(); } ve(0, "Chu kì: 3\nSố liệu: cộng hóa trị").unwrap(); ve(14, "H-F").unwrap(); ve(3, "S2- Cl- K+ Ca2+").unwrap(); ve(1, "Fe Al\nFe: 126").unwrap();
    }
    #[test] fn bao_loi() { assert!(ve(16, "NaO").unwrap_err().contains("Na2O")); assert!(ve(16, "HCl").is_err()); assert!(ve(16, "AlCl3").unwrap_err().contains("1,7")); assert!(ve(16, "CO2").is_err()); assert!(ve(14, "Na-Mg").is_err()); assert!(ve(15, "NO2").is_err()); assert!(ve(9, "XeF4").is_err()); assert!(ve(0, "Chu kì: 9").is_err()); assert!(ve(1, "Na").is_err()); assert!(ve(1, "Fe Al").unwrap_err().contains("Fe: 100")); }
    /// Electron tự do trong hình đúng bằng tổng điện tích của các ion.
    #[test] fn kim_loai_trung_hoa() { for (t, p) in [("Na", 1), ("Mg", 2), ("Al", 3)] { let v = ve(17, t).unwrap(); let cham = v[0].iter().filter(|g| g.a == g.b).count(); assert_eq!(cham, 15 * p + 1, "{t}"); } }
    #[test] fn du_chu() { for k in 0..BAI.len() { for c in BAI[k].ten.chars() { assert!(c == ' ' || crate::chu::has(crate::hinhmau::chi_so(c).0), "{c}"); } } for f in [include_str!("lienket.rs"), include_str!("orbital.rs"), include_str!("bankinh.rs"), include_str!("phantu.rs")] { let f = f.split("#[cfg(test)]").next().unwrap(); for l in f.lines().filter(|l| !l.trim_start().starts_with("//")) { for (i, t) in l.split('"').enumerate() { if i % 2 == 1 { for c in t.chars() { assert!(" ‹›{}_^\\⁺⁻".contains(c) || crate::chu::has(crate::hinhmau::chi_so(c).0), "{c} trong {t}"); } } } } } }
    #[test] fn nhap_bay() {
        let mut r = 7u32; let mut rnd = |n: usize| { r = r.wrapping_mul(1664525).wrapping_add(1013904223); (r >> 12) as usize % n }; let k: Vec<char> = "0123456789,-+:() HClNaOSuFegMpsπ\n².−đê".chars().collect();
        for (i, b) in BAI.iter().enumerate() { for _ in 0..300 { let mut c: Vec<char> = b.mau.chars().collect(); for _ in 0..1 + rnd(4) { let p = rnd(c.len().max(1)); match rnd(3) { 0 if !c.is_empty() => { c.remove(p.min(c.len() - 1)); } 1 if !c.is_empty() => { let q = p.min(c.len() - 1); c[q] = k[rnd(k.len())]; } _ => c.insert(p.min(c.len()), k[rnd(k.len())]) } } let t: String = c.iter().collect(); if let Ok(v) = ve(i, &t) { assert!(v.iter().flatten().all(|g| g.a[0].is_finite() && g.a[1].is_finite()), "{t}"); } } }
    }
}
