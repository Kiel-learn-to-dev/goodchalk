//! Chế độ Oxy trong app: hàng nút, lời nhắc, chạm và kéo trên hệ trục, ô gõ. Phần tính nằm ở `oxy` và `oxy_doc`.
use super::*;
use bangphan::{oxy, oxy_doc};

/// Nút, tên, bề rộng; số âm là có khoảng ngăn phía trước.
const NUT: [(T, &str, f32); 26] = [(T::Axes, "Hệ trục", 56.0), (T::ODiem, "Điểm", -50.0), (T::OVec, "Vectơ", 50.0), (T::OTong, "Tổng", 50.0), (T::OHieu, "Hiệu", 50.0), (T::ODg, "Đường thẳng", -78.0), (T::OCp, "Chỉ phương", 70.0), (T::OPt, "Pháp tuyến", 70.0), (T::OSong, "Song song", 66.0), (T::OVg, "Vuông góc", 66.0), (T::OTruc, "Trung trực", 66.0), (T::OPhan, "Phân giác", 62.0),
    (T::OGoc, "Góc", -50.0), (T::OKc, "Khoảng cách", 76.0), (T::OViTri, "Vị trí", 50.0), (T::OTron, "Đường tròn", -70.0), (T::OTron3, "Qua 3 điểm", 72.0), (T::OElip, "Elip", 50.0), (T::OHyp, "Hypebol", 56.0), (T::OPara, "Parabol", 56.0), (T::OTt, "Tiếp tuyến", 66.0), (T::OTieu, "Tiêu điểm", 64.0), (T::OBan, "Bán kính tiêu", 80.0), (T::OChuan, "Đường chuẩn", 80.0), (T::OPtr, "Đổi dạng", -62.0), (T::OMove, "Kéo sửa", 58.0)];

