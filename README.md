# Bảng phấn (Rust thuần, Direct3D 11)

Bảng xanh viết phấn để dạy trực tuyến trên Windows 10/11.

Build: `cargo build --release --target x86_64-pc-windows-gnu` (Linux, cần mingw-w64) hoặc `cargo build --release` trên Windows.
Kiểm thử phần tính: `cargo test --lib`. Tự đo: `BangPhan.exe --do`, kết quả ở `ket-qua-do.txt`; app sập thì lý do ở `loi.txt`.
Nghe thử tiếng phấn: `cargo run --release --example nghe_thu -- thu-muc` ghi ra các file .wav.

- `src/lib.rs`: nét, bảng, hoàn tác, chọn, tẩy đoạn, chèn khoảng trống, con trỏ viên phấn (không phụ thuộc Windows)
- `src/geo.rs`: hình sống, mỗi điểm nhớ quan hệ với điểm khác; nét dựng bằng đúng cây bút đang chọn
- `src/khong_gian.rs`: hình khối, góc nhìn, phần khuất, thiết diện
- `src/oxyz.rs`: xét thấy, khuất chung cho khối, mặt phẳng, đường thẳng; hệ tọa độ Oxyz và các vật trên đó
- `src/bpt.rs`: đọc hệ bất phương trình bậc nhất hai ẩn; phần gạch miền nằm trong `src/geo.rs`
- `src/mopdf.rs`, `src/tai.rs`: mở PDF, chuyển giấy trắng thành bảng xanh, tải trang ở luồng riêng; `src/go_chu.rs`: ô gõ chữ
- `src/store.rs`: file bài `.bang`, nhật ký ghi nối có mã kiểm từng bản ghi; đứt giữa chừng chỉ mất bản ghi cuối, hỏng một chỗ chỉ mất chỗ đó. Soát file: `cargo run --example kiem -- bai.bang`
- `src/dung.rs`: nhận nét mực là đoạn hay cung, tính giao điểm để kim compa và thước bắt vào
- `src/nan.rs`: nhận nét tay là đoạn, mũi tên, đa giác, tròn, elip, cung, parabol rồi khoác lại nét phấn cũ lên hình gọn
- `src/dong.rs`: tách dòng chữ viết tay, căn chân chữ, dóng dấu bằng, thẳng lề, xoay phần chọn
- `src/tomau.rs`: tô góc, tô vùng kín (nút `K::To`, nét loại `TO` luôn nằm dưới các nét khác); `src/to_ui.rs`: nút Tô màu
- `src/congthuc.rs`: ô soạn công thức (phân số, số mũ, căn, chỉ số hiện đúng dạng khi gõ), ra vào bằng chuỗi một dòng; `src/go_chu.rs` là phần vẽ và bàn phím nhỏ
- `src/dothi.rs`: đọc công thức hàm số, khảo sát, vẽ đồ thị và bảng biến thiên. Đồ thị là hình `K::Func` trong `geo.rs`, có cha là hệ trục nên tự vẽ lại khi bấm Chỉnh trục
- `src/nhan.rs`: nhận hình chóp, lăng trụ vẽ bằng từng đoạn rồi dựng thành khối; `src/anh.rs`: cắt, xoay điểm ảnh; `src/chon.rs`: nút Chọn, cỡ tẩy, lời nhắc cạnh bút
- `src/day.rs`: phần của app cho ba khối trên, cùng tấm che, khoanh đáp án, đồng hồ đếm ngược
- `src/sound.rs`: ghép tiếng phấn từ bản thu thật trong `assets/` (CC0, xem `assets/NGUON.txt`) theo tốc độ, lực, loại đầu; `src/audio.rs`: đưa ra loa bằng WASAPI
- `src/tex.rs`: đọc mã LaTeX thành câu hỏi, phương án, bảng, công thức; `src/tex/tikz.rs`: đọc hình TikZ, tkz-euclide, trục pgfplots
- `src/chu.rs`, `src/chu.txt`: chữ viết tay một nét, có đủ dấu tiếng Việt và ký hiệu Toán (giấy phép ở `src/chu-GIAY-PHEP.txt`)
- `src/de.rs`: chép đề lên bảng bằng cây bút đang chọn, chừa dòng giữa các câu, thêm bớt dòng
- `src/oxy.rs`: phương pháp tọa độ trong mặt phẳng (vectơ, đường thẳng, đường tròn, ba đường conic, góc, khoảng cách), các nút `K::Loc`, `K::Conic`, `K::Oxy`, `K::Nhan` có cha là hệ trục; `src/oxy_doc.rs` đọc ô nhập từng dòng; `src/oxy_ui.rs` là hàng nút. Xem thử không cần Windows: `cargo run --example xem_oxy -- /tmp`
- `src/lg.rs`: đường tròn lượng giác, góc liên quan, nghiệm phương trình cơ bản; `src/tichphan.rs`: diện tích hình phẳng, khối tròn xoay quanh Ox; `src/bieudo.rs`: biểu đồ cột, ghép nhóm, hộp, sơ đồ cây, biểu đồ Ven; `src/bieudo_ui.rs`: hàng nút. Các nút `K::Bd`, `K::Lg`, `K::Tp` mang mã 90 đến 92. Xem trước: `cargo run --example xem_thpt`
- `src/oxyz_lenh.rs`: phương pháp tọa độ trong không gian: đọc ô nhập, tính và viết lời giải, 30 bài mẫu; `src/oxyz_ui.rs` là hàng nút Oxyz. Các nút hình Oxyz trong `geo.rs` mang mã từ 48. Xem thử không cần Windows: `cargo run --release --example soat_xyz -- /tmp`
- `src/pdf.rs`: lưu bài thành PDF nền bảng hoặc nền trắng. Xem thử không cần Windows: `cargo run --example xem_de -- de-mau.tex ra.svg`
- `src/hinhmau.rs`, `src/mau.rs`: kho 176 hình Lý, Hóa vẽ bằng nét phấn; thêm hình mới là thêm một dòng trong `mau.rs`
- `src/hoa.rs`: phương trình hóa học tự cân bằng, hàng số mol, khối lượng mol (`M CuSO4`), cấu hình electron (`e Fe`)
- `src/nguyento.rs`: bảng tuần hoàn 118 nguyên tố, ô nguyên tố, ô orbital, mô hình nguyên tử
- `src/oxihoa.rs`: số oxi hóa, thăng bằng electron từng bước, phương trình ion rút gọn. `src/lewis.rs`: công thức electron, công thức Lewis. Xem trước: `cargo run --release --example soat_hoa -- thu-muc`
- `src/huuco.rs`: công thức cấu tạo từ tên chất hoặc SMILES, ba kiểu khung, thu gọn, đầy đủ
- `src/dongphan.rs`: từ công thức phân tử (tới 10 C) tìm đồng phân cấu tạo và cis - trans, gọi tên theo IUPAC; không kể chất tạp chức và đồng phân quang học. In ra để đối chiếu: `cargo run --example xem_dong_phan -- C4H10O`
- `src/hopchat.rs`: các nhóm chất, đường dạng vòng, chất béo, peptide, polymer kèm phương trình tổng hợp
- `src/phuc.rs`: phức chất từ công thức `[Cu(NH3)4]2+`, dạng hình học lấy theo bảng, chưa có trong bảng thì báo lỗi
- `src/phanung.rs`: các bài Năng lượng, điện hóa (danh sách `BAI`, đọc ô nhập, viết lời giải); phần tính ở `src/nhiethoa.rs` (enthalpy, năng lượng hoạt hóa), `src/tocdo.rs` (tốc độ, cân bằng), `src/dienhoa.rs` (pin, điện phân), `src/chuando.rs` (đường chuẩn độ). Xem thử không cần Windows: `cargo run --release --example soat_phanung -- /tmp`
- `src/lienket.rs`: các bài Nguyên tử, liên kết (danh sách `BAI`, chạy chung ô nhập với `phanung.rs`); `src/bankinh.rs`: số liệu bán kính, năng lượng ion hóa, kèm nguồn; `src/orbital.rs`: orbital, lai hóa, xen phủ; `src/phantu.rs`: phân tử và mạng tinh thể xoay được (là các hình từ số `ly::PHAN_TU` trong `ly.rs`). Xem thử không cần Windows: `cargo run --example soat_lienket -- thu-muc`
- `src/lab_ui.rs`: nút Hóa và nút Lý (phím K, Y): bảng chọn, đặt hình, ô gõ. Xem trước cả kho: `cargo run --release --example soat_hinh -- thu-muc`
- `src/ly.rs`: 26 hình Lý kéo được, mỗi hình là một dòng số đo trong bảng `HINH` (số thứ tự ghi trong file bài nên chỉ thêm vào cuối); `src/ly_ve.rs`: công thức và nét vẽ; `src/ly_ui.rs`: nhóm "Hình kéo được" trong nút Lý. Xem thử không cần Windows: `cargo run --example soat_ly -- thu-muc`
- `src/gpu.rs`, `src/shader.hlsl`: ô mực giữ sẵn, vân phấn, ảnh
- `src/app.rs`: cửa sổ, bút, thanh công cụ, tự đo

