//! Conversions between Excel date serial numbers and `chrono` date/times.
//!
//! Excel stores dates as a floating point serial number: the integer part is a
//! day count, the fractional part is a fraction of a day. Two epochs exist:
//!
//! * **1900 system** (Windows default): serial `1` == 1900-01-01. Excel
//!   incorrectly treats 1900 as a leap year (the "Lotus 1-2-3 bug"), so serial
//!   `60` maps to the non-existent 1900-02-29. For serials `>= 61` the day count
//!   is effectively offset from `1899-12-30`.
//! * **1904 system** (legacy Mac): serial `0` == 1904-01-01.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike};

/// Which date epoch a workbook uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateSystem {
    /// 1900-based (Windows). Includes the fictional 1900-02-29 leap day.
    Date1900,
    /// 1904-based (legacy Macintosh).
    Date1904,
}

impl Default for DateSystem {
    fn default() -> Self {
        DateSystem::Date1900
    }
}

/// Days between the 1900 and 1904 epochs.
const EPOCH_DIFF_1904: f64 = 1462.0;

impl DateSystem {
    /// Convert a serial number to a `NaiveDateTime`. Returns `None` for serials
    /// that cannot be represented (e.g. negative, or the fictional 1900-02-29
    /// which has no real date — callers needing parity should special-case 60).
    pub fn serial_to_datetime(self, serial: f64) -> Option<NaiveDateTime> {
        if !serial.is_finite() || serial < 0.0 {
            return None;
        }
        let (base, mut days) = match self {
            // Base 1899-12-30 accounts for the phantom leap day for serial >= 61.
            DateSystem::Date1900 => (NaiveDate::from_ymd_opt(1899, 12, 30)?, serial),
            DateSystem::Date1904 => (NaiveDate::from_ymd_opt(1904, 1, 1)?, serial),
        };
        if self == DateSystem::Date1900 {
            // Serials 1..=59 are off by one because Excel includes 1900-02-29.
            if serial < 60.0 {
                days += 1.0;
            }
        }
        let whole = days.trunc() as i64;
        let frac = days.fract();
        let date = base.checked_add_signed(Duration::days(whole))?;
        let secs = (frac * 86400.0).round() as i64;
        let time = NaiveTime::from_num_seconds_from_midnight_opt((secs % 86400) as u32, 0)?;
        let mut dt = NaiveDateTime::new(date, time);
        if secs >= 86400 {
            dt += Duration::days(1);
        }
        Some(dt)
    }

    /// Convert a `NaiveDateTime` to an Excel serial number.
    pub fn datetime_to_serial(self, dt: NaiveDateTime) -> f64 {
        let date = dt.date();
        let time = dt.time();
        let frac = (time.num_seconds_from_midnight() as f64) / 86400.0;
        let day_serial = self.date_to_serial(date);
        day_serial as f64 + frac
    }

    /// Convert just a date to its integer serial.
    pub fn date_to_serial(self, date: NaiveDate) -> i64 {
        match self {
            DateSystem::Date1900 => {
                let base = NaiveDate::from_ymd_opt(1899, 12, 30).unwrap();
                let mut serial = (date - base).num_days();
                // Excel's phantom 1900-02-29 shifts everything from 1900-03-01 on.
                if date < NaiveDate::from_ymd_opt(1900, 3, 1).unwrap() {
                    serial -= 1;
                }
                serial
            }
            DateSystem::Date1904 => {
                let base = NaiveDate::from_ymd_opt(1904, 1, 1).unwrap();
                (date - base).num_days()
            }
        }
    }

    /// Translate a serial between this system and the other (used on XLS/XLSX
    /// round-trip when the date system changes).
    pub fn convert_serial_to(self, serial: f64, other: DateSystem) -> f64 {
        match (self, other) {
            (DateSystem::Date1900, DateSystem::Date1904) => serial - EPOCH_DIFF_1904,
            (DateSystem::Date1904, DateSystem::Date1900) => serial + EPOCH_DIFF_1904,
            _ => serial,
        }
    }
}

/// Build a serial from y/m/d, used by the DATE() worksheet function.
pub fn ymd_to_serial(system: DateSystem, year: i32, month: u32, day: u32) -> Option<f64> {
    let date = NaiveDate::from_ymd_opt(year, month, day)?;
    Some(system.date_to_serial(date) as f64)
}

/// Extract the time-of-day fraction's H/M/S, used by HOUR/MINUTE/SECOND.
pub fn serial_time_parts(serial: f64) -> (u32, u32, u32) {
    let frac = serial.fract().abs();
    let total = (frac * 86400.0).round() as u32 % 86400;
    (total / 3600, (total % 3600) / 60, total % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_1900_dates() {
        let s = DateSystem::Date1900;
        // 1900-01-01 is serial 1.
        assert_eq!(
            s.date_to_serial(NaiveDate::from_ymd_opt(1900, 1, 1).unwrap()),
            1
        );
        // 1900-03-01 is serial 61 (phantom 02-29 took serial 60).
        assert_eq!(
            s.date_to_serial(NaiveDate::from_ymd_opt(1900, 3, 1).unwrap()),
            61
        );
        // 2008-12-31 is the classic serial 39813.
        assert_eq!(
            s.date_to_serial(NaiveDate::from_ymd_opt(2008, 12, 31).unwrap()),
            39813
        );
    }

    #[test]
    fn roundtrip_1900() {
        let s = DateSystem::Date1900;
        let dt = s.serial_to_datetime(39813.5).unwrap();
        assert_eq!(dt.date(), NaiveDate::from_ymd_opt(2008, 12, 31).unwrap());
        assert_eq!(dt.time().hour(), 12);
        assert_eq!(s.datetime_to_serial(dt), 39813.5);
    }

    #[test]
    fn epoch_1904() {
        let s = DateSystem::Date1904;
        assert_eq!(
            s.date_to_serial(NaiveDate::from_ymd_opt(1904, 1, 1).unwrap()),
            0
        );
        // Same calendar date is 1462 less in 1904 system.
        let d = NaiveDate::from_ymd_opt(2008, 12, 31).unwrap();
        assert_eq!(
            DateSystem::Date1900.date_to_serial(d) - s.date_to_serial(d),
            1462
        );
    }

    #[test]
    fn convert_between() {
        assert_eq!(
            DateSystem::Date1900.convert_serial_to(1462.0, DateSystem::Date1904),
            0.0
        );
    }
}
