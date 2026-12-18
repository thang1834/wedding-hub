-- Seed reference data (features #6, #8, #10, #14). Idempotent:
-- ON CONFLICT DO NOTHING everywhere. Mirrors src/rbac.rs role_permissions,
-- src/seed_data.rs and src/notifications.rs templates; keep in sync.

INSERT INTO roles (code, name_vi) VALUES
    ('PLATFORM_ADMIN', 'Quản trị nền tảng'),
    ('PLATFORM_SUPPORT', 'Hỗ trợ nền tảng'),
    ('VENDOR_OWNER', 'Chủ đơn vị dịch vụ'),
    ('VENDOR_MANAGER', 'Quản lý đơn vị dịch vụ'),
    ('VENDOR_STAFF', 'Nhân viên đơn vị dịch vụ'),
    ('FREELANCER', 'Nhân sự tự do'),
    ('COUPLE_OWNER', 'Cặp đôi (chủ kế hoạch cưới)'),
    ('FAMILY_MEMBER', 'Thành viên gia đình'),
    ('GUEST', 'Khách mời'),
    ('PARTNER', 'Đối tác')
ON CONFLICT (code) DO NOTHING;

INSERT INTO permissions (code) VALUES
    ('audit_log:read'),
    ('branch:manage'),
    ('branch:read'),
    ('media:read'),
    ('media:upload'),
    ('membership:invite'),
    ('membership:read'),
    ('membership:revoke'),
    ('notification:read'),
    ('organization:create'),
    ('organization:read'),
    ('organization:update'),
    ('platform_config:manage'),
    ('taxonomy:manage')
ON CONFLICT (code) DO NOTHING;

INSERT INTO role_permissions (role_code, permission_code) VALUES
    ('PLATFORM_ADMIN', 'taxonomy:manage'),
    ('PLATFORM_ADMIN', 'platform_config:manage'),
    ('PLATFORM_ADMIN', 'audit_log:read'),
    ('PLATFORM_ADMIN', 'organization:read'),
    ('PLATFORM_ADMIN', 'media:read'),
    ('PLATFORM_SUPPORT', 'audit_log:read'),
    ('VENDOR_OWNER', 'organization:create'),
    ('VENDOR_OWNER', 'organization:read'),
    ('VENDOR_OWNER', 'organization:update'),
    ('VENDOR_OWNER', 'branch:manage'),
    ('VENDOR_OWNER', 'branch:read'),
    ('VENDOR_OWNER', 'membership:invite'),
    ('VENDOR_OWNER', 'membership:revoke'),
    ('VENDOR_OWNER', 'membership:read'),
    ('VENDOR_OWNER', 'media:upload'),
    ('VENDOR_OWNER', 'media:read'),
    ('VENDOR_OWNER', 'audit_log:read'),
    ('VENDOR_OWNER', 'notification:read'),
    ('VENDOR_MANAGER', 'organization:read'),
    ('VENDOR_MANAGER', 'branch:read'),
    ('VENDOR_MANAGER', 'membership:invite'),
    ('VENDOR_MANAGER', 'membership:read'),
    ('VENDOR_MANAGER', 'media:upload'),
    ('VENDOR_MANAGER', 'media:read'),
    ('VENDOR_MANAGER', 'audit_log:read'),
    ('VENDOR_MANAGER', 'notification:read'),
    ('VENDOR_STAFF', 'organization:read'),
    ('VENDOR_STAFF', 'branch:read'),
    ('VENDOR_STAFF', 'media:upload'),
    ('VENDOR_STAFF', 'media:read'),
    ('VENDOR_STAFF', 'notification:read'),
    ('FREELANCER', 'organization:read'),
    ('FREELANCER', 'branch:read'),
    ('FREELANCER', 'media:upload'),
    ('FREELANCER', 'media:read'),
    ('FREELANCER', 'notification:read'),
    ('COUPLE_OWNER', 'media:upload'),
    ('COUPLE_OWNER', 'media:read'),
    ('COUPLE_OWNER', 'notification:read'),
    ('FAMILY_MEMBER', 'media:upload'),
    ('FAMILY_MEMBER', 'media:read'),
    ('FAMILY_MEMBER', 'notification:read'),
    ('PARTNER', 'media:upload'),
    ('PARTNER', 'media:read'),
    ('PARTNER', 'notification:read')
ON CONFLICT (role_code, permission_code) DO NOTHING;

INSERT INTO service_categories (code, name_vi, parent_code, sort_order) VALUES
    ('studio', 'Studio ảnh cưới', NULL, 1),
    ('bridal-dress', 'Váy cưới và áo dài', NULL, 2),
    ('makeup', 'Trang điểm cô dâu', NULL, 3),
    ('venue', 'Nhà hàng và sảnh tiệc', NULL, 4),
    ('catering', 'Tiệc cưới tại nhà', NULL, 5),
    ('decor-planner', 'Trang trí và wedding planner', NULL, 6),
    ('mc-band', 'MC, ban nhạc và DJ', NULL, 7),
    ('wedding-car', 'Xe hoa và xe đón khách', NULL, 8),
    ('rings-jewelry', 'Nhẫn cưới và trang sức', NULL, 9),
    ('invitations', 'Thiệp cưới giấy và online', NULL, 10),
    ('trap-le-vat', 'Tráp, mâm quả và lễ vật', NULL, 11),
    ('be-trap', 'Đội bê tráp', NULL, 12),
    ('photo-video', 'Quay phim phóng sự', NULL, 13),
    ('flowers', 'Hoa cưới', NULL, 14),
    ('cake', 'Bánh cưới', NULL, 15),
    ('honeymoon', 'Trăng mật', NULL, 16),
    ('freelancer', 'Nhân sự tự do', NULL, 17)
ON CONFLICT (code) DO NOTHING;

INSERT INTO provinces (code, name_vi) VALUES
    ('ha-noi', 'Hà Nội'),
    ('ho-chi-minh', 'TP. Hồ Chí Minh'),
    ('da-nang', 'Đà Nẵng'),
    ('hai-phong', 'Hải Phòng'),
    ('can-tho', 'Cần Thơ'),
    ('bac-ninh', 'Bắc Ninh'),
    ('bac-giang', 'Bắc Giang'),
    ('quang-ninh', 'Quảng Ninh'),
    ('hai-duong', 'Hải Dương'),
    ('hung-yen', 'Hưng Yên'),
    ('thai-nguyen', 'Thái Nguyên'),
    ('vinh-phuc', 'Vĩnh Phúc'),
    ('phu-tho', 'Phú Thọ'),
    ('thanh-hoa', 'Thanh Hóa'),
    ('nghe-an', 'Nghệ An'),
    ('ha-tinh', 'Hà Tĩnh'),
    ('thua-thien-hue', 'Thừa Thiên Huế'),
    ('quang-nam', 'Quảng Nam'),
    ('khanh-hoa', 'Khánh Hòa'),
    ('lam-dong', 'Lâm Đồng'),
    ('dong-nai', 'Đồng Nai'),
    ('binh-duong', 'Bình Dương'),
    ('ba-ria-vung-tau', 'Bà Rịa - Vũng Tàu'),
    ('long-an', 'Long An'),
    ('tien-giang', 'Tiền Giang'),
    ('ben-tre', 'Bến Tre'),
    ('dong-thap', 'Đồng Tháp'),
    ('an-giang', 'An Giang'),
    ('kien-giang', 'Kiên Giang'),
    ('ca-mau', 'Cà Mau')
ON CONFLICT (code) DO NOTHING;

INSERT INTO districts (code, province_code, name_vi) VALUES
    ('ha-noi-ba-dinh', 'ha-noi', 'Ba Đình'),
    ('ha-noi-hoan-kiem', 'ha-noi', 'Hoàn Kiếm'),
    ('ha-noi-cau-giay', 'ha-noi', 'Cầu Giấy'),
    ('ha-noi-dong-da', 'ha-noi', 'Đống Đa'),
    ('ha-noi-ha-dong', 'ha-noi', 'Hà Đông'),
    ('hcm-quan-1', 'ho-chi-minh', 'Quận 1'),
    ('hcm-quan-3', 'ho-chi-minh', 'Quận 3'),
    ('hcm-binh-thanh', 'ho-chi-minh', 'Bình Thạnh'),
    ('hcm-thu-duc', 'ho-chi-minh', 'TP. Thủ Đức'),
    ('hcm-tan-binh', 'ho-chi-minh', 'Tân Bình'),
    ('da-nang-hai-chau', 'da-nang', 'Hải Châu'),
    ('da-nang-thanh-khe', 'da-nang', 'Thanh Khê'),
    ('da-nang-son-tra', 'da-nang', 'Sơn Trà'),
    ('bac-ninh-tu-son', 'bac-ninh', 'Từ Sơn'),
    ('bac-ninh-yen-phong', 'bac-ninh', 'Yên Phong'),
    ('bac-giang-viet-yen', 'bac-giang', 'Việt Yên')
ON CONFLICT (code) DO NOTHING;

INSERT INTO checklist_templates (code, name_vi, region, items) VALUES
    ('chuan-mien-bac', 'Checklist cưới chuẩn miền Bắc', 'mien-bac', '[{"title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180}, {"title": "Đặt studio chụp ảnh cưới", "daysBefore": 150}, {"title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150}, {"title": "Chọn váy cưới và áo dài ăn hỏi", "daysBefore": 120}, {"title": "Đặt makeup ngày cưới", "daysBefore": 90}, {"title": "Chuẩn bị tráp lễ vật ăn hỏi", "daysBefore": 45}, {"title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30}, {"title": "Chốt số bàn với nhà hàng", "daysBefore": 7}, {"title": "Tổng duyệt kịch bản rước dâu", "daysBefore": 1}]'::jsonb)
ON CONFLICT (code) DO NOTHING;

INSERT INTO notification_templates (event_type, channel, subject_template, body_template) VALUES
    ('email_verify', 'email', 'Xác minh email của bạn', 'Xin chào {{name}}, mã xác minh email của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút.'),
    ('email_verify', 'in_app', 'Xác minh email của bạn', 'Xin chào {{name}}, mã xác minh email của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút.'),
    ('phone_verify', 'in_app', 'Xác minh số điện thoại', 'Xin chào {{name}}, mã xác minh số điện thoại của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút.'),
    ('password_reset', 'email', 'Đặt lại mật khẩu', 'Xin chào {{name}}, mã đặt lại mật khẩu của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút. Nếu bạn không yêu cầu, hãy bỏ qua thông báo này.'),
    ('password_reset', 'in_app', 'Đặt lại mật khẩu', 'Xin chào {{name}}, mã đặt lại mật khẩu của bạn là {{token}}. Mã có hiệu lực trong {{expiresMinutes}} phút. Nếu bạn không yêu cầu, hãy bỏ qua thông báo này.'),
    ('member_invited', 'email', 'Bạn được mời vào {{organizationName}}', 'Xin chào {{name}}, bạn vừa được thêm vào tổ chức {{organizationName}} với vai trò {{role}}.'),
    ('member_invited', 'in_app', 'Bạn được mời vào {{organizationName}}', 'Xin chào {{name}}, bạn vừa được thêm vào tổ chức {{organizationName}} với vai trò {{role}}.')
ON CONFLICT (event_type, channel) DO NOTHING;
