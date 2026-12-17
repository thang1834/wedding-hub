# Catalog Tính Năng Wedding Hub

Nguồn duy nhất để tạo issue và GitHub Project. Đánh số ổn định 1–112, không
trùng, không thiếu; tính năng mới thêm số tiếp theo, không đánh số lại.
Ưu tiên: P0 bắt buộc cho vòng giao dịch khép kín, P1 cần cho vận hành tốt,
P2 tăng trưởng/tối ưu. Luồng người dùng tương ứng: [user-flows.md](user-flows.md).
Yêu cầu chi tiết: [requirements.md](requirements.md).

## Phân giai đoạn

| Giai đoạn | Trọng tâm | Số tính năng |
|---|---|---:|
| GĐ0 | Nền tảng: xác thực, đa tenant, taxonomy, media, audit, thông báo | 14 |
| GĐ1 | Cặp đôi lập kế hoạch + thiệp/RSVP | 20 |
| GĐ2 | Marketplace: khám phá, lead/RFQ, coupon, đánh giá | 18 |
| GĐ3 | Đặt lịch, hợp đồng, thanh toán, hoàn tiền, hoa hồng | 20 |
| GĐ4 | Vận hành nhà cung cấp: CRM, nhân sự, tồn kho, studio, nhà hàng, báo cáo | 22 |
| GĐ5 | Tăng trưởng nền tảng: đối tác, thuê bao, AI, mobile, API | 18 |
| **Tổng** | | **112** |

## GĐ0 (14 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 1 | Khung backend Rust Axum modular monolith và cấu hình môi trường fail-fast | Nền tảng | P0 | Một backend API duy nhất, thiếu biến môi trường bắt buộc thì không khởi động |
| 2 | PostgreSQL, migration sqlx và cách ly đa tenant theo organization_id | Nền tảng | P0 | Mọi bảng nghiệp vụ nhà cung cấp mang organization_id, truy vấn luôn lọc theo tenant |
| 3 | Redis cho cache, hàng đợi job nền và giới hạn tần suất | Nền tảng | P0 | Cache ngắn hạn, job gửi thông báo/đối soát, rate-limit chống spam |
| 4 | Tài khoản người dùng, đăng ký/đăng nhập, xác thực email/SĐT và đặt lại mật khẩu | Bảo mật | P0 | Một tài khoản dùng cho nhiều vai: cặp đôi, nhà cung cấp, nhân sự, đối tác |
| 5 | Phiên đăng nhập JWT, refresh rotation và thu hồi theo thiết bị | Bảo mật | P0 | Access token ngắn hạn, refresh token xoay vòng, đăng xuất từ xa |
| 6 | RBAC theo vai trò và phạm vi dữ liệu cho nền tảng, nhà cung cấp, cặp đôi | Bảo mật | P0 | Quyền dạng resource:action kèm kiểm tra phạm vi dữ liệu chống IDOR |
| 7 | Tổ chức nhà cung cấp, chi nhánh và thành viên thuộc nhiều tổ chức | Nhà cung cấp | P0 | Studio/nhà hàng có nhiều chi nhánh; một người thuộc nhiều tổ chức |
| 8 | Danh mục taxonomy dịch vụ cưới và địa bàn tỉnh/thành, quận/huyện | Marketplace | P0 | Danh mục chuẩn dùng chung cho tìm kiếm, gói dịch vụ và báo cáo |
| 9 | Tải lên và quản lý media qua object storage S3-compatible, ảnh có biến thể kích thước | Nền tảng | P0 | Upload trực tiếp có ký, thumbnail/preview, kiểm tra loại file |
| 10 | Thông báo đa kênh email và trong ứng dụng, mẫu thông báo theo sự kiện | Vận hành | P0 | Nhắc hạn, đổi lịch, thanh toán; Zalo OA/SMS bổ sung ở giai đoạn sau |
| 11 | Audit log cho hành động quản trị, giá, lịch, thanh toán và xuất dữ liệu | Bảo mật | P0 | Ai làm gì lúc nào, không sửa được nhật ký |
| 12 | Khung frontend Nuxt 4, design system và trang công khai SSR cho SEO | Nền tảng | P0 | Web responsive/PWA; trang nhà cung cấp/danh mục render phía máy chủ |
| 13 | Healthcheck, logging cấu trúc, metric và CI kiểm tra tài liệu/mã nguồn | Vận hành | P0 | Chạy lặp lại được, CI kiểm tra link nội bộ và kiểm thử |
| 14 | Dữ liệu mẫu demo và seed danh mục, địa bàn, mẫu checklist | Vận hành | P1 | Môi trường demo không chứa dữ liệu thật của khách |

