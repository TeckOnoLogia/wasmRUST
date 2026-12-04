// T2-App: Umfrage-Auswertung mit Likert-Antworten 1..5, Haeufigkeiten,
// Promille-Anteilen, Modus, Polaritaet (NPS) und Label-Laengen.
fn label(i: i32) -> String {
    if i == 0 {
        String::from("sehr schlecht")
    } else if i == 1 {
        String::from("schlecht")
    } else if i == 2 {
        String::from("mittel")
    } else if i == 3 {
        String::from("gut")
    } else {
        String::from("sehr gut")
    }
}

fn make_answers(base: i32) -> Vec<i32> {
    let count: i32 = 30 + base % 50;
    let mut out: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    let mut x: i32 = base * 97 + 13;
    while i < count {
        x = (x * 1103515245 + 12345) % 2147483647;
        if x < 0 {
            x = -x;
        }
        out.push(1 + (x / 65536) % 5);
        i += 1;
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let answers: Vec<i32> = make_answers(base);
    let total: i32 = answers.len() as i32;
    let mut counts: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 5 {
        counts.push(0);
        i += 1;
    }
    let mut sum: i32 = 0;
    let mut promoters: i32 = 0;
    let mut detractors: i32 = 0;
    let mut neutral: i32 = 0;
    i = 0;
    while i < total {
        let a: i32 = answers[i as usize];
        sum += a;
        counts[(a - 1) as usize] += 1;
        if a >= 4 {
            promoters += 1;
        } else if a <= 2 {
            detractors += 1;
        } else {
            neutral += 1;
        }
        i += 1;
    }
    let mean_x100: i32 = sum * 100 / total;
    let mut mode: i32 = 0;
    let mut mode_count: i32 = 0;
    let mut min_count: i32 = total;
    let mut distinct: i32 = 0;
    let mut label_chars: i32 = 0;
    let mut weighted: i32 = 0;
    i = 0;
    while i < 5 {
        let c: i32 = counts[i as usize];
        if c > mode_count {
            mode_count = c;
            mode = i + 1;
        }
        if c < min_count {
            min_count = c;
        }
        if c > 0 {
            distinct += 1;
        }
        let lab: String = label(i);
        label_chars += lab.len() as i32 * c;
        weighted += c * (i + 1) * (5 - i);
        i += 1;
    }
    let spread: i32 = mode_count - min_count;
    let extremes: i32 = counts[0] + counts[4];
    let balance: i32 = counts[0] - counts[4];
    let nps: i32 = promoters - detractors;
    let mut mode_label: String = String::from("keins");
    if mode > 0 {
        mode_label = label(mode - 1);
    }
    let top_share: i32 = mode_count * 1000 / total;
    total * 1000000
        + sum * 10000
        + mean_x100 * 100
        + mode * 53
        + mode_count * 37
        + distinct * 29
        + promoters * 19
        + detractors * 23
        + neutral * 31
        + nps * 41
        + weighted * 7
        + label_chars * 3
        + extremes * 43
        + spread * 47
        + balance * 59
        + top_share * 11
        + mode_label.len() as i32 * 13
        + n
}

#[no_mangle]
pub extern "C" fn test_survey() -> i32 {
    let a: String = label(0);
    if a != "sehr schlecht" {
        return 1;
    }
    if label(4) != "sehr gut" {
        return 2;
    }
    if run(5) == 36015715 {
        0
    } else {
        1
    }
}
