# Bảng phấn (Rust thuần, Direct3D 11)

Bảng xanh viết phấn để dạy trực tuyến trên Windows 10/11.

Build: `cargo build --release --target x86_64-pc-windows-gnu` (Linux, cần mingw-w64) hoặc `cargo build --release` trên Windows.
Kiểm thử phần tính: `cargo test --lib`. Tự đo: `BangPhan.exe --do`, kết quả ở `ket-qua-do.txt`; app sập thì lý do ở `loi.txt`.
Nghe thử tiếng phấn: `cargo run --release --example nghe_thu -- thu-muc` ghi ra các file .wav.

- `src/lib.rs`: nét, bảng, hoàn tác, chọn, tẩy đoạn, chèn khoảng trống, con trỏ viên phấn (không phụ thuộc Windows)
- `src/geo.rs`: hình sống, mỗi điểm nhớ quan hệ với điểm khác; nét dựng bằng đúng cây bút đang chọn
- `src/store.rs`: file bài `.bang`, nhật ký ghi nối có mã kiểm từng bản ghi; đứt giữa chừng chỉ mất bản ghi cuối
- `src/sound.rs`: tổng hợp tiếng phấn theo tốc độ, lực, loại đầu; `src/audio.rs`: đưa ra loa bằng WASAPI
- `src/gpu.rs`, `src/shader.hlsl`: ô mực giữ sẵn, vân phấn, ảnh
- `src/app.rs`: cửa sổ, bút, thanh công cụ, tự đo

Bài lưu ở Documents\Bảng phấn. Cài đặt bút và tiếng: %LOCALAPPDATA%\BangPhan-but.txt, BangPhan-tieng.txt.

## Các bản
- 0.4: tiếng phấn, tự lưu, nhiều trang, chọn, tẩy đoạn, chèn dòng, ảnh, laser, 25 công cụ hình, thước, thước đo độ, compa, con trỏ viên phấn
- 0.2: 5 loại đầu bút, 30 màu, thanh trượt cỡ nét

Chưa có: PDF, hệ trục, vector, Hóa, đồ thị, xoay phần chọn, đổi tên điểm.