## GĐ1 (20 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 15 | Hồ sơ cưới nhiều lễ: dạm ngõ, ăn hỏi, gia tiên, rước dâu, tiệc hai nhà, lại mặt | Cặp đôi | P0 | Mỗi lễ có ngày/giờ âm-dương, địa điểm, khách và timeline riêng |
| 16 | Mời bạn đời và gia đình hai bên cùng quản lý với quyền riêng theo phần | Cặp đôi | P0 | Người nhà xem khách/việc nhưng không mặc định thấy ngân sách/sổ mừng |
| 17 | Checklist theo ngày cưới, vùng miền, tôn giáo và quy mô, tự dời hạn khi đổi ngày | Cặp đôi | P0 | Mẫu việc tính ngược từ ngày lễ, người phụ trách, việc phụ thuộc |
| 18 | Ngân sách hai nhà: dự toán, báo giá, đã ký, đã trả, còn nợ, bên chi trả | Cặp đôi | P0 | Tách nhà trai/nhà gái/cặp đôi/chung, cảnh báo vượt ngân sách |
| 19 | Danh sách khách theo hộ, phía mời, quan hệ, mức ưu tiên và sự kiện được mời | Khách mời | P0 | Một hộ một thiệp, ghi số người đi kèm, trẻ em, ăn chay/dị ứng |
| 20 | Nhập khách từ Excel/CSV và dán danh sách, phát hiện trùng | Khách mời | P0 | Ánh xạ cột, xem trước, báo trùng tên/SĐT trước khi lưu |
| 21 | Website cưới và thiệp online với mẫu giao diện, album, lịch trình, bản đồ | Khách mời | P0 | Trang thiệp riêng, đếm ngược, lời chúc, QR mừng cưới tùy chọn |
| 22 | Link thiệp riêng từng khách/hộ và RSVP theo từng lễ qua Zalo/Messenger | Khách mời | P0 | Khách chỉ thấy lễ mình được mời, trả lời cập nhật thẳng danh sách |
| 23 | Sơ đồ bàn tiệc kéo thả, sức chứa và kịch bản số bàn dự kiến/bảo đảm/dự phòng | Khách mời | P0 | Tính số bàn theo RSVP, xuất gửi nhà hàng |
| 24 | Sổ tiền mừng và quà tặng riêng tư theo phía nhà trai/nhà gái | Cặp đôi | P1 | Ghi phong bì/vàng/quà, ẩn mặc định, không lộ cho khách mời |
| 25 | Kịch bản ngày cưới run-of-show theo phút và cue cho từng đầu mối | Cặp đôi | P1 | Timeline lễ, người phụ trách, phương án dự phòng, dời giờ dây chuyền |
| 26 | Danh sách giấy tờ đăng ký kết hôn và lưu tài liệu cưới có phân quyền | Cặp đôi | P1 | Checklist giấy tờ, kho hợp đồng/báo giá/hóa đơn của cặp đôi |
| 27 | Moodboard ý tưởng, tone màu và ghi chú quyết định của hai gia đình | Cặp đôi | P2 | Gom ảnh tham khảo, chốt phong cách để trao đổi với nhà cung cấp |
| 28 | Nhắc việc tự động: hạn cọc, fitting, thử makeup/món, chốt số bàn, thanh toán | Cặp đôi | P1 | Nhắc theo hạn thật của checklist/booking, không nhắc chung chung |
| 29 | QR check-in khách mời và danh sách đón khách ngày cưới | Khách mời | P1 | Quét mã trên thiệp, ghi khách đến, dùng được khi mạng yếu |
| 30 | Album ảnh khách mời qua QR và sổ lưu bút | Khách mời | P2 | Khách tải ảnh không cần tài khoản, cặp đôi duyệt trước khi hiện |
| 31 | Đếm ngược ngày cưới, lịch âm/dương và xem ngày tham khảo | Cặp đôi | P2 | Hiển thị ngày âm, thông tin tham khảo, không khẳng định thay gia đình |
| 32 | Xuất PDF/Excel kế hoạch, khách mời, sơ đồ bàn gửi nhà hàng | Cặp đôi | P1 | Bản in rõ ràng, có thời điểm xuất và người xuất trong audit |
| 33 | Theo dõi nhà cung cấp đã chọn trong kế hoạch và trạng thái từng hạng mục | Cặp đôi | P1 | Hạng mục cưới nối với booking/báo giá thật khi đã đặt |
| 34 | Trang tổng quan tiến độ cưới: việc, ngân sách, khách, việc sắp đến hạn | Cặp đôi | P0 | Một màn hình biết ngay còn thiếu gì trước ngày cưới |