Bài lưu ở Documents\Bảng phấn. Cài đặt bút và tiếng: %LOCALAPPDATA%\BangPhan-but.txt, BangPhan-tieng.txt.

## Các bản
- 0.8.1: nét phấn mịn hơn; công cụ đang chọn được giữ nguyên, có nút Viết tay; kéo đỉnh để mở rộng khối; hình phẳng kéo theo khung, luôn ngay ngắn; hướng dẫn nhanh cho từng công cụ; thanh trượt âm lượng.
- 0.8.3: thiết diện trên hình chóp, lăng trụ tự vẽ; tô mặt phẳng theo điểm; tách đoạn thẳng, đường thẳng; xoay trên bảng, xoay 3D, cắt ảnh trong nút Chọn; thanh cỡ tẩy
- 0.8.2: nét viết giữ đủ đầu, cuối nét và độ thanh đậm; khử răng cưa không làm đổi dáng chữ.
- 0.8: lượng giác, tích phân, tròn xoay, thống kê, sơ đồ cây, biểu đồ Ven; hình Lý kéo được; bảng tuần hoàn, Lewis, thăng bằng electron, đồng phân, phức chất, điện hóa, orbital, phân tử xoay; tô góc, tô vùng; độ đậm nhạt của nét; tên viết tay đi theo hình; mở lại đúng bài khi gặp lỗi
- 0.7: phương pháp tọa độ Oxy và Oxyz, ô nhập công thức dùng chung (nhận cả khi bật UniKey), hệ bất phương trình một ẩn trên trục số, mặt phẳng trong hình khối, hướng dẫn sử dụng PDF (`huong-dan/`)
- 0.6.1: con trỏ nhỏ, tự đặt tên điểm, màu bảng, bắt điểm bật tắt, nét mịn hơn, chỉnh hệ trục
- 0.6: mở PDF và viết lên, lưu PDF và PNG, đề LaTeX, gạch miền nghiệm, quỹ tích, hình khối và thiết diện, đồ thị hàm số, bảng biến thiên, căn dòng, nắn hình, tấm che, đồng hồ, dụng cụ Lý Hóa, công thức hữu cơ
- 0.5: tiếng phấn từ bản thu thật, con trỏ nhỏ chúc xuống, các trang cuộn liền và tự thêm trang, compa vạch cung, thước tựa điểm, 4 kiểu nét cho từng bút
- 0.4: tiếng phấn, tự lưu, nhiều trang, chọn, tẩy đoạn, chèn dòng, ảnh, laser, 25 công cụ hình, thước, thước đo độ, compa, con trỏ viên phấn
- 0.2: 5 loại đầu bút, 30 màu, thanh trượt cỡ nét

Chưa có: trải hình khối, ghi hình buổi dạy.
