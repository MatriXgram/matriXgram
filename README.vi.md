# MatriXgram

<p align="center">
  <a href="README.md">English</a>
</p>

MatriXgram là ứng dụng desktop cho [Matrix](https://matrix.org/), có giao diện lấy cảm hứng từ Telegram. Ứng dụng được xây dựng bằng Tauri 2, Rust và SvelteKit, hỗ trợ đăng nhập bằng mật khẩu hoặc OAuth/SSO với homeserver bạn chọn.

Bạn có thể nhắn tin trực tiếp, trò chuyện trong phòng hoặc space, và tìm phòng công khai trong danh mục. Ứng dụng hỗ trợ trả lời, reaction, mention, chỉnh sửa tin nhắn và văn bản có định dạng. Bạn cũng có thể gửi hình ảnh, video, tệp, xem trước media và phóng to hình ảnh.

Bạn có thể theo dõi dấu chưa đọc và lịch sử tin nhắn, xem tin đã ghim hoặc nhảy thẳng tới một tin nhắn. MatriXgram cũng có thông tin phòng và thành viên, hồ sơ người dùng, thông báo thành viên, xác minh thiết bị, tùy chỉnh giao diện và thông báo, quản lý bộ nhớ đệm cục bộ, cùng tùy chọn tiếp tục chạy trong khay hệ thống khi đóng cửa sổ.

Trong các phòng, bạn có thể mở thread để đọc trao đổi và gửi trả lời. Chat trực tiếp hiện chưa hỗ trợ thread. Sticker, tin nhắn thoại và cuộc gọi chưa được triển khai.

## Bắt đầu

Cần Node.js 22 trở lên, npm, Rust stable và các [điều kiện tiên quyết của Tauri v2](https://v2.tauri.app/start/prerequisites/) dành cho hệ điều hành của bạn. Trên Windows, cài Visual Studio Build Tools với workload **Desktop development with C++**.

```bash
npm ci
npm run tauri -- dev
```

Đóng gói bản build cục bộ:

```bash
npm run tauri -- build
```

## Kiểm tra khi phát triển

Chạy kiểm tra frontend từ thư mục gốc dự án:

```bash
npm run check
```

Chạy kiểm tra định dạng và lint Rust trong `src-tauri`:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Phát hành

Push tag phiên bản (ví dụ `v0.1.1`) để chạy quy trình phát hành. Quy trình chạy các bước kiểm tra ở trên, tạo bộ cài Windows và các gói Linux DEB, RPM, Flatpak, sau đó đăng GitHub Release cùng ghi chú phát hành được tạo tự động. Tệp cài đặt sẽ được gỡ khỏi các bản phát hành cũ; trang phát hành, ghi chú và mã nguồn vẫn được giữ lại.

## Ghi nhận và giấy phép

MatriXgram là một fork của [Singularity](https://github.com/Luxuride/singularity) do Luxuride phát triển và được cấp phép theo **GNU GPL v3 trở lên**. Xem [LICENSE](LICENSE) để biết đầy đủ điều khoản. Các thành phần bên thứ ba giữ giấy phép riêng của chúng.

Tên và logo Matrix là thương hiệu của The Matrix.org Foundation. MatriXgram là dự án độc lập, không được Foundation chứng thực và không có liên kết với Foundation.