## GĐ2 (18 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 35 | Hồ sơ nhà cung cấp công khai: giới thiệu, portfolio, khu vực phục vụ, giá từ | Marketplace | P0 | Trang storefront có địa chỉ, giờ làm, điều khoản hủy tóm tắt |
| 36 | Gói dịch vụ và bảng giá theo danh mục, điều kiện gồm/không gồm | Marketplace | P0 | Giá từ minh bạch, hạng mục, phụ phí thường gặp ghi rõ |
| 37 | Tìm kiếm và lọc nhà cung cấp theo địa bàn, ngày, ngân sách, phong cách, đánh giá | Marketplace | P0 | Lọc theo ngày còn lịch khi nhà cung cấp đã bật lịch khả dụng |
| 38 | Trang danh mục và địa bàn tối ưu SEO cho studio, makeup, nhà hàng | Marketplace | P1 | Trang đích theo danh mục × tỉnh/thành, nội dung hướng dẫn đi kèm |
| 39 | Yêu cầu báo giá RFQ chuẩn hóa gửi một hoặc nhiều nhà cung cấp | Báo giá | P0 | Ngày, địa điểm, quy mô, ngân sách, nhu cầu; chống spam/trùng lead |
| 40 | So sánh báo giá theo hạng mục, điều khoản, hạn báo giá và tổng chi phí | Báo giá | P0 | So sánh cùng cấu trúc, thấy rõ khoản chưa gồm VAT/phí |
| 41 | Nhắn tin trong nền tảng giữa cặp đôi và nhà cung cấp gắn với yêu cầu | Marketplace | P1 | Hội thoại gắn lead/booking, lưu vết thỏa thuận quan trọng |
| 42 | Đánh giá sau booking thật và phản hồi của nhà cung cấp | Marketplace | P1 | Chỉ khách có booking hoàn thành mới đánh giá, có kiểm duyệt |
| 43 | Xác minh nhà cung cấp: pháp nhân, địa chỉ, portfolio và huy hiệu tin cậy | Quản trị | P0 | Kiểm duyệt trước khi hiện công khai, thu hồi huy hiệu khi vi phạm |
| 44 | Mã giảm giá và khuyến mãi theo nhà cung cấp, danh mục, ngày sự kiện | Marketplace | P1 | Điều kiện, giới hạn lượt, ai chịu chi phí giảm giá |
| 45 | Ưu đãi lịch trống: ngày thường, giờ trống, đặt sớm, phút chót | Marketplace | P2 | Giảm giá gắn lịch trống thật của sảnh/studio/makeup |
| 46 | Combo liên kết nhiều nhà cung cấp: studio + váy + makeup + nhà hàng | Marketplace | P2 | Gói chung nhiều đơn vị, chia doanh thu/hoa hồng rõ ràng |
| 47 | Danh sách yêu thích, so sánh nhà cung cấp và chia sẻ shortlist với gia đình | Marketplace | P1 | Lưu, ghi chú, chia sẻ bản chỉ xem cho hai gia đình |
| 48 | Hồ sơ nhân sự tự do: photographer, makeup, MC, ban nhạc, đội bê tráp | Marketplace | P1 | Cá nhân nhận việc trực tiếp, lịch và đánh giá riêng |
| 49 | Gợi ý nhà cung cấp theo ngân sách, địa điểm, phong cách và lịch trống | Marketplace | P2 | Gợi ý giải thích được lý do, không bán vị trí trá hình |
| 50 | Báo cáo lead cho nhà cung cấp: lượt xem, yêu cầu, tỷ lệ phản hồi | Nhà cung cấp | P1 | Đo lead → báo giá → booking để thấy ROI thật |
| 51 | Kiểm duyệt nội dung, ảnh, đánh giá và xử lý báo cáo vi phạm | Quản trị | P0 | Hàng đợi duyệt, ẩn nội dung, lịch sử xử lý |
| 52 | Cẩm nang cưới và nội dung hướng dẫn theo nghi lễ, vùng miền | Tăng trưởng | P2 | Bài viết gắn checklist/danh mục, không sao chép nội dung đối thủ |

