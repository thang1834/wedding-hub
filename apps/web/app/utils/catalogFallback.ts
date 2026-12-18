import type { Province, ServiceCategory } from '~/types/api';

/**
 * Static fallback shown only when the API is unreachable during SSR, so
 * public pages never render empty. Mirrors the backend seed taxonomy
 * (backend/src/seed_data.rs, feature #8); keep the two in sync.
 * These are category/province names only — never vendor listings.
 */
export const fallbackCategories: ServiceCategory[] = [
  ['studio', 'Studio ảnh cưới'],
  ['bridal-dress', 'Váy cưới và áo dài'],
  ['makeup', 'Trang điểm cô dâu'],
  ['venue', 'Nhà hàng và sảnh tiệc'],
  ['catering', 'Tiệc cưới tại nhà'],
  ['decor-planner', 'Trang trí và wedding planner'],
  ['mc-band', 'MC, ban nhạc và DJ'],
  ['wedding-car', 'Xe hoa và xe đón khách'],
  ['rings-jewelry', 'Nhẫn cưới và trang sức'],
  ['invitations', 'Thiệp cưới giấy và online'],
  ['trap-le-vat', 'Tráp, mâm quả và lễ vật'],
  ['be-trap', 'Đội bê tráp'],
  ['photo-video', 'Quay phim phóng sự'],
  ['flowers', 'Hoa cưới'],
  ['cake', 'Bánh cưới'],
  ['honeymoon', 'Trăng mật'],
  ['freelancer', 'Nhân sự tự do'],
].map(([code, nameVi], index) => ({
  code: code as string,
  nameVi: nameVi as string,
  parentCode: null,
  sortOrder: index + 1,
}));

export const fallbackProvinces: Province[] = [
  ['ha-noi', 'Hà Nội'],
  ['ho-chi-minh', 'TP. Hồ Chí Minh'],
  ['da-nang', 'Đà Nẵng'],
  ['hai-phong', 'Hải Phòng'],
  ['can-tho', 'Cần Thơ'],
  ['bac-ninh', 'Bắc Ninh'],
  ['bac-giang', 'Bắc Giang'],
  ['quang-ninh', 'Quảng Ninh'],
  ['hai-duong', 'Hải Dương'],
  ['hung-yen', 'Hưng Yên'],
  ['thai-nguyen', 'Thái Nguyên'],
  ['vinh-phuc', 'Vĩnh Phúc'],
  ['phu-tho', 'Phú Thọ'],
  ['thanh-hoa', 'Thanh Hóa'],
  ['nghe-an', 'Nghệ An'],
  ['ha-tinh', 'Hà Tĩnh'],
  ['thua-thien-hue', 'Thừa Thiên Huế'],
  ['quang-nam', 'Quảng Nam'],
  ['khanh-hoa', 'Khánh Hòa'],
  ['lam-dong', 'Lâm Đồng'],
  ['dong-nai', 'Đồng Nai'],
  ['binh-duong', 'Bình Dương'],
  ['ba-ria-vung-tau', 'Bà Rịa - Vũng Tàu'],
  ['long-an', 'Long An'],
  ['tien-giang', 'Tiền Giang'],
  ['ben-tre', 'Bến Tre'],
  ['dong-thap', 'Đồng Tháp'],
  ['an-giang', 'An Giang'],
  ['kien-giang', 'Kiên Giang'],
  ['ca-mau', 'Cà Mau'],
].map(([code, nameVi]) => ({ code: code as string, nameVi: nameVi as string }));
