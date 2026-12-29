# Trang thử bảng phấn (Rust thuần, Direct3D 11)

Build: `cargo build --release --target x86_64-pc-windows-gnu` (Linux, cần mingw-w64) hoặc `cargo build --release` trên Windows.
Kiểm thử phần tính: `cargo test --lib`. Tự đo: `BangPhan.exe --do`, kết quả ghi ở `ket-qua-do.txt`; app sập thì lý do nằm ở `loi.txt`.

- `src/lib.rs`: nét, bảng, hoàn tác, tiếp tuyến (không phụ thuộc Windows)
- `src/gpu.rs`, `src/shader.hlsl`: ô mực giữ sẵn, vân phấn
- `src/app.rs`: cửa sổ, bút, thanh công cụ, tự đo

Bút: 10 ô, mỗi ô nhớ loại đầu, màu, cỡ, thanh đậm; lưu ở %LOCALAPPDATA%\BangPhan-but.txt.

Chưa có: lưu bài, chế độ hình, thước thẳng, thước đo độ, compa, dán ảnh, PDF.
