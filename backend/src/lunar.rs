//! Vietnamese lunar calendar conversion (feature #31).
//!
//! Implements the standard astronomical algorithm for the Vietnamese
//! calendar (new-moon and sun-longitude computation at UTC+7, as published
//! by Hồ Ngọc Đức): the lunar month containing the winter solstice is
//! month 11, and a leap month is the first month after it that contains
//! no major solar term. Results are reference information for planning;
//! families still confirm ceremonial dates themselves.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::as_conversions,
    reason = "astronomical calendar algorithm computes in f64 Julian days"
)]

use chrono::NaiveDate;

const TIME_ZONE: f64 = 7.0;
const PI: f64 = std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LunarDate {
    pub day: u32,
    pub month: u32,
    pub year: i32,
    pub leap: bool,
}

fn jd_from_date(day: u32, month: u32, year: i32) -> i64 {
    let a = (14 - i64::from(month)) / 12;
    let y = i64::from(year) + 4800 - a;
    let m = i64::from(month) + 12 * a - 3;
    let mut jd = i64::from(day) + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;
    if jd < 2_299_161 {
        jd = i64::from(day) + (153 * m + 2) / 5 + 365 * y + y / 4 - 32_083;
    }
    jd
}

/// Julian day number of the `k`-th new moon (local date at UTC+7).
fn new_moon_day(k: i64) -> i64 {
    let t = k as f64 / 1236.85;
    let t2 = t * t;
    let t3 = t2 * t;
    let dr = PI / 180.0;
    let mut jd1 =
        2_415_020.759_33 + 29.530_588_68 * k as f64 + 0.000_117_8 * t2 - 0.000_000_155 * t3;
    jd1 += 0.00033 * (166.56 + 132.87 * t - 0.009_173 * t2).to_radians().sin();
    let m = 359.2242 + 29.105_356_08 * k as f64 - 0.000_033_3 * t2 - 0.000_003_47 * t3;
    let mpr = 306.0253 + 385.816_918_06 * k as f64 + 0.010_730_6 * t2 + 0.000_012_36 * t3;
    let f = 21.2964 + 390.670_506_46 * k as f64 - 0.001_652_8 * t2 - 0.000_002_39 * t3;
    let c1 = (0.1734 - 0.000_393 * t) * (m * dr).sin() + 0.0021 * (2.0 * m * dr).sin()
        - 0.4068 * (mpr * dr).sin()
        + 0.0161 * (2.0 * mpr * dr).sin()
        - 0.0004 * (3.0 * mpr * dr).sin()
        + 0.0104 * (2.0 * f * dr).sin()
        - 0.0051 * ((m + mpr) * dr).sin()
        - 0.0074 * ((m - mpr) * dr).sin()
        + 0.0004 * ((2.0 * f + m) * dr).sin()
        - 0.0004 * ((2.0 * f - m) * dr).sin()
        - 0.0006 * ((2.0 * f + mpr) * dr).sin()
        + 0.0010 * ((2.0 * f - mpr) * dr).sin()
        + 0.0005 * ((2.0 * mpr + m) * dr).sin();
    let delta = if t < -11.0 {
        0.001 + 0.000_839 * t + 0.000_226_1 * t2 - 0.000_008_45 * t3 - 0.000_000_081 * t * t3
    } else {
        -0.000_278 + 0.000_265 * t + 0.000_262 * t2
    };
    let jd_new = jd1 + c1 - delta;
    (jd_new + 0.5 + TIME_ZONE / 24.0).floor() as i64
}

/// Sun longitude sector (0..=11, each 30°) at local midnight of `jdn`.
fn sun_longitude_sector(jdn: i64) -> i64 {
    let t = (jdn as f64 - 2_451_545.5 - TIME_ZONE / 24.0) / 36_525.0;
    let t2 = t * t;
    let dr = PI / 180.0;
    let m = 357.52910 + 35_999.050_30 * t - 0.000_155_9 * t2 - 0.000_000_48 * t * t2;
    let l0 = 280.46645 + 36_000.769_83 * t + 0.000_303_2 * t2;
    let dl = (1.914_600 - 0.004_817 * t - 0.000_014 * t2) * (m * dr).sin()
        + (0.019_993 - 0.000_101 * t) * (2.0 * m * dr).sin()
        + 0.000_290 * (3.0 * m * dr).sin();
    let mut longitude = (l0 + dl) % 360.0;
    if longitude < 0.0 {
        longitude += 360.0;
    }
    (longitude / 30.0).floor() as i64
}

/// Start (Julian day) of lunar month 11 of the given solar year.
fn lunar_month_11(year: i32) -> i64 {
    let off = jd_from_date(31, 12, year) - 2_415_021;
    let k = (off as f64 / 29.530_588_853).floor() as i64;
    let mut nm = new_moon_day(k);
    if sun_longitude_sector(nm) >= 9 {
        nm = new_moon_day(k - 1);
    }
    nm
}

