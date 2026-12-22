# Changelog

Mọi thay đổi đáng chú ý của Wedding Hub được ghi tại đây.

Định dạng theo [Keep a Changelog](https://keepachangelog.com/vi/1.1.0/) và
dự án tuân theo [Semantic Versioning](https://semver.org/lang/vi/). Phiên
bản bắt đầu từ **1.0.0** (khởi tạo tài liệu); từ GĐ0 các mục ghi cả thay
đổi mã nguồn, tài liệu và quyết định sản phẩm.

## [Unreleased]

### Changed

- 2026-12-20: Bù bookkeeping: repo đã chuyển từ Private sang public, bản
  demo GitHub Pages đã bật (dữ liệu mẫu, chưa deploy production);
  `docs/README.md` sửa trạng thái cũ "chưa có mã nguồn ứng dụng" thành
  trạng thái thật (GĐ0–GĐ5 đã triển khai 18/12/2026) và thêm link
  [GitHub Project #14](https://github.com/users/thang1834/projects/14)
  vào `docs/README.md` + `README.md`; comment trạng thái vào 4 issue còn
  mở #101/#103/#108/#110 (phần trong code đã xong, còn chờ điều kiện bên
  ngoài); thêm workflow `auto-pr-merge.yml` tự mở PR từ branch `claude/*`
  và tự gộp khi CI xanh đúng head (không xoá branch).

### Added

- 2026-12-20: Demo mode (GitHub Pages) có mock API đầy đủ dữ liệu mẫu
  gắn nhãn demo: khu vực cặp đôi (tổng quan đếm ngược/checklist/khách
  mời RSVP/ngân sách hai nhà, sự kiện, sơ đồ bàn, sổ tiền mừng, kịch
  bản, tài liệu, moodboard, thành viên, đón khách, yêu cầu báo giá,
  yêu thích, đặt lịch, thông báo) và dashboard nhà cung cấp/quản trị
  đều hiển thị số liệu mẫu nhất quán thay vì số 0/trang trống; phiên
  demo "Minh (demo)". Chỉ bật khi `NUXT_PUBLIC_DEMO_MODE=true`, bản
  thường không đổi.


- Tiếp tục code sau GĐ5 (18/12/2026, chưa deploy production;
  #101/#103/#108/#110 vẫn mở vì phần còn lại phụ thuộc bên
  ngoài): Web Push máy chủ (VAPID env, ký ES256 RFC 8292, mã hóa
  RFC 8291 byte-exact theo vector Appendix A, tuỳ chọn thông báo
  kênh × nhóm lưu bền, worker thử lại/dọn subscription 410, sinh
  cặp khóa quản trị trả một lần — chưa kiểm chứng dịch vụ push
  thật); client Zalo OA + job đồng bộ thử lại (chưa token thật),
  liên kết thêm-vào-lịch, xuất kế toán CSV/XML kiểu MISA; tên
  miền riêng máy trạng thái + xác thực TXT DNS-over-HTTPS +
  định tuyến Host (ACME/TLS chưa nối, `tls_pending` trung thực);
  yêu cầu bảo hiểm khóa đối tác cấp phép, không bịa báo giá;
  nhắc hold sắp hết hạn 6h/1h; PDF nhúng DejaVu subset giữ dấu
  tiếng Việt; import XLSX phía trình duyệt, quét QR camera với
  fallback dán link; khung Tauri 2 `apps/desktop/` + workflow
  desktop thủ công (chưa ký/store); bản demo tĩnh GitHub Pages
  (demo mode, banner dữ liệu mẫu, base `/wedding-hub/`, workflow
  `pages.yml` — repo khi đó còn Private; sau đó repo đã chuyển sang
  public và bản demo Pages đã bật tại
  <https://thang1834.github.io/wedding-hub/>).
- GĐ5 tăng trưởng nền tảng (tính năng 95–112) + SMTP thật cho #10,
  chưa triển khai production. Giá gói thuê bao, hoa hồng giới
  thiệu, giá bấm quảng cáo và tỷ lệ đồng tài trợ là **mặc định giả
  định gắn nhãn chưa chốt**, quản trị cấu hình được; trợ lý là
  **cục bộ theo luật, không gọi AI bên ngoài, không bịa giá**:
  - SMTP (lettre) cấu hình bằng `SMTP_HOST/PORT/USERNAME/PASSWORD/
    FROM_EMAIL/FROM_NAME/TLS` (starttls/implicit/none), cấu hình
    thiếu một phần thì lỗi khởi động nêu rõ biến thiếu, chưa cấu
    hình dùng log transport phát triển; outbox gửi tới email người
    nhận, thử lại backoff tối đa 5 lần rồi `failed` kèm lỗi cuối
    (#10). Zalo/SMS là adapter placeholder chưa cấu hình, không
    giả lập gửi. Chưa kiểm chứng với máy chủ SMTP thật.
  - Gói thuê bao SaaS nhà cung cấp + gói cặp đôi Premium: giới hạn
    chi nhánh/nhân sự/gói dịch vụ/lead tháng áp dụng thật khi tạo
    chi nhánh/nhân sự, dùng thử 14 ngày, nâng/hạ gói, hủy cuối kỳ,
    ân hạn rồi tạm khóa, hóa đơn thuê bao ghi nhận (#95). Quảng
    cáo nổi bật gắn nhãn "Quảng cáo" tách khỏi xếp hạng, duyệt
    trước khi chạy, lịch hiển thị, ngân sách trần tự dừng, đếm
    hiển thị/bấm (#96).
  - Đối tác giới thiệu/affiliate: mã/link/QR, attribution 90
    ngày, chống tự giới thiệu và ghi nhận trùng, hoa hồng theo
    booking chống ghi trùng, duyệt/clawback khi hủy, sao kê và
    tổng đối soát (#97). Chiến dịch coupon toàn nền tảng đồng tài
    trợ: nhà cung cấp tham gia với tỷ lệ chia chi phí, đổi coupon
    ghi tách chi phí nền tảng/nhà cung cấp, giới hạn lượt (#98).
  - Trợ lý cục bộ trả lời ngân sách/khách/checklist/ngày cưới từ
    hồ sơ thật kèm nguồn số liệu; gợi ý nhập khách từ văn bản, đọc
    số tiền báo giá (tr/triệu/k), xếp bàn theo hộ/sức chứa, cảnh
    báo hạng mục vượt ngân sách — tất cả chờ người dùng duyệt mới
    lưu (#99, #100).
  - PWA cài được: manifest, service worker offline shell, trang
    offline, nút cài đặt, đăng ký push subscription (gửi push
    thật cần khóa VAPID chưa cấu hình); ứng dụng native/store
    chưa làm (#101 còn mở một phần).
  - API công khai: khóa theo tổ chức chỉ hiện một lần và lưu bản
    băm, phạm vi organization/bookings/leads, giới hạn tần suất,
    endpoint tổ chức/booking, OpenAPI JSON; webhook đăng ký theo
    tổ chức, ký HMAC-SHA256, gửi HTTPS qua rustls kiểm chứng chứng
    chỉ, gửi thử/gửi lại, thử lại backoff và nhật ký gửi (chưa
    kiểm chứng với endpoint ngoài thật) (#102). Adapter Zalo OA/lịch Google/Apple/kế toán với
    cấu hình che thông tin xác thực, xuất lịch iCal và CSV kế
    toán thật; đồng bộ hai chiều thật chưa kiểm chứng (#103 còn
    mở một phần).
  - Phân tích thị trường ẩn danh: giá trung vị theo danh mục (nhóm
    dưới 3 booking bị ẩn), nhu cầu theo tháng, dự báo lịch trống
    từ giữ chỗ thật (#104). Sau cưới: nháp cảm ơn theo hộ gắn sổ
    mừng, mốc kỷ niệm, link giới thiệu bạn bè (#105). Concierge:
    hàng đợi yêu cầu, SLA 24 giờ, phân công, kiểm tra báo giá kèm
    checklist và thông báo cho cặp đôi (#106).
  - Đa ngôn ngữ Việt/Anh cho thiệp/website cưới (`?lang=en`, nút
    chuyển, từ điển API) (#107). Storefront tên miền riêng: cấu
    hình thương hiệu, token xác minh TXT, tra cứu theo host; cấp
    phát DNS/TLS thật chưa làm (#108 còn mở một phần).
  - Điểm thưởng từ booking hoàn thành (chống tích trùng), hạng
    thành viên, hết hạn 12 tháng, đổi điểm thành voucher (#109).
    Danh mục đối tác trăng mật/lưu trú/quà cưới gắn nhãn liên kết
    và nhận lead; bảo hiểm chỉ nhận lead khi đối tác được đánh
    dấu có giấy phép, nền tảng không bán bảo hiểm (#110 còn mở
    một phần, #111).
  - Quản trị nâng cao: tín hiệu gian lận tính từ dữ liệu thật
    (lead trùng số điện thoại, tốc độ đổi coupon, bùng nổ đánh
    giá) với hàng đợi xử lý, báo cáo điều hành GMV/gói/hoa hồng/
    quảng cáo, cờ tính năng, tra audit theo tổ chức (#112). Xuất
    dữ liệu cá nhân JSON và quy trình yêu cầu xóa tài khoản:
    quản trị duyệt rồi ẩn danh hóa + thu hồi phiên, giữ dữ liệu
    giao dịch theo nghĩa vụ pháp lý.
  - Giao diện: bảng giá (giá giả định gắn nhãn), trang tăng
    trưởng nhà cung cấp (gói/giới hạn, quảng cáo, khóa API/
    webhook), trang đối tác, trang ưu đãi (điểm/concierge/đối
    tác/xuất dữ liệu/xóa tài khoản), quản trị nền tảng, panel trợ
    lý AI trong bảng điều khiển, chuyển Việt/Anh trên thiệp/
    website cưới.

### Added

- GĐ4 vận hành nhà cung cấp (tính năng 73–94), chưa triển khai
  production; mọi mức lương khoán/hoa hồng, giá ảnh thêm, đơn giá
  phát sinh km/giờ và ký quỹ là **cấu hình nhà cung cấp tự nhập**,
  không phải chuẩn thị trường:
  - CRM pipeline tích hợp lead RFQ GĐ2 (nguồn, ngày cưới, ngân sách,
    trạng thái, lý do mất bắt buộc, phân công sale, chặn trùng
    khách/ngày cưới để chống tranh chấp nguồn) và chuyển lead thành
    báo giá (#73); lịch vận hành chung gom booking, fitting, thử
    makeup/món, ca làm, buổi chụp và việc nội bộ (#74).
  - Nhân sự/freelancer nhiều vai, kỹ năng, khu vực, giới hạn ca và
    nghỉ tối thiểu, đồng bộ tài nguyên GĐ3 (#75); phân công ekip theo
    booking mời–xác nhận–từ chối–thay thế–hoàn thành–vắng với chặn
    trùng giờ/nghỉ phép (#76); ca làm chặn quá giới hạn ngày và nghỉ
    ngắn, nghỉ phép duyệt ghi blackout, chấm công tính OT theo ca
    (#77); quy tắc khoán theo việc/% booking/theo ca, kỳ lương khóa
    sinh phiếu đầu vào và đảo ngược khi booking hủy, xuất CSV (#78).
  - Tồn kho váy/áo dài/vest và thiết bị/decor/vỏ tráp theo serial,
    chi nhánh, lịch sử trạng thái (#79, #81); fitting, giao/trả váy
    kèm ký quỹ và đặt chỗ nguyên tử trên tài nguyên, kiểm tra hư hỏng
    khấu trừ có ảnh bằng chứng và không vượt ký quỹ, trạng thái
    giặt/sửa/bảo trì chặn cho thuê (#80); thuê thiết bị giao–nhận–thu
    hồi với checklist/ký quỹ (#81).
  - Studio: buổi chụp/shot list và cổng checklist ingest–sao lưu–
    checksum trước proofing (#82); gallery proofing link riêng có
    hạn, watermark, chọn ảnh/ghi chú từng ảnh, giới hạn cứng và giá
    ảnh thêm cấu hình (#83); retouch nhiều vòng, album có phiên bản
    duyệt trước in, giao file có hạn tải và chính sách lưu trữ (#84).
  - Nhà hàng: sảnh/ca, thực đơn, thử món, số bàn tối thiểu/dự kiến/
    bảo đảm/dự phòng/thực tế với bất biến kiểm tra và đồng bộ từ kịch
    bản RSVP (#85); BEO tự làm mới số bàn/thực đơn/phát sinh đã xác
    nhận/ekip mỗi lần đọc (#86). Makeup theo từng khuôn mặt chặn
    trùng artist, thử tone/dị ứng/sản phẩm (#87); xe cưới lộ trình/
    tài xế/biển số và phát sinh km/giờ theo đơn giá cấu hình (#88);
    bộ tráp theo vùng miền, giao nhận/thu hồi vỏ kèm ảnh nghiệm thu,
    đội bê tráp (#89).
  - Việc nội bộ gắn booking, nhắc hạn qua lịch vận hành và bàn giao
    hàng loạt khi nhân viên nghỉ (#90); báo cáo doanh thu/công nợ/tài
    nguyên/sale/nhân sự/tồn kho từ dữ liệu thật theo chi nhánh, xuất
    CSV (#91); mẫu báo giá/hợp đồng/kịch bản/checklist có phiên bản
    và render biến (#92); điều chuyển váy/thiết bị/nhân sự giữa chi
    nhánh có lịch/người chịu trách nhiệm (#93); nhập khách/nhân sự/
    tồn kho/dịch vụ từ CSV/bảng tính với xem trước lỗi/trùng, không
    ghi đè im lặng (#94).
  - Giao diện: trang vận hành nhà cung cấp theo tab (CRM, lịch, nhân
    sự & lương, kho, studio, nhà hàng & BEO, makeup/xe/tráp,
    việc/báo cáo/mẫu/nhập dữ liệu) và trang gallery chọn ảnh cho cặp
    đôi qua link riêng.

- GĐ3 đặt lịch, hợp đồng, thanh toán, hoàn tiền, hoa hồng (tính năng
  53–72, kèm đóng #33/#42), chưa triển khai production:
  - Tài nguyên khan hiếm (nhân sự/sảnh/phòng studio/váy/xe/thiết bị)
    với lịch khả dụng, giờ làm việc, blackout và buffer chuẩn bị/di
    chuyển/vệ sinh (#53); hold có hạn tự giải phóng, gia hạn theo chính
    sách (#54); chống trùng lịch nguyên tử — khóa theo tài nguyên +
    ràng buộc loại trừ GiST trên PostgreSQL, test đồng thời hai hold
    chồng lịch chỉ một thành công (#55); booking nhiều hạng mục/tài
    nguyên/địa điểm từ báo giá đã duyệt (#56) với máy trạng thái
    inquiry→held→deposit_pending→confirmed→in_progress→completed/
    cancelled/no_show/disputed, chặn chuyển trạng thái trái phép và
    lịch sử đầy đủ (#57).
  - Báo giá phiên bản mới thay bản cũ, duyệt/từ chối chốt phiên bản
    (#58); hợp đồng điện tử render từ mẫu + dữ liệu booking/chính sách,
    hash SHA-256, nhật ký xem/ký, ký OTP qua outbox, phụ lục là phiên
    bản mới và bản đã ký bất biến (#59); biên nhận/phiếu xác nhận/thanh
    lý sau quyết toán (#72).
  - Lịch thanh toán nhiều mốc phân biệt đặt cọc/thanh toán trước/phần
    còn lại/ký quỹ tài sản (#60, #63); VietQR EMVCo riêng từng khoản
    thu với mã đối soát duy nhất (#61); đối soát chuyển khoản khớp mã +
    đúng số tiền, chống trùng mã giao dịch, hàng đợi chưa khớp gán tay
    kèm lý do/audit, không xác nhận bằng ảnh chụp (#62); sổ cái bút
    toán cho mọi khoản thu/hoàn/hoa hồng.
  - Đổi ngày/đổi hạng mục kiểm tra lại tài nguyên trước khi nhả ngày cũ,
    chênh lệch mùa vụ/phí đổi ghi phụ lục (#64); hủy + hoàn tiền theo
    bậc thời gian cấu hình (trừ chi phí phát sinh có chứng từ), bảo lưu
    credit, duyệt bốn mắt trên ngưỡng cấu hình (#65); hóa đơn/chứng từ
    thu phân biệt cọc/ký quỹ với thanh toán dịch vụ, hóa đơn điều chỉnh
    (#66); hoa hồng nền tảng/đối tác ghi nhận khi hoàn thành, clawback
    khi hoàn tiền, sao kê theo kỳ và payout (#67, #68); danh sách chờ
    thông báo khi có chỗ trống (#69); phát sinh tại sự kiện xác nhận
    tại chỗ trước quyết toán (#70); tranh chấp kèm bằng chứng và phân
    xử của nền tảng (#71).
  - Hoàn thành booking ghi sổ đăng ký mở đánh giá sau booking thật
    (#42) và đồng bộ trạng thái theo dõi nhà cung cấp quoted→booked→
    done gắn báo giá/booking thật (#33). Cặp đôi trả thẳng nhà cung
    cấp, nền tảng không giữ tiền. Mọi con số mặc định (hold 48 giờ, cọc
    30%, bậc hoàn 100/80/50/30/10/0, hoa hồng 5%, ngưỡng bốn mắt
    5.000.000 VND) là **giả định chờ chủ dự án chốt**, cấu hình theo nhà
    cung cấp và chụp vào booking/hợp đồng tại thời điểm đặt.
  - Giao diện: chấp nhận báo giá → đặt lịch, danh sách/chi tiết booking
    với đếm ngược hold, xem/ký hợp đồng OTP, trang thanh toán VietQR
    (mã QR render phía client), hủy/dời lịch/tranh chấp/đánh giá; nhà
    cung cấp quản lý lịch đặt/tài nguyên/chính sách/thanh toán-đối
    soát/hoàn tiền/sao kê hoa hồng; quản trị xử lý tranh chấp/hoàn tiền.

- GĐ2 marketplace: khám phá, lead/RFQ, coupon, đánh giá (tính năng
  35–52), chưa triển khai production:
  - Hồ sơ nhà cung cấp công khai + gói dịch vụ/bảng giá gồm/không gồm,
    phụ phí (#35, #36); tìm/lọc theo địa bàn/ngày còn lịch/ngân sách/
    phong cách/đánh giá + sắp xếp/phân trang (#37); trang danh mục × địa
    bàn SEO (#38); xác minh nhà cung cấp + huy hiệu, chỉ hồ sơ đã xác
    minh mới hiện công khai, hồ sơ nổi bật gắn nhãn Quảng cáo (#43).
  - RFQ chuẩn hoá gửi một/nhiều nhà cung cấp, chống spam 10/giờ, phát
    hiện trùng lead, số điện thoại chỉ lộ khi cặp đôi đồng ý (#39);
    báo giá nhà cung cấp có phiên bản + so sánh cùng cấu trúc, VAT
    gồm/chưa gồm ghi rõ (#40); nhắn tin gắn lead (#41); báo cáo lead
    lượt xem/RFQ/tỷ lệ phản hồi từ dữ liệu thật (#50).
  - Coupon nhà cung cấp + nền tảng (trần giảm, giới hạn lượt/toàn hệ
    thống/theo khách, ai chịu chi phí) (#44); ưu đãi lịch trống theo
    ngày thường/khung ngày sự kiện (#45); combo nhiều nhà cung cấp với
    chia doanh thu tổng 100% (#46).
  - Yêu thích/shortlist + ghi chú, so sánh cạnh nhau, link chia sẻ chỉ
    xem cho gia đình (#47); hồ sơ nhân sự tự do photographer/makeup/MC/
    ban nhạc/bê tráp (#48); gợi ý theo ngân sách/địa điểm/phong cách/
    lịch trống kèm lý do, không bán vị trí trá hình (#49).
  - Kiểm duyệt: báo cáo vi phạm, hàng đợi duyệt, ẩn/khôi phục nội dung
    kèm lịch sử xử lý (#51); cẩm nang cưới theo nghi lễ/vùng miền gắn
    danh mục (#52). Đánh giá sau booking (#42): mô hình + cổng điều
    kiện đã có (chưa có booking hoàn thành thì bị chặn), mở thật khi
    GĐ3 có booking nên issue #42 còn mở. Dữ liệu demo gắn nhãn demo,
    không bịa giá/đánh giá thật.

- GĐ1 cặp đôi lập kế hoạch + thiệp/RSVP (tính năng 15–34), chưa triển
  khai production:
  - Hồ sơ cưới nhiều lễ dạm ngõ/ăn hỏi/gia tiên/rước dâu/tiệc hai
    nhà/lại mặt với ngày giờ âm-dương và địa điểm riêng từng lễ (#15);
    mời bạn đời/gia đình với quyền riêng theo phần, ngân sách và sổ mừng
    ẩn mặc định, thu hồi quyền có hiệu lực ngay (#16).
  - Checklist mẫu theo vùng miền/tôn giáo/quy mô tính ngược từ ngày lễ,
    tự dời hạn việc chưa xong khi đổi ngày cưới/lễ, người phụ trách và
    việc phụ thuộc (#17); ngân sách hai nhà dự toán/báo giá/đã ký/đã
    trả/còn nợ theo bên chi trả, cảnh báo vượt ngân sách (#18).
  - Khách mời theo hộ/phía/quan hệ/ưu tiên/lễ được mời, đi kèm/trẻ
    em/ăn chay/dị ứng (#19); nhập Excel (.xlsx sheet đầu)/CSV/TSV/dán
    danh sách với ánh xạ cột, xem trước và phát hiện trùng tên/SĐT
    trước khi lưu (#20).
  - Website cưới/thiệp online 3 mẫu giao diện, album, lịch trình, bản
    đồ, đếm ngược, câu chuyện tình yêu, phù dâu/phù rể, dress code,
    FAQ, save-the-date, QR mừng cưới về thẳng tài khoản cặp đôi, slug
    riêng và cấu hình riêng tư (#21); link thiệp riêng từng hộ (token
    băm, thu hồi/tạo lại được) và RSVP theo từng lễ (#22).
  - Sơ đồ bàn kéo thả, sức chứa/cảnh báo vượt bàn, kịch bản số bàn dự
    kiến/bảo đảm/dự phòng tính từ RSVP (#23); sổ tiền mừng/quà/vàng
    riêng tư theo phía nhà (#24); kịch bản ngày cưới run-of-show theo
    phút với cue/người phụ trách/dự phòng và dời giờ dây chuyền (#25).
  - Checklist giấy tờ đăng ký kết hôn (tham khảo) và kho tài liệu cưới
    phân quyền (#26); moodboard ý tưởng/tone màu/ghi chú quyết định
    (#27); nhắc việc tự động theo hạn thật của checklist/thanh
    toán/giấy tờ qua notification outbox, worker nền 6 giờ/lần và chống
    gửi trùng (#28).
  - Check-in khách bằng mã/link thiệp hoặc thủ công, danh sách đón
    khách, hàng đợi offline đồng bộ không tính trùng (#29); album ảnh
    khách tải lên không cần tài khoản + sổ lưu bút, cặp đôi duyệt
    trước khi hiện (#30); đếm ngược, lịch âm/dương và can chi tham khảo
    (#31); xuất kế hoạch/khách/sơ đồ bàn/ngân sách CSV/XLSX/PDF có ghi
    thời điểm và người xuất trong audit (#32, PDF dùng font dựng sẵn
    nên bỏ dấu tiếng Việt, XLSX/CSV giữ nguyên dấu).
  - Theo dõi nhà cung cấp đã chọn theo hạng mục và trạng thái, gắn hạng
    mục ngân sách (#33, nối booking thật khi GĐ3 có đặt lịch); trang
    tổng quan tiến độ cưới một màn hình (#34).
  - Migration `0003_planning.sql`: bảng riêng từng aggregate GĐ1, cách
    ly theo `wedding_project_id`; kiểm thử backend 35 test (18 unit,
    9 API GĐ0, 8 tích hợp GĐ1 gồm RSVP, dời checklist, tổng ngân sách,
    kịch bản bàn, từ chối xuyên dự án) và frontend typecheck/build.

- GĐ0 nền tảng (tính năng 1–14) bắt đầu có mã nguồn, chưa phát hành và chưa
  triển khai production:
  - Backend Rust Axum modular monolith (#1), cấu hình môi trường fail-fast
    (`JWT_SECRET` bắt buộc, tối thiểu 32 ký tự); PostgreSQL + migration sqlx
    và cách ly đa tenant theo `organization_id` (#2), với store trong bộ nhớ
    làm fallback chỉ cho dev/test khi chưa có `DATABASE_URL`.
  - Redis cho cache, hàng đợi job nền và giới hạn tần suất (#3), có fallback
    trong bộ nhớ khi chưa cấu hình `REDIS_URL` ở dev/test.
  - Tài khoản, đăng ký/đăng nhập, xác thực và đặt lại mật khẩu (#4); phiên
    JWT với refresh rotation và thu hồi theo thiết bị (#5); RBAC theo vai
    trò và phạm vi dữ liệu (#6).
  - Tổ chức nhà cung cấp, chi nhánh và thành viên thuộc nhiều tổ chức (#7);
    danh mục taxonomy dịch vụ cưới và địa bàn tỉnh/thành, quận/huyện (#8).
  - Tải lên và quản lý media qua object storage S3-compatible (#9), fallback
    thư mục local khi dev; thông báo email và trong ứng dụng (#10); audit
    log cho hành động quản trị và thay đổi nhạy cảm (#11).
  - Khung frontend Nuxt 4 với design system và trang công khai SSR (#12);
    healthcheck, logging cấu trúc và CI kiểm tra tài liệu, backend
    (fmt/clippy/test trên PostgreSQL thật trong CI) và frontend
    (typecheck/build) (#13); dữ liệu mẫu demo và seed danh mục/địa bàn
    (#14, chỉ bật ở dev/demo qua `SEED_DEMO_DATA`).
- `backend/README.md` và `apps/web/README.md` hướng dẫn chạy/kiểm thử từng
  phần; `.env.example` bổ sung `MEDIA_LOCAL_DIR`, `MEDIA_MAX_UPLOAD_BYTES`,
  `RATE_LIMIT_AUTH_PER_MINUTE` và ghi rõ biến nào tùy chọn khi dev, bắt buộc
  ở production.

### Notes

- Các mặc định giả định trong GĐ0 (thời hạn token, giới hạn tần suất xác
  thực, giới hạn dung lượng tải lên, fallback trong bộ nhớ/local khi dev)
  chỉ để chạy nền tảng; quyết định mở về địa bàn mở đầu, mô hình kiếm tiền,
  giá thuê bao/hoa hồng và chính sách tiền vẫn **chưa chốt — cần chủ dự án
  quyết**, không suy ra từ mặc định trong code.

## [1.0.0] - 2026-12-17

Khởi tạo tài liệu dự án Wedding Hub — nền tảng cưới hỏi toàn diện đa tenant
cho thị trường Việt Nam. Chưa có mã nguồn ứng dụng; toàn bộ nội dung là thiết
kế đích.

### Added

- Catalog cố định 112 tính năng chia 6 giai đoạn (GĐ0 nền tảng 1–14, GĐ1 cặp
  đôi + thiệp/RSVP 15–34, GĐ2 marketplace 35–52, GĐ3 đặt lịch/hợp
  đồng/thanh toán 53–72, GĐ4 vận hành nhà cung cấp 73–94, GĐ5 tăng trưởng
  95–112) tại `docs/01-product/feature-catalog.md`.
- Bộ tài liệu sản phẩm `docs/01-product/`: BRD, SRS (requirements), glossary,
  user flows, user stories/use cases, tiêu chí nghiệm thu MVP, chính sách
  đặt lịch/huỷ/hoàn tiền, giá và gói dịch vụ, phân tích đối thủ, tham chiếu
  nghiên cứu.
- Bộ tài liệu thiết kế/frontend `docs/02-design-frontend/`: nguyên tắc thiết
  kế, yêu cầu frontend, quy tắc UI, quy tắc validation; `DESIGN.md` ở gốc
  repo tóm tắt định hướng thiết kế.
- Bộ tài liệu backend/dữ liệu `docs/03-backend-data/`: kiến trúc modular
  monolith Rust Axum + PostgreSQL, chi tiết module, mô hình dữ liệu, đặc tả
  API `/api/v1`, mã lỗi, quy tắc backend/database/nền tảng, tích hợp ngoài.
- Bộ tài liệu bảo mật/quyền riêng tư `docs/04-security-privacy/`: quy tắc bảo
  mật, ma trận RBAC 10 vai trò, quyền riêng tư và tuân thủ, kế hoạch kiểm
  thử bảo mật.
- Bộ tài liệu chất lượng/quy trình `docs/05-quality-process/`: quy ước mã
  nguồn, quy tắc Git/review, kế hoạch và test case kiểm thử, yêu cầu phi
  chức năng, checklist sẵn sàng code.
- Bộ tài liệu vận hành/khách hàng `docs/06-operations-customers/`: triển
  khai/vận hành, quan sát/SLO, onboarding nhà cung cấp, hỗ trợ/đào tạo, nhập
  dữ liệu, sự kiện phân tích, sổ rủi ro, quy tắc phát hành app.
- ADR-0001 đến ADR-0010 tại `docs/adr/` ghi các quyết định kiến trúc nền:
  stack Rust/Nuxt, đa tenant, chống trùng lịch, thanh toán VietQR, hợp đồng
  điện tử và các quyết định sản phẩm liên quan.
- `README.md` tổng quan sản phẩm, `.env.example` mẫu biến môi trường (chỉ
  placeholder, không chứa secret) và `.gitignore` cho Rust/Nuxt/media.

### Notes

- Các mặc định về giá thuê bao, tỷ lệ hoa hồng/cọc, thời hạn giữ lịch, bậc
  hoàn tiền và mô hình giữ tiền trong tài liệu đều là **quyết định mở — cần
  chủ dự án chốt**, kèm đề xuất mặc định để thảo luận, chưa phải cam kết.
- Nội dung nghiên cứu đối thủ và repository GitHub chỉ dùng để học pattern
  theo hướng clean-room; không sao chép code, asset hay văn bản marketing.
