# Tham Khảo Nghiên Cứu GitHub Cho Wedding Hub

> Khảo sát ngày 17/12/2026 (Asia/Saigon), 25 repository. Mục đích: học **mẫu
> tính năng, mô hình dữ liệu, luồng nghiệp vụ và kiến trúc**. Không sao chép
> code, giao diện, nội dung, ảnh, tên thương hiệu hay dữ liệu mẫu của bất kỳ
> repo nào. Phân tích đối thủ thương mại nằm ở
> [competitor-analysis.md](competitor-analysis.md); tính năng đích nằm ở
> [feature-catalog.md](feature-catalog.md).

## Kết luận

- Không có repo open-source trưởng thành nào bao phủ trọn Wedding Hub tại Việt
  Nam (cặp đôi lập kế hoạch + studio/áo cưới + makeup + nhà hàng/sảnh +
  marketplace + nhân sự + hợp đồng/cọc + CRM + gallery/proofing).
- Repo cưới trực tiếp phần lớn là dự án cá nhân/đồ án/template thiệp/sản phẩm
  rất mới: giá trị là **pattern nghiệp vụ**, không phải nền tảng để fork.
- Hạ tầng trưởng thành nằm ngoài ngành cưới: Mercur/Medusa (marketplace),
  Cal.diy/Easy!Appointments/LibreBooking (lịch/tài nguyên), Twenty (CRM),
  Lumio/Lychee (gallery), Documenso (ký hợp đồng).
- Wedding Hub tự xây domain core theo nghiệp vụ Việt Nam; chỉ cân nhắc thư
  viện/module có license permissive rõ ràng. Không đưa code
  GPL/AGPL/source-available vào sản phẩm đóng nếu chưa có quyết định pháp lý
  riêng.
- Pattern quan trọng nhất: một hồ sơ cưới/sự kiện trung tâm nối nhiều lễ, khách
  theo hộ, vendor/nhân sự/tài nguyên, báo giá–hợp đồng–cọc–thanh toán, timeline
  ngày cưới dời giờ được, trang riêng từng vendor/nhân sự, RSVP link cá nhân/QR,
  sổ tiền mừng tách khỏi doanh thu nhà cung cấp.

## Quy tắc clean-room (bắt buộc)

1. Chỉ học khái niệm, luồng và mô hình dữ liệu ở mức ý tưởng; tự viết đặc tả,
   schema, code và giao diện của Wedding Hub. Không copy code, comment, tên
   biến, cấu trúc thư mục đặc trưng, giao diện, nội dung, ảnh, nhạc, font, dữ
   liệu mẫu hay tên thương hiệu từ repo tham khảo.
2. Repo **không có license rõ ràng = all rights reserved** cho mục đích tái sử
   dụng, dù code public trên GitHub. Điều khoản personal-use/not-for-resale
   không phải license open-source.
3. Trước khi dùng bất kỳ thư viện/module nào: kiểm tra `LICENSE`, `NOTICE`,
   thư mục `ee/`/`enterprise/`/source-available và license của asset tại đúng
   commit dự định dùng; khóa version; quét license/SBOM.
4. Ghi mọi thành phần bên thứ ba vào `THIRD_PARTY_NOTICES` ở gốc repo (quy
   trình ở cuối tài liệu này) kèm bằng chứng license tại commit đã chọn.
5. Cảnh báo bảo mật: nhiều "Wedding Management System" PHP cũ có CVE SQL
   injection/file upload. Không tải/chạy gói source không rõ nguồn. Nguồn cảnh
   báo: https://patchthecve.com/vendor/wedding-management-system-project.html

