use std::collections::BTreeMap;
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut h1: HashMap<String, i32> = HashMap::new();
    h1.insert("a".to_string(), 1);
    if let Some(k) = h1.keys().next() {
        if *k == "a" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(v) = h1.values().next() {
        if *v == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k2) = h1.keys().last() {
        if *k2 == "a" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(v2) = h1.values().last() {
        if *v2 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k3) = h1.keys().next() {
        if k3.len() == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let h2: HashMap<String, i32> = HashMap::new();
    if let Some(k) = h2.keys().next() {
        if *k == "" {
            r += 1000;
        }
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut b1: BTreeMap<String, i32> = BTreeMap::new();
    b1.insert("b".to_string(), 2);
    b1.insert("a".to_string(), 1);
    b1.insert("c".to_string(), 3);
    if let Some(k) = b1.keys().next() {
        if *k == "a" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(v) = b1.values().next() {
        if *v == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k2) = b1.keys().last() {
        if *k2 == "c" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(v2) = b1.values().last() {
        if *v2 == 3 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b2: BTreeMap<String, String> = BTreeMap::new();
    b2.insert("b".to_string(), String::from("bb"));
    b2.insert("a".to_string(), String::from("aa"));
    b2.insert("c".to_string(), String::from("cc"));
    if let Some(v) = b2.values().next() {
        if *v == "aa" && v.len() == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(v2) = b2.values().last() {
        if *v2 == "cc" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b3: BTreeMap<String, String> = BTreeMap::new();
    b3.insert("b".to_string(), String::from("bb"));
    b3.insert("a".to_string(), String::from("aa"));
    if let Some(k) = b3.into_keys().next() {
        if k == "a" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b4: BTreeMap<String, String> = BTreeMap::new();
    b4.insert("b".to_string(), String::from("bb"));
    b4.insert("a".to_string(), String::from("aa"));
    if let Some(v) = b4.into_values().last() {
        if v == "bb" {
            r += bit;
        }
    }
    bit = bit * 2;

    b1.remove("a");
    if let Some(k) = b1.keys().next() {
        if *k == "b" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut h3: HashMap<String, i32> = HashMap::new();
    h3.insert("p".to_string(), 1);
    h3.insert("q".to_string(), 2);
    h3.insert("s".to_string(), 3);
    let mut seen: i32 = 0;
    if let Some(k) = h3.keys().next() {
        if *k == "p" {
            seen += 1;
        }
        if *k == "q" {
            seen += 1;
        }
        if *k == "s" {
            seen += 1;
        }
    }
    if seen == 1 {
        r += bit;
    }

    r + n * 0
}