/// Offset of the leap month after month 11 starting at `a11`.
fn leap_month_offset(a11: i64) -> i64 {
    let k = ((a11 as f64 - 2_415_021.076_998_695) / 29.530_588_853 + 0.5).floor() as i64;
    let mut last;
    let mut i = 1;
    let mut arc = sun_longitude_sector(new_moon_day(k + i));
    loop {
        last = arc;
        i += 1;
        arc = sun_longitude_sector(new_moon_day(k + i));
        if arc == last || i >= 14 {
            break;
        }
    }
    i - 1
}

/// Convert a solar date to the Vietnamese lunar date.
pub fn solar_to_lunar(date: NaiveDate) -> LunarDate {
    use chrono::Datelike;
    let (day, month, year) = (date.day(), date.month(), date.year());
    let day_number = jd_from_date(day, month, year);
    let k = ((day_number as f64 - 2_415_021.076_998_695) / 29.530_588_853).floor() as i64;
    let mut month_start = new_moon_day(k + 1);
    if month_start > day_number {
        month_start = new_moon_day(k);
    }
    let mut a11 = lunar_month_11(year);
    let mut b11 = a11;
    let lunar_year = if a11 >= month_start {
        a11 = lunar_month_11(year - 1);
        year
    } else {
        b11 = lunar_month_11(year + 1);
        year + 1
    };
    let lunar_day = day_number - month_start + 1;
    let diff = (month_start - a11) / 29;
    let mut lunar_month = diff + 11;
    let mut leap = false;
    if b11 - a11 > 365 {
        let leap_offset = leap_month_offset(a11);
        if diff >= leap_offset {
            lunar_month = diff + 10;
            if diff == leap_offset {
                leap = true;
            }
        }
    }
    if lunar_month > 12 {
        lunar_month -= 12;
    }
    if lunar_month >= 11 && diff < 4 {
        // Month 11/12 belong to the previous lunar year number.
        return LunarDate {
            day: u32::try_from(lunar_day).unwrap_or(1),
            month: u32::try_from(lunar_month).unwrap_or(1),
            year: lunar_year - 1,
            leap,
        };
    }
    LunarDate {
        day: u32::try_from(lunar_day).unwrap_or(1),
        month: u32::try_from(lunar_month).unwrap_or(1),
        year: lunar_year,
        leap,
    }
}

/// Can–Chi name of a lunar year, e.g. 2026 -> "Bính Ngọ".
pub fn can_chi_year(lunar_year: i32) -> String {
    const CAN: [&str; 10] = [
        "Canh", "Tân", "Nhâm", "Quý", "Giáp", "Ất", "Bính", "Đinh", "Mậu", "Kỷ",
    ];
    const CHI: [&str; 12] = [
        "Thân", "Dậu", "Tuất", "Hợi", "Tý", "Sửu", "Dần", "Mão", "Thìn", "Tỵ", "Ngọ", "Mùi",
    ];
    let can = CAN[usize::try_from(lunar_year.rem_euclid(10)).unwrap_or(0)];
    let chi = CHI[usize::try_from(lunar_year.rem_euclid(12)).unwrap_or(0)];
    format!("{can} {chi}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lunar(y: i32, m: u32, d: u32) -> LunarDate {
        solar_to_lunar(NaiveDate::from_ymd_opt(y, m, d).expect("valid date"))
    }

    #[test]
    fn tet_dates_convert_to_first_of_first_month() {
        // Tết Nguyên Đán: 2024-02-10, 2025-01-29, 2026-02-17.
        assert_eq!(
            lunar(2024, 2, 10),
            LunarDate {
                day: 1,
                month: 1,
                year: 2024,
                leap: false
            }
        );
        assert_eq!(
            lunar(2025, 1, 29),
            LunarDate {
                day: 1,
                month: 1,
                year: 2025,
                leap: false
            }
        );
        assert_eq!(
            lunar(2026, 2, 17),
            LunarDate {
                day: 1,
                month: 1,
                year: 2026,
                leap: false
            }
        );
    }

    #[test]
    fn mid_autumn_and_leap_month() {
        // Tết Trung Thu 2025: 2025-10-06 = 15/8 âm lịch.
        assert_eq!(
            lunar(2025, 10, 6),
            LunarDate {
                day: 15,
                month: 8,
                year: 2025,
                leap: false
            }
        );
        // 2025 has a leap 6th month; 2025-07-25 = 1/6 nhuận.
        assert_eq!(
            lunar(2025, 7, 25),
            LunarDate {
                day: 1,
                month: 6,
                year: 2025,
                leap: true
            }
        );
    }

    #[test]
    fn can_chi_names() {
        assert_eq!(can_chi_year(2026), "Bính Ngọ");
        assert_eq!(can_chi_year(2025), "Ất Tỵ");
        assert_eq!(can_chi_year(2024), "Giáp Thìn");
    }
}