## GĐ3 (20 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 53 | Lịch khả dụng của nhân sự và tài nguyên: ca làm, ngày nghỉ, blackout | Đặt lịch | P0 | Người, sảnh, phòng, váy, xe, thiết bị đều có lịch riêng |
| 54 | Giữ lịch tạm hold có thời hạn, tự giải phóng và gia hạn theo chính sách | Đặt lịch | P0 | Hold hết hạn tự nhả, không giữ miệng vô thời hạn |
| 55 | Chống trùng lịch nguyên tử cho người, sảnh, phòng, váy, xe, thiết bị kèm buffer | Đặt lịch | P0 | Tính chuẩn bị/di chuyển/vệ sinh/bảo trì, transaction chống đặt trùng |
| 56 | Đặt lịch dịch vụ theo gói, hạng mục, số lượng và địa điểm thực hiện | Đặt lịch | P0 | Booking nhiều hạng mục, nhiều tài nguyên, nhiều địa điểm |
| 57 | Máy trạng thái booking: báo giá, giữ lịch, chờ cọc, xác nhận, thực hiện, quyết toán | Đặt lịch | P0 | Tách trạng thái thương mại/lịch/thanh toán/sản xuất/quyết toán |
| 58 | Báo giá có phiên bản, phụ lục thay đổi và lịch sử duyệt | Báo giá | P0 | Không sửa trực tiếp báo giá đã duyệt, mọi thay đổi có bản mới |
| 59 | Hợp đồng điện tử theo mẫu, xác thực người ký và lưu bằng chứng | Hợp đồng | P0 | Bản bất biến sau ký, hash, dấu thời gian, nhật ký xem/ký |
| 60 | Lịch thanh toán nhiều mốc: cọc, thanh toán trước, đợt hai, quyết toán | Thanh toán | P0 | Hạn trả, số tiền, trạng thái từng đợt, nhắc hạn tự động |
| 61 | VietQR riêng từng khoản thu với mã đối soát duy nhất | Thanh toán | P0 | QR đúng số tiền/nội dung, mã ngắn không dấu theo khoản thu |
| 62 | Đối soát chuyển khoản tự động và hàng đợi giao dịch chưa khớp | Thanh toán | P0 | Khớp mã + số tiền, chống xử lý trùng, không xác nhận bằng ảnh chụp |
| 63 | Phân biệt tiền đặt cọc, thanh toán trước, ký quỹ tài sản và hoàn tiền | Thanh toán | P0 | Cách gọi đúng ảnh hưởng chính sách hủy, hóa đơn và kế toán |
| 64 | Đổi ngày, đổi hạng mục và tính chênh lệch giá theo mùa vụ | Đặt lịch | P1 | Kiểm tra lại toàn bộ tài nguyên trước khi nhả ngày cũ |
| 65 | Hủy booking, hoàn tiền theo bậc thời gian và bảo lưu credit | Thanh toán | P0 | Tính tiền hoàn theo chính sách, chi phí đã phát sinh tách riêng |
| 66 | Hóa đơn điện tử và chứng từ thu, điều chỉnh khi hoàn/giảm hạng mục | Thanh toán | P1 | Đúng thời điểm lập hóa đơn theo loại khoản thu |
| 67 | Hoa hồng nền tảng và đối tác với ghi nhận, clawback khi hủy/hoàn | Thanh toán | P1 | Chỉ ghi nhận khi đủ điều kiện, đảo ngược khi hoàn tiền |
| 68 | Đối soát và chi trả payout cho nhà cung cấp, đối tác giới thiệu | Thanh toán | P1 | Kỳ đối soát, ngưỡng chi trả, chứng từ chi trả |
| 69 | Danh sách chờ khi hết lịch và thông báo khi có chỗ trống | Đặt lịch | P2 | Chờ theo ngày/dịch vụ, ưu tiên theo thứ tự đăng ký |
| 70 | Xác nhận phát sinh tại sự kiện: bàn thêm, đồ uống, giờ kéo dài | Đặt lịch | P1 | Ghi nhận tại chỗ, đại diện xác nhận, chốt trước quyết toán |
| 71 | Tranh chấp booking, khiếu nại và quy trình phân xử của nền tảng | Quản trị | P1 | Hồ sơ bằng chứng, hạn xử lý, kết quả và bồi thường nếu có |
| 72 | Biên nhận, phiếu xác nhận và thanh lý hợp đồng sau quyết toán | Hợp đồng | P1 | Chứng từ đóng vòng đời đơn dịch vụ |

