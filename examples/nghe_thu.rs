//! Ghi file nghe thử tiếng phấn: cargo run --example nghe_thu -- thu-muc
use bangphan::sound::demo;
fn main() {
    let d = std::env::args().nth(1).unwrap_or(".".into());
    for (n, k, s) in [("gan-tai", 0, 0), ("go", 0, 1), ("lop-hoc", 0, 2), ("phan-thuong", 1, 1), ("but-tron", 2, 0), ("khan-lau", 5, 0)] {
        let o = demo(48000.0, k, s, 8.0); let mut b = b"RIFF".to_vec(); let n4 = (o.len() * 4) as u32; b.extend((36 + n4).to_le_bytes()); b.extend(b"WAVEfmt "); b.extend(16u32.to_le_bytes()); b.extend(1u16.to_le_bytes()); b.extend(2u16.to_le_bytes()); b.extend(48000u32.to_le_bytes()); b.extend(192000u32.to_le_bytes()); b.extend(4u16.to_le_bytes()); b.extend(16u16.to_le_bytes()); b.extend(b"data"); b.extend(n4.to_le_bytes());
        for q in &o { for c in q { b.extend(((c * 32767.0) as i16).to_le_bytes()); } } std::fs::write(format!("{d}/{n}.wav"), b).unwrap();
        let r = (o.iter().map(|q| q[0] * q[0]).sum::<f32>() / o.len() as f32).sqrt(); let p = o.iter().fold(0f32, |a, q| a.max(q[0].abs())); println!("{n}: rms {:.1} dB, đỉnh {:.1} dB", 20.0 * r.log10(), 20.0 * p.log10());
    }
}