fn nhac(t: T, got: usize) -> &'static str {
    match (t, got) {
        (T::Axes, _) => "Kéo một khung để đặt hệ trục, hoặc chạm một cái", (T::ODiem, _) => "Chạm để đặt điểm kèm tọa độ. Chạm trên đường cong thì điểm chạy được trên đường đó", (T::OVec, _) => "Kéo từ gốc tới ngọn của vectơ", (T::ODg, _) => "Kéo qua hai điểm để kẻ đường thẳng",
        (T::OTong, 0) => "Tổng hai vectơ: chạm vectơ thứ nhất", (T::OHieu, 0) => "Hiệu hai vectơ: chạm vectơ bị trừ", (T::OTong | T::OHieu, _) => "Chạm vectơ thứ hai", (T::OCp, _) => "Chạm một đường thẳng để vẽ vectơ chỉ phương", (T::OPt, _) => "Chạm một đường thẳng để vẽ vectơ pháp tuyến",
        (T::OSong | T::OVg, 0) => "Chạm điểm mà đường đi qua", (T::OSong | T::OVg, _) => "Chạm đường thẳng đã có", (T::OTruc, 0) => "Đường trung trực: chạm đầu thứ nhất", (T::OTruc, _) => "Chạm đầu thứ hai", (T::OPhan | T::OViTri | T::OGoc, 1) => "Chạm vật thứ hai", (T::OPhan, _) => "Hai đường phân giác: chạm đường thẳng thứ nhất",
        (T::OGoc, _) => "Góc: chạm hai vectơ, hoặc hai đường thẳng", (T::OKc, 0) => "Khoảng cách: chạm một điểm hoặc một đường", (T::OKc, _) => "Chạm điểm hoặc đường còn lại", (T::OViTri, _) => "Vị trí tương đối: chạm hai đường, có thể là đường thẳng với đường tròn, elip",
        (T::OTron, _) => "Kéo từ tâm ra tới một điểm của đường tròn", (T::OTron3, 0) => "Chạm điểm thứ nhất trên đường tròn", (T::OTron3, 1) => "Chạm điểm thứ hai", (T::OTron3, _) => "Chạm điểm thứ ba", (T::OElip, _) => "Kéo từ gốc O ra góc của hình chữ nhật cơ sở: ngang là a, dọc là b", (T::OHyp, _) => "Kéo từ gốc O ra góc của hình chữ nhật cơ sở: ngang là a, dọc là b", (T::OPara, _) => "Kéo từ đỉnh tới một điểm của parabol y² = 2px",
        (T::OTt, 0) => "Chạm trên đường tròn hay conic để vẽ tiếp tuyến tại đó, hoặc chạm một điểm bên ngoài", (T::OTt, _) => "Chạm đường tròn hoặc conic", (T::OTieu, _) => "Chạm elip, hypebol hay parabol để hiện tiêu điểm", (T::OBan, _) => "Chạm một chỗ trên conic: vẽ điểm M cùng MF₁, MF₂. Kéo M để thấy độ dài đổi", (T::OChuan, _) => "Chạm elip, hypebol hay parabol để vẽ đường chuẩn",
        (T::OPtr, _) => "Chạm một đường hay một nhãn: tổng quát, tham số, hệ số góc; a, b, c, tâm sai; độ, cosin, tích vô hướng", _ => "Kéo điểm, đầu vectơ hay nhãn. Phương trình và số đo đổi theo",
    }
}
pub(super) unsafe fn icon(p: &Paint, t: T, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let l = |v: &[P]| { let q: Vec<P> = v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect(); p.poly(&q, 1.4 * k, c); }; let d = |a: f32, b: f32| p.dot(x + a * k, y + b * k, 2.0 * k, c); let o = |a: f32, b: f32, r: f32| p.ring(x + a * k, y + b * k, r * k, 1.4 * k, c);
    let mui = |a: P, b: P| { l(&[a, b]); let u = [a[0] - b[0], a[1] - b[1]]; let n = u[0].hypot(u[1]); let u = [u[0] / n * 4.5, u[1] / n * 4.5]; for s in [0.5f32, -0.5] { let (s, e) = s.sin_cos(); l(&[b, [b[0] + u[0] * e - u[1] * s, b[1] + u[0] * s + u[1] * e]]); } }; let cung = |cx: f32, cy: f32, a: f32, b: f32, t0: f32, t1: f32| { let v: Vec<P> = (0..=24).map(|i| { let t = (t0 + (t1 - t0) * i as f32 / 24.0).to_radians(); [cx + a * t.cos(), cy + b * t.sin()] }).collect(); l(&v); };
    match t {
        T::ODiem => { l(&[[4., 2.], [4., 16.], [18., 16.]]); d(12., 7.); l(&[[12., 10.], [12., 12.5]]); l(&[[9., 7.], [6.5, 7.]]); } T::OVec => mui([3., 16.], [17., 4.]), T::OTong => { mui([2., 16.], [12., 16.]); mui([2., 16.], [7., 4.]); mui([2., 16.], [17.5, 4.]); } T::OHieu => { mui([2., 16.], [16., 16.]); mui([2., 16.], [7., 3.]); mui([7., 3.], [16., 15.]); }
        T::ODg => { l(&[[1., 17.], [19., 3.]]); d(6., 13.1); d(14., 6.9); } T::OCp => { l(&[[1., 18.], [19., 8.]]); mui([4., 11.], [14., 5.4]); } T::OPt => { l(&[[1., 18.], [19., 10.]]); mui([10., 14.], [6., 3.]); } T::OSong => { l(&[[1., 13.], [15., 2.]]); l(&[[5., 18.], [19., 7.]]); d(12., 12.5); } T::OVg => { l(&[[1., 16.], [19., 16.]]); l(&[[10., 2.], [10., 18.]]); l(&[[10., 12.5], [13.5, 12.5], [13.5, 16.]]); }
        T::OTruc => { l(&[[2., 11.], [18., 11.]]); d(2., 11.); d(18., 11.); l(&[[10., 2.], [10., 18.]]); } T::OPhan => { l(&[[2., 17.], [18., 15.]]); l(&[[2., 17.], [10., 2.]]); l(&[[2., 17.], [8., 12.]]); l(&[[10.5, 10.], [16., 5.5]]); } T::OGoc => { l(&[[17., 16.], [2., 16.], [13., 3.]]); cung(2., 16., 8., 8., -50., 0.); }
        T::OKc => { l(&[[1., 17.], [19., 17.]]); d(8., 3.); l(&[[8., 5.], [8., 8.]]); l(&[[8., 10.], [8., 13.]]); l(&[[8., 13.5], [11.5, 13.5], [11.5, 17.]]); } T::OViTri => { l(&[[2., 3.], [18., 17.]]); l(&[[2., 15.], [18., 6.]]); o(9.6, 10.4, 3.2); } T::OTron => { o(10., 10., 8.); d(10., 10.); } T::OTron3 => { o(10., 10., 7.); d(4., 6.4); d(16.5, 7.4); d(9., 17.); }
        T::OElip => cung(10., 10., 9., 5.5, 0., 360.), T::OHyp => { for s in [1.0f32, -1.0] { let v: Vec<P> = (0..=16).map(|i| { let u = -1.7 + 3.4 * i as f32 / 16.0; [10. + s * 3. * u.cosh(), 10. + 3. * u.sinh()] }).collect(); l(&v); } } T::OPara => { let v: Vec<P> = (0..=16).map(|i| { let u = -8. + i as f32; [3. + u * u / 4.5, 10. + u] }).collect(); l(&v); }
        T::OTt => { o(8., 12., 6.); l(&[[3., 1.], [19., 11.]]); } T::OTieu => { cung(10., 10., 9., 5.5, 0., 360.); d(4., 10.); d(16., 10.); } T::OBan => { cung(10., 12., 9., 6., 0., 360.); l(&[[4., 12.], [12., 6.2], [16., 12.]]); d(12., 6.2); } T::OChuan => { cung(12., 10., 6., 5., 0., 360.); for t in [2., 8., 14.] { l(&[[2.5, t], [2.5, t + 3.5]]); } }
        T::OPtr => { l(&[[3., 7.], [16., 7.], [13., 4.]]); l(&[[17., 13.], [4., 13.], [7., 16.]]); } T::OMove => { l(&[[10., 2.], [10., 18.]]); l(&[[2., 10.], [18., 10.]]); for (a, b, e) in [([7.5, 4.5], [10., 2.], [12.5, 4.5]), ([7.5, 15.5], [10., 18.], [12.5, 15.5]), ([4.5, 7.5], [2., 10.], [4.5, 12.5]), ([15.5, 7.5], [18., 10.], [15.5, 12.5])] { l(&[a, b, e]); } }
        _ => {}
    }
}
/// Nút lớn trên thanh, và nút mở ô gõ.
pub(super) unsafe fn icon_lon(p: &Paint, go: bool, x: f32, y: f32, k: f32, c: [f32; 4]) {
    let l = |v: &[P]| { let q: Vec<P> = v.iter().map(|q| [x + q[0] * k, y + q[1] * k]).collect(); p.poly(&q, 1.4 * k, c); };
    if go { l(&[[1., 5.], [19., 5.], [19., 15.], [1., 15.], [1., 5.]]); l(&[[4., 8.], [8., 12.]]); l(&[[8., 8.], [4., 12.]]); l(&[[11., 9.], [16., 9.]]); l(&[[11., 11.5], [16., 11.5]]); } else { l(&[[4., 19.], [4., 1.]]); l(&[[1., 16.], [19., 16.]]); l(&[[4., 16.], [15., 5.]]); l(&[[10.5, 5.], [15., 5.], [15., 9.5]]); }
}

