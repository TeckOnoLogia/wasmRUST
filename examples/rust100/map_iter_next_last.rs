use std::collections::BTreeMap;
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut h1: HashMap<String, i32> = HashMap::new();
    h1.insert("a".to_string(), 1);
    if let Some((k, v)) = h1.iter().next() {
        if *k == "a" && *v == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((k2, v2)) = h1.iter().last() {
        if *k2 == "a" && *v2 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut h2: HashMap<String, String> = HashMap::new();
    h2.insert("x".to_string(), String::from("aa"));
    if let Some((k, v)) = h2.iter().next() {
        if *k == "x" && *v == "aa" && v.len() == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let h3: HashMap<String, i32> = HashMap::new();
    if let Some((k, v)) = h3.iter().next() {
        r += 1000;
        if *k == "" && *v == 0 {
            r += 1;
        }
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut b1: BTreeMap<String, i32> = BTreeMap::new();
    b1.insert("b".to_string(), 2);
    b1.insert("a".to_string(), 1);
    b1.insert("c".to_string(), 3);
    if let Some((k, v)) = b1.iter().next() {
        if *k == "a" && *v == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((k2, v2)) = b1.iter().last() {
        if *k2 == "c" && *v2 == 3 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b2: BTreeMap<String, String> = BTreeMap::new();
    b2.insert("c".to_string(), String::from("cc"));
    b2.insert("a".to_string(), String::from("aa"));
    b2.insert("b".to_string(), String::from("bb"));
    if let Some((k, v)) = b2.iter().next() {
        if *k == "a" && *v == "aa" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((k2, v2)) = b2.iter().last() {
        if *k2 == "c" && *v2 == "cc" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b3: BTreeMap<String, i32> = BTreeMap::new();
    b3.insert("z".to_string(), 9);
    if let Some((k, v)) = b3.iter().next() {
        if *k == "z" && *v == 9 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((k2, v2)) = b3.iter().last() {
        if *k2 == "z" && *v2 == 9 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b4: BTreeMap<String, i64> = BTreeMap::new();
    b4.insert("k".to_string(), 9000000000);
    if let Some((k, v)) = b4.iter().next() {
        if *k == "k" && *v == 9000000000 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b5: BTreeMap<String, f64> = BTreeMap::new();
    b5.insert("f".to_string(), 1.5);
    if let Some((k, v)) = b5.iter().next() {
        if *k == "f" && *v == 1.5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut h4: HashMap<String, i32> = HashMap::new();
    h4.insert("a".to_string(), 1);
    h4.insert("b".to_string(), 2);
    h4.insert("c".to_string(), 3);
    let mut seen: i32 = 0;
    if let Some((k, v)) = h4.iter().next() {
        if *k == "a" && *v == 1 {
            seen += 1;
        }
        if *k == "b" && *v == 2 {
            seen += 1;
        }
        if *k == "c" && *v == 3 {
            seen += 1;
        }
    }
    if seen == 1 {
        r += bit;
    }
    bit = bit * 2;

    let mut b6: BTreeMap<String, i32> = BTreeMap::new();
    b6.insert("b".to_string(), 1);
    b6.insert("a".to_string(), 9);
    b6.insert("a".to_string(), 5);
    if let Some((k, v)) = b6.iter().next() {
        if *k == "a" && *v == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b7: BTreeMap<String, i32> = BTreeMap::new();
    b7.insert("a".to_string(), 1);
    b7.insert("b".to_string(), 2);
    b7.insert("c".to_string(), 3);
    b7.remove("a");
    if let Some((k, v)) = b7.iter().next() {
        if *k == "b" && *v == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b8: BTreeMap<String, i32> = BTreeMap::new();
    b8.insert("ab".to_string(), 1);
    b8.insert("aa".to_string(), 2);
    if let Some((k, v)) = b8.iter().next() {
        if *k == "aa" && *v == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b9: BTreeMap<String, i32> = BTreeMap::new();
    b9.insert("m".to_string(), 4);
    b9.insert("n".to_string(), 5);
    if let Some((k, v)) = b9.iter().last() {
        if *k == "n" && *v == 5 {
            r += bit;
        }
    }

    r + n * 0
}