## GĐ4 (22 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 73 | CRM lead cho nhà cung cấp: nguồn, ngày cưới, ngân sách, trạng thái, lý do mất | Nhà cung cấp | P0 | Pipeline tư vấn, phân công sale, chống tranh chấp nguồn khách |
| 74 | Lịch vận hành nhà cung cấp: tư vấn, fitting, thử makeup/món, ngày thực hiện | Nhà cung cấp | P0 | Một lịch chung cho hẹn khách và ngày sản xuất |
| 75 | Quản lý nhân viên, vai trò, kỹ năng, khu vực phục vụ và giới hạn ca | Nhân sự | P0 | Một người nhiều vai: sale, chụp, makeup, retouch, điều phối |
| 76 | Phân công ekip theo booking, mời/xác nhận/thay thế nhân sự và freelancer | Nhân sự | P0 | Trạng thái mời–xác nhận–từ chối–thay thế–hoàn thành–vắng |
| 77 | Ca làm, nghỉ phép, chấm công và cảnh báo quá tải mùa cưới | Nhân sự | P1 | Giới hạn ca/ngày, giờ nghỉ tối thiểu, check-in hiện trường |
| 78 | Lương khoán, hoa hồng sale/upsell, kỳ lương và phiếu lương đầu vào | Nhân sự | P1 | Tính theo ca/sản phẩm/doanh thu đủ điều kiện, đảo ngược khi hủy |
| 79 | Tồn kho váy/áo dài/vest theo chiếc, size, màu, tình trạng và vị trí chi nhánh | Tồn kho | P0 | Mỗi chiếc vật lý một mã serial, lịch sử thuê/sửa/giặt |
| 80 | Fitting, sửa size, giao/trả váy, kiểm tra hư hỏng, giặt ủi và ký quỹ | Tồn kho | P0 | Ảnh tình trạng bàn giao, khấu trừ ký quỹ có bằng chứng |
| 81 | Tồn kho thiết bị, đạo cụ decor, vỏ tráp và bảo trì | Tồn kho | P1 | Tài sản cho thuê có lịch, ký quỹ, giao–nhận–thu hồi |
| 82 | Quy trình studio: buổi chụp, shot list, sao lưu file và chọn ảnh | Studio | P0 | Ingest thẻ nhớ, backup, checksum, hạn chọn ảnh rõ ràng |
| 83 | Gallery khách hàng, proofing chọn ảnh, bình luận và duyệt retouch | Studio | P0 | Chọn ảnh in album, ghi chú từng ảnh, link riêng có hạn |
| 84 | Retouch nhiều vòng, thiết kế album, in ấn và giao file có thời hạn | Studio | P1 | Phiên bản file, duyệt cuối có dấu thời gian, bán thêm ảnh/in |
| 85 | Quy trình nhà hàng: sảnh, ca tiệc, thực đơn, thử món và số bàn bảo đảm | Nhà hàng | P0 | Tách bàn dự kiến/bảo đảm/dự phòng/thực tế, hạn chốt số bàn |
| 86 | BEO phiếu vận hành tiệc, sơ đồ sảnh và xác nhận phát sinh tại tiệc | Nhà hàng | P0 | Một phiếu vận hành dùng chung sale, bếp, phục vụ, decor |
| 87 | Quy trình makeup theo từng khuôn mặt, thử tone và lịch di chuyển ekip | Nhà cung cấp | P1 | Mỗi khuôn mặt một dịch vụ, giờ hoàn thành, dị ứng, dặm lại |
| 88 | Quy trình xe cưới: lộ trình, tài xế, biển số, km/giờ phát sinh | Nhà cung cấp | P2 | Lịch xe và tài xế tách riêng, giá theo ca/km |
| 89 | Quy trình tráp/lễ vật: cấu hình bộ tráp, giao nhận, thu hồi vỏ, đội bê tráp | Nhà cung cấp | P2 | Bộ tráp theo vùng/miền, ảnh nghiệm thu trước giao |
| 90 | Công việc nội bộ, nhắc hạn và bàn giao khi nhân viên nghỉ | Nhà cung cấp | P1 | Việc gắn booking, thu hồi quyền và bàn giao hồ sơ |
| 91 | Báo cáo doanh thu, công nợ, lịch sử dụng tài nguyên và hiệu quả sale | Nhà cung cấp | P1 | Theo chi nhánh/danh mục/thời gian, xuất đối chiếu |
| 92 | Mẫu báo giá, hợp đồng, kịch bản và checklist riêng của nhà cung cấp | Nhà cung cấp | P1 | Mẫu có phiên bản, biến dữ liệu, điều khoản tùy chọn |
| 93 | Nhiều chi nhánh/thương hiệu và chuyển tài nguyên giữa chi nhánh | Nhà cung cấp | P2 | Váy/thiết bị/nhân sự điều chuyển có lịch và người chịu trách nhiệm |
| 94 | Nhập dữ liệu nhà cung cấp từ Excel: khách, dịch vụ, nhân sự, tồn kho | Nhà cung cấp | P1 | Ánh xạ cột, xem trước lỗi, không ghi đè im lặng |

