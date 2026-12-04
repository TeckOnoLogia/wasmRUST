// T2-App: Notenbuch mit Schuelern/Faechern, Punktsummen, Buchstaben-Noten,
// Bestehensquote und Fach-Ranking. Die Aggregation laeuft ueber
// BTreeMap-Entry-Ketten; die Fach-Auswertung liest die Zaehler per get zurueck.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Grade {
    student: String,
    subject: String,
    points: i32,
}

fn subject_name(id: i32) -> String {
    if id == 0 {
        String::from("math")
    } else if id == 1 {
        String::from("art")
    } else if id == 2 {
        String::from("cs")
    } else {
        String::from("bio")
    }
}

fn letter(points: i32) -> String {
    if points >= 90 {
        String::from("A")
    } else if points >= 80 {
        String::from("B")
    } else if points >= 70 {
        String::from("C")
    } else if points >= 60 {
        String::from("D")
    } else {
        String::from("F")
    }
}

fn make_grades(base: i32) -> Vec<Grade> {
    let count: i32 = 12 + base % 8;
    let mut out: Vec<Grade> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let student: String = format!("s{}", (i * 5 + base) % 8);
        let subject: String = subject_name((i * 3 + base) % 4);
        let points: i32 = (i * 23 + base * 11) % 101;
        out.push(Grade {
            student: student,
            subject: subject,
            points: points,
        });
        i += 1;
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let grades: Vec<Grade> = make_grades(base);
    let mut subject_sum: BTreeMap<String, i32> = BTreeMap::new();
    let mut subject_count: BTreeMap<String, i32> = BTreeMap::new();
    let mut student_sum: BTreeMap<String, i32> = BTreeMap::new();
    let mut student_count: BTreeMap<String, i32> = BTreeMap::new();
    let mut letters: BTreeMap<String, i32> = BTreeMap::new();
    let mut total: i32 = 0;
    let mut max_points: i32 = 0;
    let mut min_points: i32 = 101;
    let mut pass: i32 = 0;
    let mut fail: i32 = 0;
    let mut report: String = String::new();
    let mut i: i32 = 0;
    while i < grades.len() as i32 {
        let g: Grade = grades[i as usize].clone();
        let subj: String = g.subject.clone();
        let stud: String = g.student.clone();
        subject_sum.entry(subj.clone()).and_modify(|v| { *v += g.points; }).or_insert(g.points);
        subject_count.entry(subj.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        student_sum.entry(stud.clone()).and_modify(|v| { *v += g.points; }).or_insert(g.points);
        student_count.entry(stud.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        let l: String = letter(g.points);
        letters.entry(l.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        total += g.points;
        if g.points > max_points {
            max_points = g.points;
        }
        if g.points < min_points {
            min_points = g.points;
        }
        if g.points >= 60 {
            pass += 1;
        } else {
            fail += 1;
        }
        i += 1;
    }
    let count: i32 = grades.len() as i32;
    let avg: i32 = total / count;
    let pass_permille: i32 = pass * 1000 / count;
    let mut subject_chars: i32 = 0;
    let mut subject_avg_sum: i32 = 0;
    let mut best_avg: i32 = -1;
    let mut best_len: i32 = 0;
    let mut best_bucket: i32 = 0;
    for (k, v) in &subject_sum {
        let mut cnt: i32 = 1;
        if let Some(c) = subject_count.get(k) {
            cnt = *c;
        }
        let s_avg: i32 = *v / cnt;
        subject_chars += k.len() as i32 * cnt;
        subject_avg_sum += s_avg;
        if s_avg > best_avg {
            best_avg = s_avg;
            best_len = k.len() as i32;
            best_bucket = cnt;
        }
        report.push_str(k.as_str());
        report.push('=');
        report.push_str(format!("{}", s_avg).as_str());
        report.push(';');
    }
    let mut letter_score: i32 = 0;
    let mut letter_count: i32 = 0;
    for (k, v) in &letters {
        letter_count += *v;
        if k.as_str() == "A" {
            letter_score += *v * 5;
        } else if k.as_str() == "B" {
            letter_score += *v * 4;
        } else if k.as_str() == "C" {
            letter_score += *v * 3;
        } else if k.as_str() == "D" {
            letter_score += *v * 2;
        } else {
            letter_score += *v;
        }
    }
    let mut student_chars: i32 = 0;
    let mut honors: i32 = 0;
    let mut best_student_avg: i32 = 0;
    for (k, v) in &student_sum {
        let mut cnt: i32 = 1;
        if let Some(c) = student_count.get(k) {
            cnt = *c;
        }
        let s_avg: i32 = *v / cnt;
        student_chars += k.len() as i32 * cnt;
        if s_avg >= 85 {
            honors += 1;
        }
        if s_avg > best_student_avg {
            best_student_avg = s_avg;
        }
    }
    count * 1000000
        + total * 100
        + avg * 37
        + max_points * 29
        + min_points * 23
        + pass * 101
        + fail * 53
        + pass_permille * 19
        + subject_sum.len() as i32 * 17
        + subject_chars * 13
        + subject_avg_sum * 7
        + best_avg * 41
        + best_len * 43
        + best_bucket * 47
        + letter_score * 11
        + letter_count * 3
        + student_sum.len() as i32 * 31
        + student_chars * 5
        + honors * 59
        + best_student_avg * 61
        + report.len() as i32 * 67
        + n
}

#[no_mangle]
pub extern "C" fn test_gradebook() -> i32 {
    let a: String = letter(95);
    if a != "A" {
        return 1;
    }
    let f: String = letter(59);
    if f != "F" {
        return 2;
    }
    let c: String = subject_name(2);
    if c != "cs" {
        return 3;
    }
    if run(5) == 17109616 {
        0
    } else {
        1
    }
}
