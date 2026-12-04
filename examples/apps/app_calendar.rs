// T2-App: Kalender-Arithmetik mit Schaltjahren, Monatslaengen, Wochentagen,
// Datums-Addition und Werktagszaehlung. Rein numerisch plus Monatsnamen.
fn is_leap(y: i32) -> bool {
    if y % 400 == 0 {
        return true;
    }
    if y % 100 == 0 {
        return false;
    }
    y % 4 == 0
}

fn days_in_month(y: i32, m: i32) -> i32 {
    if m == 2 {
        if is_leap(y) {
            29
        } else {
            28
        }
    } else if m == 4 || m == 6 || m == 9 || m == 11 {
        30
    } else {
        31
    }
}

fn month_name(m: i32) -> String {
    if m == 1 {
        String::from("Jan")
    } else if m == 2 {
        String::from("Feb")
    } else if m == 3 {
        String::from("Mar")
    } else if m == 4 {
        String::from("Apr")
    } else if m == 5 {
        String::from("May")
    } else if m == 6 {
        String::from("Jun")
    } else if m == 7 {
        String::from("Jul")
    } else if m == 8 {
        String::from("Aug")
    } else if m == 9 {
        String::from("Sep")
    } else if m == 10 {
        String::from("Oct")
    } else if m == 11 {
        String::from("Nov")
    } else if m == 12 {
        String::from("Dec")
    } else {
        String::from("?")
    }
}

// Sakamoto: 0 = Sonntag, 1 = Montag, ... 6 = Samstag.
fn day_of_week(y: i32, m: i32, d: i32) -> i32 {
    let mut yy: i32 = y;
    if m < 3 {
        yy -= 1;
    }
    let mut offsets: Vec<i32> = Vec::new();
    offsets.push(0);
    offsets.push(3);
    offsets.push(2);
    offsets.push(5);
    offsets.push(0);
    offsets.push(3);
    offsets.push(5);
    offsets.push(1);
    offsets.push(4);
    offsets.push(6);
    offsets.push(2);
    offsets.push(4);
    let idx: i32 = m - 1;
    (yy + yy / 4 - yy / 100 + yy / 400 + offsets[idx as usize] + d) % 7
}

fn day_of_year(y: i32, m: i32, d: i32) -> i32 {
    let mut sum: i32 = 0;
    let mut i: i32 = 1;
    while i < m {
        sum += days_in_month(y, i);
        i += 1;
    }
    sum + d
}

fn count_weekdays(y: i32, m: i32) -> i32 {
    let dim: i32 = days_in_month(y, m);
    let mut count: i32 = 0;
    let mut d: i32 = 1;
    while d <= dim {
        let dow: i32 = day_of_week(y, m, d);
        if dow >= 1 && dow <= 5 {
            count += 1;
        }
        d += 1;
    }
    count
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let year: i32 = 2021 + base % 8;
    let month: i32 = 1 + base % 12;
    let day0: i32 = 1 + base % 28;
    let delta: i32 = base % 45;
    let dim: i32 = days_in_month(year, month);
    let dow: i32 = day_of_week(year, month, day0);
    let weekdays: i32 = count_weekdays(year, month);
    let weekend: i32 = dim - weekdays;
    let doy: i32 = day_of_year(year, month, day0);
    let leap: i32 = if is_leap(year) { 1 } else { 0 };
    let valid: i32 = if day0 <= dim { 1 } else { 0 };
    let mut yy: i32 = year;
    let mut mm: i32 = month;
    let mut dd: i32 = day0;
    let mut step: i32 = 0;
    while step < delta {
        dd += 1;
        if dd > days_in_month(yy, mm) {
            dd = 1;
            mm += 1;
            if mm > 12 {
                mm = 1;
                yy += 1;
            }
        }
        step += 1;
    }
    let name: String = month_name(month);
    let name_len: i32 = name.len() as i32;
    (year % 100) * 1000000
        + month * 100000
        + day0 * 10000
        + dow * 1000
        + dim * 100
        + delta * 7
        + weekdays * 13
        + weekend * 17
        + leap * 19
        + name_len * 23
        + doy * 3
        + (yy % 100) * 29
        + mm * 31
        + dd * 37
        + valid * 41
        + n
}

#[no_mangle]
pub extern "C" fn test_calendar() -> i32 {
    if day_of_week(2021, 1, 1) != 5 {
        return 1;
    }
    if day_of_week(2024, 2, 29) != 4 {
        return 2;
    }
    if is_leap(1900) {
        return 3;
    }
    if !is_leap(2000) {
        return 4;
    }
    if run(5) == 26671390 { 0 } else { 1 }
}
