//! Khung hướng dẫn nhanh hiện ở góc phải khi chọn một công cụ. Dùng xong một lần thì khung tự cất.
use super::*;
use std::collections::HashSet;

/// Công cụ nào, kiểu nào, đang ở bước mấy.
type Khoa = (u8, u8, bool);
pub struct ChiDan { pub bat: bool, xong: HashSet<Khoa>, hien: Option<(Khoa, usize, Panel, [[f32; 4]; 2])> }
fn cd_conf() -> PathBuf { conf().with_file_name("BangPhan-huong-dan.txt") }
impl Default for ChiDan { fn default() -> Self { ChiDan { bat: std::fs::read_to_string(cd_conf()).map_or(true, |t| t.trim() != "tat"), xong: HashSet::new(), hien: None } } }

/// Tên đầy đủ và các bước. Hình nào không có ở đây thì lấy lời nhắc ở dòng dưới cùng.
fn hinh(t: T) -> Option<(&'static str, &'static [&'static str])> {
    Some(match t {
        T::Move => ("Di chuyển, sửa hình", &["Kéo đỉnh để sửa hình", "Kéo cạnh để dời cả hình"]),
        T::Seg => ("Đoạn thẳng", &["Chọn điểm thứ nhất", "Chọn điểm thứ hai. Kéo thẳng từ điểm đầu đến điểm cuối cũng được"]), T::Line => ("Đường thẳng", &["Kéo để đặt đường thẳng ở bất kỳ đâu", "Kéo sát một hoặc hai điểm có sẵn thì đường thẳng đi qua đúng các điểm đó", "Đặt tự do, không qua điểm nào: tắt Bắt điểm"]),
        T::Circle => ("Đường tròn", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Đã có tâm: đặt bút đúng điểm đó rồi kéo ra ngoài"]), T::Circle3 => ("Đường tròn qua ba điểm", &["Chọn điểm thứ nhất", "Chọn điểm thứ hai", "Chọn điểm thứ ba"]),
        T::Tri => ("Tam giác", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Iso => ("Tam giác cân", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Vẽ trên cạnh có sẵn: kéo từ đầu này đến đầu kia của cạnh"]), T::Equi => ("Tam giác đều", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Vẽ trên cạnh có sẵn: kéo từ đầu này đến đầu kia của cạnh"]), T::RightTri => ("Tam giác vuông", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Square => ("Hình vuông", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Vẽ trên cạnh có sẵn: kéo từ đầu này đến đầu kia của cạnh"]), T::Rect => ("Hình chữ nhật", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Rhomb => ("Hình thoi", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Para => ("Hình bình hành", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Trap => ("Hình thang", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]), T::Hexa => ("Lục giác đều", &["Kéo khung từ góc trên trái xuống góc dưới phải", "Sửa đỉnh: chọn Di chuyển rồi kéo đỉnh"]),
        T::Tangent => ("Tiếp tuyến của đường tròn", &["Chọn điểm nằm ngoài hoặc trên đường tròn", "Chọn đường tròn"]), T::Perp => ("Đường vuông góc với đường thẳng", &["Chọn điểm", "Chọn đường thẳng hoặc cạnh"]), T::Parallel => ("Đường thẳng song song", &["Chọn điểm", "Chọn đường thẳng hoặc cạnh"]),
        T::Mid => ("Trung điểm", &["Chọn một đoạn thẳng, hoặc chọn điểm thứ nhất", "Chọn điểm thứ hai"]), T::Alt => ("Đường cao", &["Bấm trong tam giác, gần đỉnh cần kẻ"]), T::Med => ("Đường trung tuyến", &["Bấm trong tam giác, gần đỉnh cần kẻ"]), T::Bis => ("Đường phân giác", &["Bấm trong tam giác, gần đỉnh cần kẻ"]), T::InC => ("Đường tròn nội tiếp", &["Bấm trong tam giác"]), T::OutC => ("Đường tròn ngoại tiếp", &["Bấm trong tam giác"]),
        T::MarkR => ("Ký hiệu góc vuông", &["Bấm trong góc"]), T::MarkA => ("Ký hiệu góc", &["Bấm trong góc", "Bấm lại để đổi 1, 2, 3 cung"]), T::MarkE => ("Ký hiệu cạnh bằng nhau", &["Bấm vào cạnh", "Bấm lại để đổi 1, 2, 3 vạch"]),
        T::Dot => ("Lấy điểm", &["Bấm trên bảng, trên đoạn thẳng hoặc trên đường tròn"]), T::Trace => ("Vết của điểm", &["Chọn điểm cần để lại vết", "Kéo hình để điểm chạy"]), T::Locus => ("Quỹ tích", &["Chọn điểm cần tìm quỹ tích"]), T::Run => ("Cho điểm chạy", &["Chọn điểm trên đoạn thẳng hoặc đường tròn", "Bấm ra bảng để dừng"]), T::Name => ("Đặt tên điểm", &["Chọn chữ ở hàng nút phía trên", "Bấm vào điểm"]),
        T::Spin => ("Xoay và mở rộng hình", &["Kéo đỉnh để mở rộng hình", "Kéo chỗ khác trong hình để xoay", "Hình nón, hình trụ, mặt cầu: kéo vành tròn để đổi bán kính"]),
        T::Drop => ("Đường vuông góc với mặt phẳng", &["Chọn điểm kẻ đường vuông góc, ví dụ S", "Chọn điểm thứ nhất của mặt phẳng, ví dụ A", "Chọn điểm thứ hai, ví dụ B", "Chọn điểm thứ ba, ví dụ C"]),
        T::Cut => ("Thiết diện", &["Chọn điểm thứ nhất của mặt phẳng cắt, trên cạnh hoặc đỉnh", "Chọn điểm thứ hai", "Chọn điểm thứ ba"]), T::Plane => ("Mặt phẳng qua ba điểm", &["Chọn điểm thứ nhất", "Chọn điểm thứ hai", "Chọn điểm thứ ba"]), T::Flip => ("Đổi nét liền, nét đứt", &["Bấm vào cạnh cần đổi", "Bấm lại để trả về nét tự tính"]),
        T::Axes => ("Hệ trục tọa độ", &["Bấm hoặc kéo khung để vẽ hệ trục", "Đổi cỡ, đổi khoảng x, y: chọn Chỉnh trục"]), T::Half => ("Miền nghiệm bất phương trình", &["Kéo qua hai điểm để kẻ đường thẳng", "Bấm vào nửa mặt phẳng cần gạch bỏ"]),
        t if t.solid() => (match t { T::Pyr3 => "Hình chóp tam giác S.ABC", T::Pyr4 => "Hình chóp tứ giác S.ABCD", T::Pyr3P => "Hình chóp S.ABC, SA vuông góc với đáy", T::Pyr4P => "Hình chóp S.ABCD, SA vuông góc với đáy", T::Tetra => "Tứ diện đều", T::Prism => "Hình lăng trụ tam giác", T::Box => "Hình hộp", T::Cube => "Hình lập phương", T::Cone => "Hình nón", T::Cyl => "Hình trụ", _ => "Mặt cầu" },
            if matches!(t, T::Cone | T::Cyl | T::Ball) { &["Kéo khung từ góc trên trái xuống góc dưới phải", "Kéo vành tròn để đổi bán kính", "Kéo trong hình để xoay"] } else { &["Kéo khung từ góc trên trái xuống góc dưới phải", "Kéo đỉnh để mở rộng hình", "Kéo trong hình để xoay"] }),
        _ => return None,
    })
}
/// Ngắt dòng theo bề rộng ước lượng, đủ dư để không tràn khung.
pub(super) fn ngat(t: &str, n: usize) -> Vec<String> { let mut o = vec![String::new()]; for w in t.split(' ') { let l = o.last_mut().unwrap(); if !l.is_empty() && l.chars().count() + 1 + w.chars().count() > n { o.push(w.into()); } else { if !l.is_empty() { l.push(' '); } l.push_str(w); } } o }

impl App {
    fn cd_khoa(&self) -> Option<Khoa> {
        let k = match self.tool { Tool::Pen => return None, Tool::Shape | Tool::Solid | Tool::Oxy => self.shape as u8, Tool::Plot if self.d.chinh || self.thpt.lg => return None, Tool::Plot => self.shape as u8, Tool::Oxyz => self.xyz.cong, Tool::To => self.to.kieu, Tool::Select => self.ch.kieu, Tool::Lab | Tool::Ly => 0, _ => 0 };
        Some((self.tool as u8, k, self.vua.is_some()))
    }
    /// Tên, các bước, bước đang làm và biểu tượng.
    fn cd_bai(&self) -> Option<(String, Vec<String>, usize, Act)> {
        let v = |t: &str, b: &[&str], i: usize, a: Act| Some((t.to_string(), b.iter().map(|x| x.to_string()).collect::<Vec<_>>(), i, a)); let khong = usize::MAX;
        match self.tool {
            Tool::Pen => None,
            Tool::Shape | Tool::Solid | Tool::Plot => { let (t, b) = hinh(self.shape)?; let tung = matches!(self.shape, T::Seg | T::Circle3 | T::Tangent | T::Perp | T::Parallel | T::Mid | T::Drop | T::Cut | T::Plane); let i = if self.shape.solid() { if self.vua.is_some() { 1 } else { 0 } } else if !tung { khong } else { self.got.len() + self.ch.dau.is_some() as usize }; v(t, b, i, Act::Shape(self.shape)) }
            Tool::Oxy => { if let T::Axes = self.shape { return v("Hệ trục tọa độ", &["Kéo để vẽ khung hệ trục"], khong, Act::Shape(T::Axes)); } let mut b: Vec<String> = vec![]; for k in 0..3 { let q = oxy_ui::nhac(self.shape, k); if b.last().is_none_or(|l| l != q) { b.push(q.into()); } } let i = if b.len() > 1 { self.got.len() } else { khong }; Some((oxy_ui::ten(self.shape)?.into(), b, i, Act::Shape(self.shape))) }
            Tool::Oxyz => { let mut b: Vec<String> = vec![]; for k in 0..3 { let q = self.xyz_nhac(k); if b.last() != Some(&q) { b.push(q); } } let i = if b.len() > 1 { self.xyz.got.len() } else { khong }; Some((self.xyz_nut().into(), b, i, Act::Xyz(self.xyz.cong))) }
            Tool::Eraser => v("Tẩy", &["Cả nét: chạm vào nét nào thì xóa nét đó", "Từng phần: chỉ xóa chỗ vòng tẩy đi qua", "Kéo thanh Cỡ tẩy để đổi độ lớn của vòng tẩy"], khong, Act::Tool(self.tool)),
            Tool::To => if self.to.kieu == to_ui::DIEM { v("Tô mặt phẳng theo điểm", &["Chọn điểm thứ nhất của mặt phẳng", "Chọn điểm thứ hai", "Chọn điểm thứ ba: phần tô hiện ra", "Chọn thêm điểm nếu mặt có hơn ba đỉnh. Xong thì bấm lại một điểm đã chọn, hoặc bấm nút Xong"], self.to_dem().min(3), Act::To(to_ui::DIEM)) } else if self.to.kieu == 1 { v("Tô vùng", &["Bấm vào trong hình để tô", "Bấm lại để bỏ tô"], khong, Act::Tool(self.tool)) } else { v("Tô góc", &["Bấm vào giữa hai cạnh của góc", "Kéo để chỉnh cỡ", "Bấm lại để bỏ tô"], khong, Act::Tool(self.tool)) },
            Tool::Select => { let (t, b): (&str, &[&str]) = match self.ch.kieu { chon::XOAY => ("Xoay trên mặt bảng", &["Kéo trên hình, nét hoặc ảnh để xoay", "Xoay nhiều nét cùng lúc: kéo khung chọn trước, rồi kéo để xoay"]), chon::KHOI => ("Xoay hình khối", &["Kéo trong hình khối để xoay, nét khuất tự đổi", "Hình chóp, lăng trụ tự vẽ đủ các cạnh bằng nút Đoạn thẳng cũng xoay được"]), chon::CAT => ("Cắt ảnh", &["Kéo khung quanh phần ảnh cần giữ lại", "Lấy lại ảnh cũ: Ctrl+Z"]), _ => ("Chọn", &["Kéo khung quanh phần cần chọn, hoặc bấm vào nét, ảnh", "Kéo để di chuyển", "Kéo góc dưới bên phải để đổi cỡ, nút tròn phía trên để xoay"]) }; v(t, b, khong, Act::Chon(self.ch.kieu)) }
            Tool::Space => v("Chèn dòng", &["Kéo xuống để thêm dòng trống", "Kéo lên để bớt dòng"], khong, Act::Tool(self.tool)),
            Tool::Gear => v("Thước và compa", &["Kéo thước để di chuyển, kéo nút tròn để xoay", "Vẽ sát mép thước để kẻ đường thẳng", "Compa: kéo mũi nhọn để đặt tâm, kéo chân phấn để chỉnh bán kính, vẽ trên vòng mờ để quay cung"], khong, Act::Tool(self.tool)),
            Tool::Teach => v("Khoanh đáp án", &["Bấm vào đáp án, hoặc kéo khung để khoanh", "Che bảng, đếm giờ: chọn ở hàng nút phía trên"], khong, Act::Tool(self.tool)),
            Tool::Laser => v("Laser", &["Đè bút để chỉ vào bài, vệt đỏ tự mất"], khong, Act::Tool(self.tool)),
            Tool::Stat => v("Thống kê, xác suất", &["Chọn loại biểu đồ ở hàng nút phía trên", "Nhập số liệu rồi bấm Vẽ", "Kéo để dời hình"], khong, Act::Tool(self.tool)),
            Tool::Lab | Tool::Ly => v(if self.tool == Tool::Ly { "Hình vật lý" } else { "Hóa học" }, &["Chọn nhóm ở hàng nút phía trên, rồi chọn hình", "Bấm để đặt, hoặc kéo khung để chọn cỡ"], khong, Act::Tool(self.tool)),
        }
    }
    fn cd_can(&self) -> Option<Khoa> { if !self.cd.bat || !self.ui || self.pop.is_some() || self.entry.is_some() || self.bench.is_some() { return None; } self.cd_khoa().filter(|k| !self.cd.xong.contains(k)) }
    /// Vẽ lại khung khi đổi công cụ hoặc sang bước khác.
    pub(super) unsafe fn cd_ve(&mut self) -> Result<()> {
        let Some(k) = self.cd_can() else { self.cd.hien = None; return Ok(()) }; let Some((ten, buoc, i, a)) = self.cd_bai() else { self.cd.hien = None; return Ok(()) }; if self.cd.hien.as_ref().is_some_and(|h| h.0 == k && h.1 == i) { return Ok(()); }
        let s = self.s; let ten = ngat(&ten, 26); let dong: Vec<Vec<String>> = buoc.iter().map(|b| ngat(b, 38)).collect(); let dau = 14.0 + (ten.len() as f32 * 21.0).max(44.0) + 10.0; let cao = dau + dong.iter().map(|d| d.len() as f32 * 18.0 + 7.0).sum::<f32>() + 36.0; let (w, h) = (318.0 * s, cao * s);
        let p = self.g.panel(w, h)?; let (to, vua, nho, so) = (self.g.font(15.5 * s, false)?, self.g.font(13.0 * s, false)?, self.g.font(12.0 * s, true)?, self.g.font(11.5 * s, true)?); let nut = [[w - 172.0 * s, h - 32.0 * s, w - 66.0 * s, h - 8.0 * s], [w - 62.0 * s, h - 32.0 * s, w - 10.0 * s, h - 8.0 * s]];
        self.g.draw(&p, |q| {
            q.round([0.0, 0.0, p.w, p.h], 5.0 * s, [0.72, 0.74, 0.77, 1.0]); q.round([1.0, 1.0, p.w - 1.0, p.h - 1.0], 4.5 * s, BAR);
            icon(q, a, 14.0 * s, 14.0 * s, 2.1 * s, ACC); for (j, l) in ten.iter().enumerate() { let y = 14.0 + if ten.len() == 1 { 10.0 } else { 0.0 } + j as f32 * 21.0; q.text(l, &to, [72.0 * s, y * s, p.w, (y + 24.0) * s], TXT); }
            let mut y = dau; for (j, d) in dong.iter().enumerate() {
                let on = i == j || i == usize::MAX; let cu = i != usize::MAX && j < i; let c = if on { ACC } else { [0.62, 0.65, 0.69, 1.0] }; if dong.len() > 1 { q.dot(24.0 * s, (y + 9.0) * s, 9.0 * s, c); q.text(&(j + 1).to_string(), &so, [14.0 * s, y * s, 34.0 * s, (y + 17.0) * s], [1.0; 4]); }
                let x = if dong.len() > 1 { 42.0 } else { 16.0 }; for l in d { q.text(l, &vua, [x * s, y * s, p.w, (y + 20.0) * s], if cu { SUB } else { TXT }); y += 18.0; } y += 7.0;
            }
            q.text("Tắt hướng dẫn", &nho, nut[0], SUB); q.round(nut[1], 3.0 * s, SEL); q.text("Đóng", &nho, nut[1], ACC);
        })?;
        self.cd.hien = Some((k, i, p, nut)); self.dirty = true; Ok(())
    }
    fn cd_cho(&self) -> (f32, f32) { let w = self.cd.hien.as_ref().map_or(0.0, |h| h.2.w); ((self.g.w as f32 - w - 14.0 * self.s).floor(), (self.top() + 12.0 * self.s).floor()) }
    pub(super) fn cd_anh(&self) -> Option<crate::gpu::Quad> { let k = self.cd_can()?; let h = self.cd.hien.as_ref().filter(|h| h.0 == k)?; let (x, y) = self.cd_cho(); Some(h.2.at(x, y)) }
    /// Bấm vào khung: đóng, hoặc tắt hẳn.
    pub(super) fn cd_cham(&mut self, i: &In) -> bool {
        if self.cd_can().is_none() { return false; } let (x, y) = self.cd_cho(); let Some(h) = &self.cd.hien else { return false }; let q = [i.x - x, i.y - y]; if q[0] < 0.0 || q[1] < 0.0 || q[0] > h.2.w || q[1] > h.2.h { return false; }
        let trong = |r: [f32; 4]| q[0] >= r[0] && q[0] <= r[2] && q[1] >= r[1] && q[1] <= r[3]; if trong(h.3[0]) { self.cd_dat(false); self.note = "Đã tắt. Bật lại: nút Hướng dẫn, hoặc trong menu Bài".into(); } else { self.cd.xong.insert(h.0); } self.cd.hien = None; self.hud_dirty = true; self.bar_dirty = true; self.dirty = true; true
    }
    fn cd_dat(&mut self, bat: bool) { self.cd.bat = bat; let _ = std::fs::write(cd_conf(), if bat { "bat" } else { "tat" }); }
    pub(super) fn cd_doi(&mut self) { let b = !self.cd.bat; self.cd_dat(b); self.cd.xong.clear(); self.cd.hien = None; self.hud_dirty = true; self.bar_dirty = true; self.dirty = true; }
    /// Nút Hướng dẫn: đang hiện thì tắt, đang ẩn thì hiện lại cho công cụ này.
    pub(super) fn cd_nut(&mut self) { let k = self.cd_khoa(); if self.cd.bat && k.is_some_and(|k| !self.cd.xong.contains(&k)) { self.cd_dat(false); } else { self.cd_dat(true); if let Some(k) = k { self.cd.xong.remove(&k); } } self.cd.hien = None; self.hud_dirty = true; self.dirty = true; }
    /// Dùng xong công cụ một lần thì cất khung.
    pub(super) fn cd_xong(&mut self) { if !self.got.is_empty() || !self.xyz.got.is_empty() || self.ch.dau.is_some() || self.to_dem() > 0 { return; } if let Some(k) = self.cd.hien.as_ref().map(|h| h.0) { self.cd.xong.insert(k); self.hud_dirty = true; self.dirty = true; } }
}