## GĐ5 (18 tính năng)

| # | Tính năng | Nhóm | Ưu tiên | Mô tả ngắn |
|---|---|---|---|---|
| 95 | Gói thuê bao SaaS cho nhà cung cấp và giới hạn theo gói | Quản trị | P1 | Gói theo chi nhánh/brand/sảnh, giới hạn áp dụng thật |
| 96 | Quảng cáo nổi bật có gắn nhãn và vị trí hiển thị trả phí | Tăng trưởng | P2 | Tách rõ quảng cáo khỏi xếp hạng chất lượng |
| 97 | Chương trình đối tác giới thiệu, affiliate và mã giới thiệu khách cũ | Tăng trưởng | P1 | Attribution link/mã/QR, điều kiện ghi nhận, chống tự giới thiệu |
| 98 | Chiến dịch coupon toàn nền tảng và đồng tài trợ khuyến mãi | Tăng trưởng | P2 | Nền tảng và nhà cung cấp chia chi phí giảm giá |
| 99 | Trợ lý AI hỏi đáp cưới dựa trên kế hoạch và dữ liệu thật | Tăng trưởng | P2 | Trả lời theo ngày cưới, ngân sách, lịch trống; không bịa giá |
| 100 | AI nhập khách, đọc báo giá và gợi ý xếp bàn/ngân sách | Tăng trưởng | P2 | Người dùng duyệt kết quả AI trước khi lưu |
| 101 | Ứng dụng di động cho cặp đôi, nhà cung cấp và nhân sự hiện trường | Tăng trưởng | P2 | Push, QR check-in, lịch ekip; dùng chung API với web |
| 102 | API công khai và webhook cho nhà cung cấp tích hợp hệ ngoài | Tích hợp | P2 | Khóa API theo tổ chức, ký webhook, giới hạn tần suất |
| 103 | Tích hợp Zalo OA, lịch Google/Apple và phần mềm kế toán | Tích hợp | P2 | Đồng bộ hai chiều có kiểm soát xung đột |
| 104 | Phân tích thị trường: giá trung vị, nhu cầu theo mùa, dự báo lịch trống | Tăng trưởng | P2 | Dữ liệu tổng hợp ẩn danh từ giao dịch thật |
| 105 | Chăm sóc sau cưới: cảm ơn khách, kỷ niệm, giới thiệu bạn bè | Tăng trưởng | P2 | Vòng đời sau cưới gắn sổ mừng và gallery |
| 106 | Concierge/planner hỗ trợ đàm phán và kiểm tra báo giá | Tăng trưởng | P2 | Chuyên viên người thật hỗ trợ trên dữ liệu nền tảng |
| 107 | Đa ngôn ngữ Việt/Anh cho khách mời và cặp đôi quốc tế | Tăng trưởng | P2 | Thiệp/website cưới song ngữ trước, dashboard sau |
| 108 | Trang nhà cung cấp tùy biến tên miền riêng và thương hiệu riêng | Nhà cung cấp | P2 | Storefront riêng vẫn nối booking/lịch của nền tảng |
| 109 | Điểm thưởng và hạng khách hàng thân thiết | Tăng trưởng | P2 | Điểm từ booking hoàn thành, hết hạn rõ ràng |
| 110 | Bảo hiểm sự cố/hủy cưới qua đối tác được cấp phép | Tăng trưởng | P2 | Chỉ giới thiệu đối tác đủ điều kiện pháp lý |
| 111 | Tuần trăng mật, lưu trú khách và quà cưới qua đối tác liên kết | Marketplace | P2 | Danh mục liên kết, không trộn vào lõi vận hành ngày cưới |
| 112 | Quản trị nền tảng nâng cao: chống gian lận, rủi ro và báo cáo điều hành | Quản trị | P1 | Tín hiệu gian lận coupon/đánh giá/lead, báo cáo toàn nền tảng |

