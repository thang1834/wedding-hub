# ADR-0003: Modular Monolith, Clean Architecture Thực Dụng

- Trạng thái: Accepted
- Ngày: 2026-12-17

## Bối cảnh (Context)

Wedding Hub có nhiều miền nghiệp vụ: tài khoản/phân quyền, hồ sơ cưới, khách
mời/thiệp, marketplace, báo giá/hợp đồng, đặt lịch/tài nguyên, thanh toán/đối
soát, CRM, nhân sự, tồn kho, studio/gallery, nhà hàng/BEO, khuyến mãi, báo cáo.
Đội nhỏ, yêu cầu thay đổi nhanh theo phản hồi thị trường; tách microservice sớm
sẽ nhân chi phí vận hành và làm giao dịch xuyên miền (booking + giữ tài nguyên
+ cọc + hoa hồng) khó nguyên tử.

## Quyết định (Decision)

- Một backend Rust duy nhất (modular monolith), chia module theo miền nghiệp vụ;
  mỗi module sở hữu bảng, use case và API của mình. Module chỉ gọi nhau qua
  interface công khai (service trait) hoặc sự kiện nội bộ, không truy cập thẳng
  bảng của module khác.
- Clean architecture thực dụng trong từng module: `domain` (thực thể, quy tắc,
  máy trạng thái, không phụ thuộc framework) → `application` (use case, giao
  dịch) → `infrastructure` (sqlx, Redis, storage, nhà cung cấp ngoài) →
  `api` (Axum handler, DTO). Không tạo lớp trừu tượng cho việc không có biến thể.
- Giao dịch xuyên module trong cùng một transaction PostgreSQL khi cần nguyên tử
  (ví dụ xác nhận booking + giữ tài nguyên + ghi sổ cái); việc không cần nguyên
  tử (thông báo, đối soát nền, tạo thumbnail) qua hàng đợi job Redis.
- Migration sqlx đánh số tăng dần, không sửa migration đã phát hành; sửa sai
  bằng migration mới.
- Tách service chỉ khi có bằng chứng: một module cần scale độc lập, đội riêng,
  hoặc yêu cầu cách ly pháp lý. Ranh giới module hiện tại là đường tách tương lai.

## Hệ quả (Consequences)

- Triển khai/vận hành một binary, một database: đơn giản, transaction mạnh,
  refactor xuyên miền rẻ.
- Kỷ luật ranh giới module phải giữ bằng review + kiểm tra phụ thuộc tự động;
  monolith không kỷ luật sẽ thành "big ball of mud".
- Lỗi một module có thể ảnh hưởng toàn hệ thống; bù bằng healthcheck, giới hạn
  job nền và tách tiến trình worker khỏi tiến trình API khi cần.

## Phương án đã cân nhắc (Alternatives)

- Microservices từ đầu: scale/cách ly tốt nhưng chi phí vận hành, tính nhất quán
  phân tán cho tiền/lịch và tốc độ phát triển không hợp giai đoạn đầu.
- Monolith không chia module (layered thuần theo controller/service/repository):
  nhanh lúc đầu, nhanh chóng rối khi 112 tính năng cùng chạm booking/thanh toán.
- Fork nền tảng commerce/marketplace có sẵn (Medusa/Mercur): domain lệch, ràng
  buộc license Enterprise; chỉ học pattern, clean-room.
