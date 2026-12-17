# ADR-0010: Tìm Kiếm Và SEO Trang Nhà Cung Cấp

- Trạng thái: Accepted, chọn công cụ tìm kiếm chuyên dụng hoãn quyết định
- Ngày: 2026-12-17

## Bối cảnh (Context)

Cặp đôi tìm nhà cung cấp qua Google theo danh mục × địa bàn ("studio chụp ảnh
cưới + tỉnh/thành", "nhà hàng tiệc cưới + quận/huyện") và qua tìm kiếm trong nền
tảng theo ngày, ngân sách, phong cách, đánh giá. Đối thủ danh bạ mạnh SEO nhờ
lượng listing; Wedding Hub không thắng bằng số lượng mà bằng dữ liệu còn lịch,
giá từ minh bạch và đánh giá sau booking thật. Trang nhà cung cấp render phía
client sẽ khó được index và chia sẻ link kém.

## Quyết định (Decision)

- Trang công khai render phía máy chủ (SSR) bằng Nuxt: hồ sơ nhà cung cấp
  (storefront), gói dịch vụ/giá từ, trang danh mục × địa bàn theo taxonomy và
  tỉnh/thành, quận/huyện (tính năng 8, 35, 36, 38); URL ổn định, slug tiếng
  Việt không dấu, metadata/structured data, sitemap tự động, canonical rõ ràng.
  Nội dung hướng dẫn đi kèm trang danh mục viết gốc, không sao chép đối thủ
  (tính năng 52).
- Tìm kiếm trong nền tảng lọc theo địa bàn, danh mục, ngân sách, phong cách,
  đánh giá và **ngày còn lịch** khi nhà cung cấp đã bật lịch khả dụng
  (ADR-0004); kết quả ghi rõ "còn lịch theo lịch nhà cung cấp cập nhật" thay vì
  hứa tuyệt đối. Gợi ý giải thích được lý do, quảng cáo gắn nhãn tách khỏi xếp
  hạng chất lượng (ADR-0008).
- Giai đoạn đầu tìm kiếm/lọc bằng PostgreSQL (chỉ mục, trigram/full-text tiếng
  Việt) trong cùng transaction dữ liệu, tránh đồng bộ chỉ mục lệch trạng thái
  lịch/giá. **Chọn search engine chuyên dụng (OpenSearch/Meilisearch/Typesense
  hoặc tương đương) hoãn quyết định** tới khi có bằng chứng: lượng listing, độ
  trễ truy vấn, nhu cầu xếp hạng/typo tiếng Việt vượt khả năng PostgreSQL.
- Chỉ nhà cung cấp đã xác minh mới hiện công khai; thu hồi huy hiệu/ẩn hồ sơ khi
  vi phạm phải phản ánh ngay ở tìm kiếm và sitemap (tính năng 43, 51).

## Hệ quả (Consequences)

- SEO và chia sẻ link tốt ngay từ đầu; đổi lại SSR + cache phải tách dữ liệu
  công khai khỏi dữ liệu đăng nhập, tránh rò giá riêng/lead qua cache.
- PostgreSQL đủ cho giai đoạn đầu và nhất quán với lịch/giá; xếp hạng relevance
  và chịu lỗi gõ tiếng Việt sẽ hạn chế hơn search engine chuyên dụng.
- Trang danh mục × địa bàn ít nhà cung cấp có thể mỏng nội dung; cần ngưỡng tối
  thiểu hoặc gộp địa bàn để tránh trang rỗng bị đánh giá thấp.

## Phương án đã cân nhắc (Alternatives)

- SPA thuần, SEO bằng prerender chọn lọc: đơn giản cho dashboard nhưng trang
  nhà cung cấp/danh mục yếu; bị loại cho trang công khai.
- Đưa search engine chuyên dụng ngay từ đầu: mạnh về relevance nhưng thêm hệ
  thống vận hành và bài toán đồng bộ lịch/giá/trạng thái xác minh.
- Mua traffic/quảng cáo thay SEO: chi phí thu khách cao, không tạo tài sản nội
  dung/dữ liệu dài hạn.
