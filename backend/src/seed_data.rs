//! Seed reference data (features #8, #14): wedding service taxonomy,
//! provinces/districts and checklist templates. No real customer data.
//! The same rows are inserted by SQL migration 0002 for PostgreSQL; keep the
//! two in sync when editing.

use crate::models::{ChecklistTemplate, District, Province, ServiceCategory};
use serde_json::json;

pub fn service_categories() -> Vec<ServiceCategory> {
    let rows: &[(&str, &str)] = &[
        ("studio", "Studio ảnh cưới"),
        ("bridal-dress", "Váy cưới và áo dài"),
        ("makeup", "Trang điểm cô dâu"),
        ("venue", "Nhà hàng và sảnh tiệc"),
        ("catering", "Tiệc cưới tại nhà"),
        ("decor-planner", "Trang trí và wedding planner"),
        ("mc-band", "MC, ban nhạc và DJ"),
        ("wedding-car", "Xe hoa và xe đón khách"),
        ("rings-jewelry", "Nhẫn cưới và trang sức"),
        ("invitations", "Thiệp cưới giấy và online"),
        ("trap-le-vat", "Tráp, mâm quả và lễ vật"),
        ("be-trap", "Đội bê tráp"),
        ("photo-video", "Quay phim phóng sự"),
        ("flowers", "Hoa cưới"),
        ("cake", "Bánh cưới"),
        ("honeymoon", "Trăng mật"),
        ("freelancer", "Nhân sự tự do"),
    ];
    rows.iter()
        .enumerate()
        .map(|(i, (code, name))| ServiceCategory {
            code: (*code).to_owned(),
            name_vi: (*name).to_owned(),
            parent_code: None,
            sort_order: i32::try_from(i + 1).unwrap_or(0),
        })
        .collect()
}

/// Province seed (slug codes). Partial launch seed — the full administrative
/// list is maintained as reference data, not code (feature #8).
pub fn provinces() -> Vec<Province> {
    let rows: &[(&str, &str)] = &[
        ("ha-noi", "Hà Nội"),
        ("ho-chi-minh", "TP. Hồ Chí Minh"),
        ("da-nang", "Đà Nẵng"),
        ("hai-phong", "Hải Phòng"),
        ("can-tho", "Cần Thơ"),
        ("bac-ninh", "Bắc Ninh"),
        ("bac-giang", "Bắc Giang"),
        ("quang-ninh", "Quảng Ninh"),
        ("hai-duong", "Hải Dương"),
        ("hung-yen", "Hưng Yên"),
        ("thai-nguyen", "Thái Nguyên"),
        ("vinh-phuc", "Vĩnh Phúc"),
        ("phu-tho", "Phú Thọ"),
        ("thanh-hoa", "Thanh Hóa"),
        ("nghe-an", "Nghệ An"),
        ("ha-tinh", "Hà Tĩnh"),
        ("thua-thien-hue", "Thừa Thiên Huế"),
        ("quang-nam", "Quảng Nam"),
        ("khanh-hoa", "Khánh Hòa"),
        ("lam-dong", "Lâm Đồng"),
        ("dong-nai", "Đồng Nai"),
        ("binh-duong", "Bình Dương"),
        ("ba-ria-vung-tau", "Bà Rịa - Vũng Tàu"),
        ("long-an", "Long An"),
        ("tien-giang", "Tiền Giang"),
        ("ben-tre", "Bến Tre"),
        ("dong-thap", "Đồng Tháp"),
        ("an-giang", "An Giang"),
        ("kien-giang", "Kiên Giang"),
        ("ca-mau", "Cà Mau"),
    ];
    rows.iter()
        .map(|(code, name)| Province {
            code: (*code).to_owned(),
            name_vi: (*name).to_owned(),
        })
        .collect()
}