impl App {
    pub(super) fn oxy_strip(&self, add: &mut dyn FnMut(Act, &str, f32)) { for (t, l, w) in NUT { add(Act::Shape(t), l, w * 1.2); if t == T::Axes { add(Act::Oxy, "Gõ", 46.0); } } }
    pub(super) fn oxy_hint(&self) -> String { nhac(self.shape, self.got.len()).into() }
    pub(super) unsafe fn oxy_ask(&mut self) -> Result<()> { self.ask(Ask::Oxy, "Hình tọa độ Oxy, mỗi dòng một thứ", "A(1; 2) · u(3; -1) · d: 2x - y + 3 = 0 · (E): x^2/25 + y^2/9 = 1 · d: qua A, B · goc(d, e) · kc(A, d). Ctrl+Enter là xong", "") }
    pub(super) fn oxy_down(&mut self, w: P) {
        let g = self.b.geo.clone(); let pos = g.eval(); let rad = self.px(18.0); self.note.clear(); self.hud_dirty = true;
        if self.shape == T::OMove {
            let Some(id) = oxy::cam(&g, &pos, w, self.px(24.0)) else { self.note = "Chạm vào một điểm, một đường hay một nhãn để kéo".into(); return }; let mut t = (*g).clone(); let r = t.drag(id, w, [0.0; 2]); let d = t.affected(&r); let g0 = (*g).clone();
            for (k, n) in g0.n.iter().enumerate() { if d[k] && n.item != NONE { let r = self.b.hide(n.item); self.g.invalidate(&r, self.v.zoom); } } self.drag = Drag::Geo { trail: self.trails(&g0), run: None, g: g0.clone(), g0, id, whole: false, from: w, dirty: d, moved: false };
        } else if self.shape != T::Axes && g.axes_at(&pos, w).is_none() { self.note = if self.axes_seen().is_some() { "Chạm vào bên trong khung của hệ trục" } else { "Chưa có hệ trục: bấm Hệ trục rồi kéo một khung, hoặc bấm Gõ" }.into(); }
        else if self.shape.drags() { let a = self.aim(&pos, w, rad); let pa = g.snap_pos(&pos, a); self.drag = Drag::Shape { a, pa, now: w }; }
        else {
            let mut t = (*g).clone(); let mut got = std::mem::take(&mut self.got); let ra = oxy::cham(&mut t, self.shape, w, rad, self.geo_line(), self.pen(), &mut got);
            match ra { Ok(moi) => { self.got = got; if moi { self.geo_commit(t); } } Err(e) => { got.retain(|i| (*i as usize) < g.n.len()); self.got = got; self.note = e.into(); } }
        }
    }
    pub(super) fn oxy_up(&mut self, a: Snap, b: Snap, pa: P, now: P) {
        if dist(pa, now) < self.px(14.0) { self.note = self.oxy_hint(); self.hud_dirty = true; return; }
        let mut g = (*self.b.geo).clone(); let n = g.n.len(); make(&mut g, self.shape, a, b, self.geo_line(), self.pen()); if g.n.len() > n || g.n.iter().zip(&self.b.geo.n).any(|(a, b)| a.vis != b.vis) { self.geo_commit(g); } else { self.note = match self.shape { T::OElip | T::OHyp => "Kéo chéo ra để có cả a và b, và ở trong khung", T::OPara => "Kéo chéo ra để parabol có độ mở, và ở trong khung", _ => "Kéo tới một điểm bên trong khung" }.into(); self.hud_dirty = true; }
    }
    pub(super) unsafe fn oxy_ve(&mut self, t: &str) -> Result<Option<String>> {
        let pen = self.pen(); let mut g = (*self.b.geo).clone(); let ax = match self.axes_seen() { Some(a) => { if let Err(e) = oxy_doc::doc(&mut g, a, t, pen) { return Ok(Some(e)); } a } None => {
            let (f, st) = match oxy_doc::khung(t) { Ok(q) => q, Err(e) => return Ok(Some(e)) }; let f = [f[0] / st[0], f[1] / st[0], f[2] / st[1], f[3] / st[1]]; let k = (55.0f64).min(1210.0 / (f[1] - f[0])).min(880.0 / (f[3] - f[2])); let f = f.map(|x| (x * k) as f32); let c = self.cho_trong([f[1] - f[0], f[3] - f[2]]); let luoi = |x: f32| (x / 55.0).round() * 55.0;
            let o = [luoi(c[0] - (f[0] + f[1]) / 2.0), luoi(c[1] + (f[2] + f[3]) / 2.0)]; let a = axes_at(&mut g, Snap::New(K::Free, [0; 4], o), [f[0], -f[3]], [f[1], -f[2]], k as f32, [st[0] as f32, st[1] as f32], pen); if let Err(e) = oxy_doc::doc(&mut g, a, t, pen) { return Ok(Some(e)); } a } };
        self.d.truc = Some(ax); self.geo_commit(g); self.typed.remove(&Ask::Oxy); self.flush(); self.thumb_dirty = true; self.last_edit = qpc(); self.entry = None; self.shape = T::OMove; self.bar_dirty = true; self.hud_dirty = true; self.cursor(); Ok(None)
    }
    /// Vòng tròn mờ quanh những chỗ kéo được.
    pub(super) unsafe fn oxy_tay(&self, p: &Paint) { if self.tool != Tool::Oxy || self.shape != T::OMove || !matches!(self.drag, Drag::None) { return; } let Some(ax) = self.axes_seen() else { return }; let g = &self.b.geo; let pos = g.eval(); for i in oxy::tay_cam(g, ax) { let q = pos[i as usize]; if q[0].is_finite() { let q = self.screen(q); p.ring(q[0], q[1], 8.0 * self.s, 1.6 * self.s, [0.45, 0.75, 1.0, 0.9]); } } }
}
