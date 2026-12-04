// T2-App: Dokumentensuche mit Tokenisierung, invertiertem Index,
// Prefix-/Substring-Score, Ranking und Trefferstatistik.
fn make_docs(base: i32) -> Vec<String> {
    let mut docs: Vec<String> = Vec::new();
    docs.push(String::from("rust compiler wasm memory safety"));
    docs.push(String::from("wasm runtime memory model and sandbox"));
    docs.push(String::from("compiler parser typecheck and optimizer"));
    docs.push(String::from("search index token score ranking"));
    docs.push(String::from("rust search query tokenizer and index"));
    docs.push(String::from("graph metrics distance and components"));
    if base % 2 == 0 {
        docs.push(String::from("rust memory search cache and tokens"));
    }
    if base % 3 == 0 {
        docs.push(String::from("pipeline event stream filter and score"));
    }
    docs
}

fn make_query(kind: i32) -> String {
    if kind == 0 {
        String::from("rust")
    } else if kind == 1 {
        String::from("memory")
    } else if kind == 2 {
        String::from("search")
    } else {
        String::from("graph")
    }
}

fn term_index(terms: &Vec<String>, term: &String) -> i32 {
    let mut i: i32 = 0;
    while i < terms.len() as i32 {
        if terms[i as usize].as_str() == term.as_str() {
            return i;
        }
        i += 1;
    }
    -1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let docs: Vec<String> = make_docs(base);
    let query: String = make_query(base % 4);
    let qlen: i32 = query.len() as i32;
    let mut terms: Vec<String> = Vec::new();
    let mut df: Vec<i32> = Vec::new();
    let mut total_tokens: i32 = 0;
    let mut doc_chars: i32 = 0;
    let mut i: i32 = 0;
    while i < docs.len() as i32 {
        let doc: String = docs[i as usize].clone();
        doc_chars += doc.len() as i32;
        let lower: String = doc.to_lowercase();
        for w in lower.split_whitespace() {
            total_tokens += 1;
            let t: String = format!("{}", w);
            let idx: i32 = term_index(&terms, &t);
            if idx < 0 {
                terms.push(t);
                df.push(1);
            } else {
                df[idx as usize] += 1;
            }
        }
        i += 1;
    }
    let mut best_score: i32 = 0;
    let mut best_doc: i32 = -1;
    let mut matches: i32 = 0;
    let mut hits: i32 = 0;
    let mut prefix_hits: i32 = 0;
    let mut sparse_terms: i32 = 0;
    i = 0;
    while i < docs.len() as i32 {
        let doc: String = docs[i as usize].clone();
        let lower: String = doc.to_lowercase();
        let mut score: i32 = 0;
        let mut token_hits: i32 = 0;
        for w in lower.split_whitespace() {
            let t: String = format!("{}", w);
            if t.as_str() == query.as_str() {
                score += 4;
                token_hits += 1;
            } else if t.starts_with(query.as_str()) {
                score += 2;
                token_hits += 1;
                prefix_hits += 1;
            }
        }
        if lower.contains(query.as_str()) {
            score += 5;
        }
        hits += token_hits;
        if score > 0 {
            matches += 1;
        }
        if score > best_score {
            best_score = score;
            best_doc = i;
        }
        i += 1;
    }
    let mut k: i32 = 0;
    while k < terms.len() as i32 {
        if df[k as usize] == 1 {
            sparse_terms += 1;
        }
        k += 1;
    }
    let query_df: i32 = term_index(&terms, &query);
    let mut query_postings: i32 = 0;
    if query_df >= 0 {
        query_postings = df[query_df as usize];
    }
    docs.len() as i32 * 1000000
        + matches * 100000
        + best_score * 10000
        + hits * 1000
        + terms.len() as i32 * 100
        + total_tokens * 7
        + sparse_terms * 11
        + prefix_hits * 13
        + query_postings * 17
        + qlen * 19
        + doc_chars * 3
        + (best_doc + 1) * 23
        + base % 7
        + n
}

#[no_mangle]
pub extern "C" fn test_search() -> i32 {
    if run(5) == 6295523 { 0 } else { 1 }
}
