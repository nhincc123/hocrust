# Sổ Tay Ôn Tập 1–12 — Rust/WASM + PWA (GitHub Pages)

Bản này giữ **nguyên giao diện & tính năng gốc** (`index.html`), chạy lõi logic bằng **Rust/WebAssembly** (`SotayEngine`), có sẵn `manifest.json`, `icon.svg`, `sw.js` (cache cả `.wasm` để mở offline từ icon Home Screen) và **GitHub Actions** tự build `.wasm` + deploy lên GitHub Pages.

## Cách đưa lên GitHub Pages & ghim icon Home Screen (4 bước)
1. Giải nén file zip và đẩy **toàn bộ nội dung** (gồm cả thư mục ẩn `.github/workflows/deploy.yml`) lên nhánh `main` của một repo GitHub.
2. Vào **Settings → Pages → Source**, chọn **GitHub Actions**.
3. Đợi tab **Actions** chạy xong (~1–2 phút): GitHub sẽ tự chạy `cargo test`, build `pkg/sotay_rust.js` + `pkg/sotay_rust_bg.wasm` và publish trang web.
4. Mở link `https://<ten-ban>.github.io/<ten-repo>/` trên điện thoại → chọn **Add to Home Screen** (Thêm vào màn hình chính) là có icon app chạy offline!

## Cấu trúc chính
- `index.html`: Giao diện gốc, gọi lõi Rust qua `./pkg/sotay_rust.js` và đăng ký `./sw.js`.
- `src/models.rs`, `src/logic.rs`, `src/lib.rs`: Code Rust/WASM (`SotayEngine`).
- `data/lop11.json`: Dữ liệu Lớp 11 thật (8 môn, 62 bài, 12 ma trận, 3.665 câu hỏi).
- `manifest.json`, `icon.svg`, `sw.js`: Cấu hình PWA + cache offline cả `.wasm` và `lop11.json`.
- `.github/workflows/deploy.yml`: Tự động test, compile `.wasm` và deploy GitHub Pages.

## Chạy thử trên máy (nếu có Rust)
```bash
cargo test
wasm-pack build --target web --release
```
*(Khi không có `pkg/`, `index.html` có sẵn fallback JS để không bị trắng trang.)*