pub fn districts() -> Vec<District> {
    let rows: &[(&str, &str, &str)] = &[
        ("ha-noi-ba-dinh", "ha-noi", "Ba Đình"),
        ("ha-noi-hoan-kiem", "ha-noi", "Hoàn Kiếm"),
        ("ha-noi-cau-giay", "ha-noi", "Cầu Giấy"),
        ("ha-noi-dong-da", "ha-noi", "Đống Đa"),
        ("ha-noi-ha-dong", "ha-noi", "Hà Đông"),
        ("hcm-quan-1", "ho-chi-minh", "Quận 1"),
        ("hcm-quan-3", "ho-chi-minh", "Quận 3"),
        ("hcm-binh-thanh", "ho-chi-minh", "Bình Thạnh"),
        ("hcm-thu-duc", "ho-chi-minh", "TP. Thủ Đức"),
        ("hcm-tan-binh", "ho-chi-minh", "Tân Bình"),
        ("da-nang-hai-chau", "da-nang", "Hải Châu"),
        ("da-nang-thanh-khe", "da-nang", "Thanh Khê"),
        ("da-nang-son-tra", "da-nang", "Sơn Trà"),
        ("bac-ninh-tu-son", "bac-ninh", "Từ Sơn"),
        ("bac-ninh-yen-phong", "bac-ninh", "Yên Phong"),
        ("bac-giang-viet-yen", "bac-giang", "Việt Yên"),
    ];
    rows.iter()
        .map(|(code, province, name)| District {
            code: (*code).to_owned(),
            province_code: (*province).to_owned(),
            name_vi: (*name).to_owned(),
        })
        .collect()
}

pub fn checklist_templates() -> Vec<ChecklistTemplate> {
    vec![
        ChecklistTemplate {
            code: "chuan-mien-bac".to_owned(),
            name_vi: "Checklist cưới chuẩn miền Bắc".to_owned(),
            region: Some("mien-bac".to_owned()),
            items: json!([
                { "title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180 },
                { "title": "Đặt studio chụp ảnh cưới", "daysBefore": 150 },
                { "title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150 },
                { "title": "Chọn váy cưới và áo dài ăn hỏi", "daysBefore": 120 },
                { "title": "Đặt makeup ngày cưới", "daysBefore": 90 },
                { "title": "Chuẩn bị tráp lễ vật ăn hỏi", "daysBefore": 45 },
                { "title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30 },
                { "title": "Chốt số bàn với nhà hàng", "daysBefore": 7 },
                { "title": "Tổng duyệt kịch bản rước dâu", "daysBefore": 1 }
            ]),
        },
        ChecklistTemplate {
            code: "chuan-mien-trung".to_owned(),
            name_vi: "Checklist cưới chuẩn miền Trung".to_owned(),
            region: Some("mien-trung".to_owned()),
            items: json!([
                { "title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180 },
                { "title": "Đặt studio chụp ảnh cưới", "daysBefore": 150 },
                { "title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150 },
                { "title": "Chuẩn bị mâm quả theo phong tục miền Trung", "daysBefore": 30 },
                { "title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30 },
                { "title": "Chốt số bàn với nhà hàng", "daysBefore": 7 }
            ]),
        },
        ChecklistTemplate {
            code: "chuan-mien-nam".to_owned(),
            name_vi: "Checklist cưới chuẩn miền Nam".to_owned(),
            region: Some("mien-nam".to_owned()),
            items: json!([
                { "title": "Chốt ngày dạm ngõ, ăn hỏi, cưới", "daysBefore": 180 },
                { "title": "Đặt studio chụp ảnh cưới", "daysBefore": 150 },
                { "title": "Đặt nhà hàng/sảnh tiệc", "daysBefore": 150 },
                { "title": "Chuẩn bị mâm quả sáu/ tám quả và heo quay", "daysBefore": 30 },
                { "title": "Gửi thiệp mời và chốt RSVP", "daysBefore": 30 },
                { "title": "Chốt số bàn với nhà hàng", "daysBefore": 7 }
            ]),
        },
    ]
}