## Quy ước tạo issue/Project

- Mỗi tính năng là một issue riêng, tiêu đề mô tả đầy đủ kèm số thứ tự, ví dụ
  `55 · Chống trùng lịch nguyên tử cho người, sảnh, phòng, váy, xe, thiết bị kèm buffer`.
- Nhãn: `giai-doan-0`…`giai-doan-5`, `uu-tien-p0/p1/p2`, `nhom-<slug nhóm>`.
- Project có view Tính năng (toàn bộ 112 mục từ đầu), Giai đoạn, Nhóm, Bug;
  cột Nhóm/Giai đoạn/Ưu tiên/Status dùng badge màu.
- Tính năng chỉ đóng khi có kiểm thử tương ứng trong
  [kế hoạch kiểm thử](../05-quality-process/test-plan.md) và tài liệu liên
  quan đã cập nhật.

## Trạng thái triển khai

Chưa triển khai tính năng nào. Repo ở giai đoạn tài liệu khởi tạo (17/12/2026);
mọi mô tả là thiết kế đích. Thứ tự code theo giai đoạn, cổng quyết định ở
[tiêu chí nghiệm thu MVP](mvp-acceptance-criteria.md) và
[checklist sẵn sàng code](../05-quality-process/coding-readiness-checklist.md).
