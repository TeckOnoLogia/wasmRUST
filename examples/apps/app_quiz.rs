// T2-App: Quiz mit Fragen, Themen, Punktesystem, Antworten und Auswertung.
// BTreeMap sammelt Punkte/Fehler pro Thema; die Checksumme enthaelt Ranking
// und Textlaengen.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Question {
    id: i32,
    topic: String,
    correct: i32,
    points: i32,
}

#[derive(Clone)]
struct Answer {
    qid: i32,
    choice: i32,
}

fn make_question(id: i32, topic: &str, correct: i32, points: i32) -> Question {
    Question {
        id: id,
        topic: topic.to_string(),
        correct: correct,
        points: points,
    }
}

fn build_questions(n: i32) -> Vec<Question> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut out: Vec<Question> = Vec::new();
    let q0: Question = make_question(0, "rust", (base + 0) % 4, 10);
    out.push(q0);
    let q1: Question = make_question(1, "wasm", (base + 1) % 4, 15);
    out.push(q1);
    let q2: Question = make_question(2, "rust", (base + 2) % 4, 12);
    out.push(q2);
    let q3: Question = make_question(3, "data", (base + 3) % 4, 8);
    out.push(q3);
    let q4: Question = make_question(4, "wasm", (base + 1) % 4, 20);
    out.push(q4);
    if base % 2 == 1 {
        let q5: Question = make_question(5, "data", (base + 2) % 4, 5);
        out.push(q5);
    }
    out
}

fn build_answers(n: i32, questions: &Vec<Question>) -> Vec<Answer> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut out: Vec<Answer> = Vec::new();
    let mut i: i32 = 0;
    while i < questions.len() as i32 {
        let q: Question = questions[i as usize].clone();
        let choice: i32 = if (i + base) % 5 == 4 { -1 } else { (i * 3 + base) % 4 };
        out.push(Answer { qid: q.id, choice: choice });
        i += 1;
    }
    out
}

fn add_score(map: &mut BTreeMap<String, i32>, key: &String, add: i32) {
    let mut old: i32 = 0;
    let mut found: bool = false;
    for (k, v) in &*map {
        if k.as_str() == key.as_str() {
            old = *v;
            found = true;
        }
    }
    if found {
        map.insert(key.clone(), old + add);
    } else {
        map.insert(key.clone(), add);
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let questions: Vec<Question> = build_questions(n);
    let answers: Vec<Answer> = build_answers(n, &questions);
    let mut scores: BTreeMap<String, i32> = BTreeMap::new();
    let mut errors: BTreeMap<String, i32> = BTreeMap::new();
    let mut correct: i32 = 0;
    let mut wrong: i32 = 0;
    let mut skipped: i32 = 0;
    let mut points: i32 = 0;
    let mut topic_chars: i32 = 0;
    let mut i: i32 = 0;
    while i < questions.len() as i32 {
        let q: Question = questions[i as usize].clone();
        let a: Answer = answers[i as usize].clone();
        let topic: String = q.topic.clone();
        topic_chars += topic.len() as i32;
        if a.choice < 0 {
            skipped += 1;
            add_score(&mut errors, &topic, 1);
        } else if a.choice == q.correct {
            correct += 1;
            points += q.points;
            add_score(&mut scores, &topic, q.points);
        } else {
            wrong += 1;
            add_score(&mut errors, &topic, 1);
        }
        i += 1;
    }
    let mut max_score: i32 = 0;
    let mut max_topic_len: i32 = 0;
    let mut sum_scores: i32 = 0;
    for (k, v) in &scores {
        sum_scores += *v;
        if *v > max_score {
            max_score = *v;
            max_topic_len = k.len() as i32;
        }
    }
    let mut error_sum: i32 = 0;
    let mut error_len: i32 = 0;
    for (k, v) in &errors {
        error_sum += *v;
        error_len += k.len() as i32 * *v;
    }
    questions.len() as i32 * 1000000
        + correct * 100000
        + wrong * 50000
        + skipped * 25000
        + points * 100
        + sum_scores * 37
        + max_score * 23
        + max_topic_len * 11
        + topic_chars * 7
        + error_sum * 5
        + error_len * 3
        + scores.len() as i32 * 13
        + n
}

#[no_mangle]
pub extern "C" fn test_quiz() -> i32 {
    if run(5) == 6378818 { 0 } else { 1 }
}