## Nhóm A — Wedding planner, website cưới, RSVP

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [aibymee/wedding-planner](https://github.com/aibymee/wedding-planner) | "free for personal use, not for resale" — không phải OSS | Dashboard tiến độ, checklist tính ngược, khách/RSVP, sơ đồ bàn kéo thả, ngân sách đã trả/còn nợ, vendor pipeline | Không dùng code/giao diện thương mại; local-only, không multi-user |
| [guiloklex-hub/wedding-management-system](https://github.com/guiloklex-hub/wedding-management-system) ([giới thiệu](https://paivalab.com.br/en/wedding-finance-planner)) | MIT (theo trang giới thiệu) | Nhiều module một database, KPI tài chính ẩn tiền theo vai, venue shortlist, khách plus-one/VIP/phía gia đình, RSVP link riêng, xếp bàn kiểm sức chứa, export có checksum | SQLite/single-couple không hợp marketplace; dùng code MIT phải giữ notice |
| [RajwanYair/Wedding](https://github.com/rajwanyair/wedding) | MIT | RSVP funnel, khách theo phía, floor plan, mời qua chat template, check-in ngày cưới, planner nhiều event theo `event_id` | Single-tenant/Google Sheets không làm nền SaaS; không lấy theme/nội dung |
| [milenoss/toastroll](https://github.com/milenoss/toastroll) | **AGPL-3.0**; tên/logo/ảnh ngoài license code | Run-of-show nhiều ngày, "running late" dời mốc sau giữ mốc cố định + undo, trang riêng từng supplier, QR bàn tải ảnh, token theo vai | Không đưa code AGPL vào sản phẩm đóng; repo rất mới |
| [petershaan12/Weddingly-Free](https://github.com/petershaan12/Weddingly-Free) | MIT (README) | Template thiệp số, RSVP tùy biến câu hỏi, tách nội dung thiệp khỏi phản hồi | Template một đám cưới; thay toàn bộ asset demo |
| [juw12/undanu](https://github.com/juw12/undanu) | MIT | Link riêng từng khách, theo dõi mở thiệp/RSVP, QR e-pass check-in, ước tính suất ăn, export CSV | Quy mô/độ trưởng thành thấp; không lấy mẫu thiệp |
| [nguyenhuugiatri/iphone-wedding-invitation](https://github.com/nguyenhuugiatri/iphone-wedding-invitation) | Code MIT; ảnh/nhạc/component license riêng (`CREDITS.md`) | Thiệp mobile-first, RSVP phân nhánh, số người đi cùng, nhu cầu xe đưa đón | Kiểm tra từng asset; không mô phỏng giao diện/thương hiệu iPhone |
| [parta99/pawiwahan](https://github.com/parta99/pawiwahan) | MIT trong thư mục theme — cần xác minh phạm vi toàn repo | Thiệp theo văn hóa địa phương, lời chúc/RSVP real-time, thống kê tham dự, demo mode | Không lấy theme/asset; Firebase/localStorage không đủ cho tiền/hợp đồng |

## Nhóm B — Marketplace nhà cung cấp và nền tảng sự kiện

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [web-codings123/EazyWed](https://github.com/web-codings123/EazyWed) | MIT | Lọc vendor theo danh mục/địa điểm/giá/rating, so sánh, đặt dịch vụ, nhắn tin, xác minh vendor, review có moderation + vendor phản hồi | Dấu hiệu đồ án, không release/bằng chứng production; chỉ học checklist tính năng |
| [canerduru/wedyplan](https://github.com/canerduru/wedyplan/blob/HEAD/ARCHITECTURE.md) | Chưa xác minh — coi như không có quyền tái sử dụng | Vendor bidding state machine `Requested -> Bid Submitted -> Accepted/Rejected -> Contracted`, khách hai phía, hoa hồng, RBAC + resource-based access | Chỉ học khái niệm state machine, tự viết đặc tả |
| [Resnovas/Eventiva](https://github.com/Resnovas/Eventiva) | Fair Core License 1.0 (FCL-1.0-MIT), không phải MIT thuần | Directory nối vận hành, một yêu cầu nhiều supplier so báo giá, review xác minh, CRM pipeline, roster kỹ năng/khả dụng, inventory, offline ngày sự kiện | Đang rebuild, chưa có product features; không dùng code khi chưa đọc FCL |
| [Rukundo-elie/Wedding-Planner-Platform](https://github.com/rukundo-elie/wedding-planner-platform/blob/HEAD/documentation/SRS.md) | Chưa xác minh | Phân vai client/planner/admin, gói dịch vụ, budget allocation, vendor directory, booking theo ngày | SRS không chứng minh code hoàn thiện; không sao chép văn bản |

## Nhóm C — Tiệc cưới, sảnh, nhà hàng

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [quanlytieccuoi-team/QuanLyTiecCuoi](https://deepwiki.com/quanlytieccuoi-team/QuanLyTiecCuoi) | Chưa xác minh | Nghiệp vụ Việt Nam: loại sảnh/giá tối thiểu, ca tiệc, thực đơn, tiệc–dịch vụ nhiều-nhiều lưu **giá thực tế lúc đặt**, quy định giới hạn, khả dụng theo sảnh + ca | Không lấy schema/code/mock data; mock fallback khi DB lỗi nguy hiểm cho hệ tiền thật — tự thiết kế constraint/transaction |
| [christopherohit/RavenWedding](https://github.com/christopherohit/RavenWedding) | Chưa xác minh | Workflow desktop nhà hàng: onboarding, tạo tiệc, layout, task, hồ sơ khách | Công nghệ cũ, license chưa rõ; chỉ tham khảo danh mục màn hình |
| [salilkanetkar/Wedding-Management-System](https://github.com/salilkanetkar/Wedding-Management-System) | Chưa xác minh | Truy vấn/báo cáo cơ bản thời kỳ đầu | Đồ án cũ; không làm nền, không sao chép schema |

## Nhóm D — Booking, lịch hẹn, tài nguyên

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [calcom/cal.diy](https://github.com/calcom/cal.diy) | MIT (community edition) | Event type, availability/working hours, buffer, timezone, booking page, reschedule/cancel, đồng bộ lịch ngoài, chống double-booking, intake questions | README cảnh báo personal/non-production, đã bỏ Teams/Organizations/Workflows/SSO; codebase lớn lệch stack — ưu tiên tự xây booking core nhỏ đúng domain cưới |
| [alextselegidis/easyappointments](https://github.com/alextselegidis/easyappointments) | **GPL-3.0** (nội dung CC BY 3.0) | Mô hình service–provider–working plan–booking rules hợp studio/makeup; giờ làm/ngày nghỉ riêng, dịch vụ có thời lượng/giá, đặt không cần tài khoản, vai secretary, API/webhook | Không copy code GPL vào sản phẩm đóng; chỉ học mô hình |
| [LibreBooking/librebooking](https://osssoftware.org/tools/librebooking/) | **GPL-3.0** | Đặt **tài nguyên** (sảnh, phòng, xe, thiết bị, váy theo size), multi-resource, waitlist, quota/credit, blackout, approval, RBAC, báo cáo sử dụng | Không copy code GPL; lịch sử advisory cho thấy booking public phải threat-model kỹ |

## Nhóm E — Multi-vendor marketplace, commerce core

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [mercurjs/mercur](https://github.com/mercurjs/mercur) | Core MIT; Enterprise cấp phép riêng | Vendor onboarding, user thuộc nhiều seller, catalog/offer theo vendor, admin/vendor panel tách, commission, payout, order splitting, workflow mở rộng | Domain hàng vật lý khác booking dịch vụ theo ngày/giờ; không giả định tính năng Enterprise nằm trong MIT core |
| [medusajs/medusa](https://github.com/medusajs/medusa) | Core MIT; package Enterprise (RBAC/OIDC/audit) thương mại | Tách module catalog/pricing/order/payment/promotion/inventory, workflow rollback, event bus, locking, promotion rule | Không adopt toàn bộ chỉ để có coupon/order; kiểm tra `ENTERPRISE-LICENSE.md` |
| [sharetribe/sharetribe](https://osssoftware.org/tools/sharetribe/) | Sharetribe Community Public License 1.0 — source-available, không phải OSI OSS | Marketplace dịch vụ/cho thuê: listing, inquiry/booking, thanh toán, review, quản trị marketplace | Bản Go ít duy trì; license hạn chế; chỉ học khái niệm |

## Nhóm F — Studio ảnh, gallery, CRM, hợp đồng

| Repo | License | Pattern nên học | Cảnh báo |
|---|---|---|---|
| [markusthiel/lumio](https://github.com/markusthiel/lumio) | Functional Source License 1.1 (FSL-1.1-ALv2) — source-available, cấm SaaS cạnh tranh trong hạn license | Gallery khách, proofing like/tag/rating/comment/annotation, chọn ảnh album, direct-to-S3, signed URL/mật khẩu/hạn link, whitelabel, print shop, webhook ký secret, multi-tenant studio | Nguồn pattern gallery mạnh nhất nhưng phải clean-room tuyệt đối; không dùng code/brand/asset |
| [LycheeOrg/Lychee](https://osssoftware.org/tools/lychee/) | MIT (một số tính năng Supporter Edition ngoài repo) | Album hierarchy, upload/sort/share, quyền album, metadata, gallery nhanh | Thiếu proofing thương mại/chọn ảnh album/bán in/CRM studio |
| [twentyhq/twenty](https://appsgit.com/apps/twenty) | **AGPL-3.0**; file Enterprise thương mại | CRM object liên kết people/company/deal, pipeline, custom fields/views, timeline, workflow, phân quyền, API có kiểm soát | Không copy code AGPL/Enterprise; CRM tổng quát quá rộng — cần lead cưới riêng |
| [documenso/documenso](https://github.com/documenso/documenso) | **AGPL-3.0**; tính năng ee trả phí | Template hợp đồng, field ký, nhiều người ký theo thứ tự, nhắc ký, audit trail, webhook/API, lưu PDF + bằng chứng | Không copy code AGPL/ee; pháp lý chữ ký điện tử Việt Nam phải tư vấn riêng |

## Pattern đưa vào đặc tả Wedding Hub

1. Một wedding workspace, nhiều lễ (dạm ngõ, ăn hỏi, gia tiên, rước dâu, tiệc
   hai nhà, lại mặt), mỗi lễ ngày/giờ/địa điểm/khách/vendor/timeline riêng.
2. Khách theo hộ và theo lễ: số người, trẻ em, ăn chay/dị ứng, xe đưa đón, phía
   nhà, nhóm quan hệ, mức ưu tiên.
3. Link riêng + QR cho thiệp/RSVP/check-in/album: token có hạn, thu hồi được,
   không lộ danh sách khách/ngân sách/sổ mừng.
4. Checklist tính ngược theo vùng/miền/tôn giáo/quy mô; đổi ngày tự dời hạn;
   người phụ trách, phụ thuộc, bằng chứng hoàn thành.
5. Ngân sách hai nhà: dự toán, báo giá, giá chốt, đã cọc, đợt thanh toán, còn
   nợ, bên chi trả; sổ mừng tách khỏi doanh thu vendor.
6. Vendor bidding/so báo giá: một yêu cầu nhiều đơn vị, báo giá có hạn, so điều
   khoản, chọn thầu, sinh hợp đồng, state machine + audit.
7. Booking người + tài nguyên: availability, buffer, blackout, hold hết hạn,
   chống trùng bằng transaction/constraint (xem
   [ADR-0004](../adr/0004-booking-resource-hold-model.md)).
8. Hold–deposit–confirm: giữ lịch có thời hạn, cọc mới xác nhận, hủy/đổi tính
   phí theo mốc, không trạng thái "đã đặt" mơ hồ.
9. Run-of-show ngày cưới: cue từng vendor/nhân sự, trang riêng, dời giờ dây
   chuyền, undo, thông báo thay đổi.
10. CRM studio/vendor: lead, lịch tư vấn/thử váy/thử món, báo giá, hợp đồng,
    cọc, thực hiện, bàn giao, sau cưới, review xác minh.
11. Gallery/proofing: chọn ảnh, comment/annotation, duyệt bản sửa, tải file theo
    quyền, bán ảnh in/album, hạn lưu trữ, watermark (xem
    [ADR-0006](../adr/0006-media-gallery-object-storage.md)).
12. Marketplace trust: xác minh doanh nghiệp, lịch trống thật, giá từ, điều
    khoản hủy, review gắn booking thật, khiếu nại, hoa hồng/payout.
13. Coupon có rule: phạm vi, thời gian, số lượt, giá trị tối thiểu, ai chịu chi
    phí, chống lạm dụng, hạch toán hoa hồng (xem
    [ADR-0008](../adr/0008-marketplace-commission-coupon.md)).
14. Phân quyền theo tenant và quan hệ; dữ liệu tiền/hợp đồng/khách có quyền
    riêng (xem [ADR-0007](../adr/0007-rbac-roles-permissions.md)).
15. Offline/QR ngày cưới: check-in, danh sách bàn, liên hệ khẩn cấp khi mạng
    yếu; đồng bộ lại có kiểm soát xung đột.

## Cảnh báo license tóm tắt

| Loại | Repo tiêu biểu | Quy tắc Wedding Hub |
|---|---|---|
| MIT/Apache/BSD | Cal.diy, Mercur/Medusa core, Lychee, Weddingly-Free, undanu | Được dùng thương mại nhưng giữ copyright/license/NOTICE; kiểm tra asset/font/ảnh/nhạc/dữ liệu mẫu/dependency |
| GPL-3.0 | Easy!Appointments, LibreBooking | Không copy code vào sản phẩm đóng nếu chưa chấp nhận nghĩa vụ GPL hoặc có tư vấn pháp lý |
| AGPL-3.0 | Toast Roll, Twenty, Documenso | Chạy bản sửa đổi dạng dịch vụ mạng có thể kích hoạt nghĩa vụ cung cấp source tương ứng |
| Source-available/open-core | Lumio (FSL), Sharetribe, Eventiva (FCL), Mercur/Medusa/Twenty/Documenso Enterprise | "Public trên GitHub" không đồng nghĩa được làm SaaS cạnh tranh |
| Không license/personal-use | aibymee, repo chưa xác minh license | Không dùng code/asset |
| Archived/chất lượng thấp | Template archived, đồ án cũ, mock data, Sheets/localStorage làm DB chính, PHP cũ có CVE | Chỉ học khái niệm nếu cần |

## Quy trình THIRD_PARTY_NOTICES

1. File `THIRD_PARTY_NOTICES` ở gốc repo là sổ đăng ký mọi thành phần bên thứ
   ba được **dùng thật** (thư viện, module, font, icon, asset), không phải danh
   sách repo tham khảo ý tưởng — repo chỉ học pattern clean-room không ghi vào
   đây nhưng vẫn giữ trong tài liệu này.
2. Mỗi dòng ghi: tên thành phần, version/commit khóa cứng, URL nguồn, license
   (SPDX), phạm vi dùng (backend/frontend/asset), đường dẫn file license/NOTICE
   gốc được giữ kèm, ngày kiểm tra và người kiểm tra.
3. Trước khi thêm dependency: đọc `LICENSE`/`NOTICE` tại đúng version, kiểm tra
   thư mục `ee/`/`enterprise/`, quét license/SBOM tự động trong CI, lưu bằng
   chứng license (bản chụp file license tại commit đã chọn).
4. License GPL/AGPL/source-available/không rõ: dừng, cần quyết định pháp lý
   riêng của chủ dự án trước khi đưa vào; mặc định là không dùng.
5. Nâng version dependency là kiểm tra lại license; thay đổi license giữa các
   version phải ghi rõ trong `THIRD_PARTY_NOTICES` và PR mô tả.
6. Asset (ảnh, nhạc, font, icon, mẫu thiệp) có license riêng tách khỏi code:
   ghi từng asset hoặc bộ asset, không suy ra từ license của repo chứa nó.
