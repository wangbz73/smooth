//! The Chinese lunar calendar, read from a solar date. One entry per year from 1900 to 2100 keeps the
//! length of every month, as the classics have it: the low nibble says which month is doubled, the next
//! twelve bits the length of months one to twelve, and the top bit the length of that doubled month.
//! Every month is 29 or 30 days long, and the year begins at the second new moon after the winter one.

use crate::date::Date;

/// One entry per lunar year, 1900 first. Bit 16: the doubled month is long; bits 12 to 15: months one to
/// twelve are long; the low nibble: which month is doubled, or nothing.
const YEARS: [u32; 201] = [
    0x04bd8, 0x04ae0, 0x0a570, 0x054d5, 0x0d260, 0x0d950, 0x16554, 0x056a0, 0x09ad0, 0x055d2, // 1900–1909
    0x04ae0, 0x0a5b6, 0x0a4d0, 0x0d250, 0x1d255, 0x0b540, 0x0d6a0, 0x0ada2, 0x095b0, 0x14977, // 1910–1919
    0x04970, 0x0a4b0, 0x0b4b5, 0x06a50, 0x06d40, 0x1ab54, 0x02b60, 0x09570, 0x052f2, 0x04970, // 1920–1929
    0x06566, 0x0d4a0, 0x0ea50, 0x06e95, 0x05ad0, 0x02b60, 0x186e3, 0x092e0, 0x1c8d7, 0x0c950, // 1930–1939
    0x0d4a0, 0x1d8a6, 0x0b550, 0x056a0, 0x1a5b4, 0x025d0, 0x092d0, 0x0d2b2, 0x0a950, 0x0b557, // 1940–1949
    0x06ca0, 0x0b550, 0x15355, 0x04da0, 0x0a5b0, 0x14573, 0x052b0, 0x0a9a8, 0x0e950, 0x06aa0, // 1950–1959
    0x0aea6, 0x0ab50, 0x04b60, 0x0aae4, 0x0a570, 0x05260, 0x0f263, 0x0d950, 0x05b57, 0x056a0, // 1960–1969
    0x096d0, 0x04dd5, 0x04ad0, 0x0a4d0, 0x0d4d4, 0x0d250, 0x0d558, 0x0b540, 0x0b6a0, 0x195a6, // 1970–1979
    0x095b0, 0x049b0, 0x0a974, 0x0a4b0, 0x0b27a, 0x06a50, 0x06d40, 0x0af46, 0x0ab60, 0x09570, // 1980–1989
    0x04af5, 0x04970, 0x064b0, 0x074a3, 0x0ea50, 0x06b58, 0x05ac0, 0x0ab60, 0x096d5, 0x092e0, // 1990–1999
    0x0c960, 0x0d954, 0x0d4a0, 0x0da50, 0x07552, 0x056a0, 0x0abb7, 0x025d0, 0x092d0, 0x0cab5, // 2000–2009
    0x0a950, 0x0b4a0, 0x0baa4, 0x0ad50, 0x055d9, 0x04ba0, 0x0a5b0, 0x15176, 0x052b0, 0x0a930, // 2010–2019
    0x07954, 0x06aa0, 0x0ad50, 0x05b52, 0x04b60, 0x0a6e6, 0x0a4e0, 0x0d260, 0x0ea65, 0x0d530, // 2020–2029
    0x05aa0, 0x076a3, 0x096d0, 0x04afb, 0x04ad0, 0x0a4d0, 0x1d0b6, 0x0d250, 0x0d520, 0x0dd45, // 2030–2039
    0x0b5a0, 0x056d0, 0x055b2, 0x049b0, 0x0a577, 0x0a4b0, 0x0aa50, 0x1b255, 0x06d20, 0x0ada0, // 2040–2049
    0x14b63, 0x09370, 0x049f8, 0x04970, 0x064b0, 0x168a6, 0x0ea50, 0x06b20, 0x1a6c4, 0x0aae0, // 2050–2059
    0x092e0, 0x0d2e3, 0x0c960, 0x0d557, 0x0d4a0, 0x0da50, 0x05d55, 0x056a0, 0x0a6d0, 0x055d4, // 2060–2069
    0x052d0, 0x0a9b8, 0x0a950, 0x0b4a0, 0x0b6a6, 0x0ad50, 0x055a0, 0x0aba4, 0x0a5b0, 0x052b0, // 2070–2079
    0x0b273, 0x06930, 0x07337, 0x06aa0, 0x0ad50, 0x14b55, 0x04b60, 0x0a570, 0x054e4, 0x0d160, // 2080–2089
    0x0e968, 0x0d520, 0x0daa0, 0x16aa6, 0x056d0, 0x04ae0, 0x0a9d4, 0x0a4d0, 0x0d150, 0x0f252, // 2090–2099
    0x0d520, // 2100
];

/// A day as the lunar calendar counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lunar {
    pub year: i32,
    /// One to twelve, or the doubled month itself when `leap`.
    pub month: u8,
    /// One to thirty.
    pub day: u8,
    /// Of the doubled month, which follows the ordinary one of the same number.
    pub leap: bool,
}

/// The lunar day of a solar date, counted from the first day of the lunar year 1900, the 31st of January.
/// Past the end of 2100 the table knows nothing.
pub fn of(day: Date) -> Option<Lunar> {
    let mut left = day.days() - Date::new(1900, 1, 31).days();
    if left < 0 {
        return None;
    }
    for year in 1900..=2100 {
        let len = year_len(year);
        if (left as u32) < len {
            return Some(month_of(year, left as u32));
        }
        left -= len as i64;
    }
    None
}

/// Which month of a year is doubled, or nothing.
fn leap_month(year: i32) -> u8 {
    (YEARS[(year - 1900) as usize] & 0xf) as u8
}

/// How long the doubled month is.
fn leap_days(year: i32) -> u32 {
    if leap_month(year) == 0 {
        0
    } else if YEARS[(year - 1900) as usize] & 0x10000 != 0 {
        30
    } else {
        29
    }
}

/// Whether an ordinary month has thirty days.
fn is_long(year: i32, month: u8) -> bool {
    YEARS[(year - 1900) as usize] & (0x10000 >> month) != 0
}

fn month_days(year: i32, month: u8) -> u32 {
    u32::from(is_long(year, month)) + 29
}

/// All the months of a lunar year, doubled one included.
fn year_len(year: i32) -> u32 {
    (29 * 12 + (1..=12u8).filter(|m| is_long(year, *m)).count() + leap_days(year) as usize) as u32
}

/// Walk the months of the year until the days run out in one.
fn month_of(year: i32, mut left: u32) -> Lunar {
    let doubled = leap_month(year);
    let (mut month, mut leap) = (1u8, false);
    loop {
        let len = if leap { leap_days(year) } else { month_days(year, month) };
        if left < len {
            return Lunar { year, month, day: left as u8 + 1, leap };
        }
        left -= len;
        if !leap && month == doubled {
            leap = true;
        } else {
            (month, leap) = (month + 1, false);
        }
    }
}

const MONTHS: [&str; 12] = ["正", "二", "三", "四", "五", "六", "七", "八", "九", "十", "冬", "腊"];
const DAYS: [&str; 30] = [
    "初一", "初二", "初三", "初四", "初五", "初六", "初七", "初八", "初九", "初十", "十一", "十二", "十三", "十四", "十五", "十六", "十七", "十八", "十九", "二十", "廿一", "廿二", "廿三", "廿四",
    "廿五", "廿六", "廿七", "廿八", "廿九", "三十",
];

impl Lunar {
    /// As it is said, `冬月廿一`; a doubled month goes by `闰`.
    pub fn name(&self) -> String {
        format!("{}{}月{}", if self.leap { "闰" } else { "" }, MONTHS[(self.month.clamp(1, 12) - 1) as usize], DAYS[(self.day.clamp(1, 30) - 1) as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lunar(y: i32, m: u8, d: u8) -> String {
        of(Date::new(y, m, d)).unwrap().name()
    }

    #[test]
    fn known_days_of_2026() {
        // The new year of 2026, and the festivals of that year, as published.
        assert_eq!(lunar(2026, 2, 17), "正月初一");
        assert_eq!(lunar(2026, 6, 19), "五月初五");
        assert_eq!(lunar(2026, 9, 25), "八月十五");
        // The new year of 2027, reached across the whole of 2026.
        assert_eq!(lunar(2027, 2, 6), "正月初一");
        // Backwards over the year line: the first new moon of 2025 belongs to the year before.
        assert_eq!(lunar(2025, 1, 29), "正月初一");
    }

    #[test]
    fn around_the_end_of_2026() {
        assert_eq!(lunar(2026, 12, 29), "冬月廿一");
        assert_eq!(lunar(2026, 12, 31), "冬月廿三");
        assert_eq!(lunar(2027, 1, 1), "冬月廿四");
        assert_eq!(lunar(2026, 1, 1), "冬月十三");
    }

    #[test]
    fn the_ends_of_the_table() {
        assert_eq!(lunar(1900, 1, 31), "正月初一");
        assert_eq!(of(Date::new(1900, 1, 30)), None);
        assert!(of(Date::new(2100, 12, 31)).is_some());
        assert_eq!(of(Date::new(2101, 6, 1)), None);
    }

    #[test]
    fn years_stay_within_the_lengths_there_are() {
        for year in (1900..=2100).step_by(7) {
            assert!((353..=385).contains(&year_len(year)), "{year} has {}", year_len(year));
        }
    }
}
