use std::collections::BTreeSet;
use std::collections::HashSet;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut h1: HashSet<String> = HashSet::new();
    h1.insert("x".to_string());
    if let Some(k) = h1.iter().next() {
        if *k == "x" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k2) = h1.iter().last() {
        if *k2 == "x" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k3) = h1.iter().next() {
        if k3.len() == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let h2: HashSet<String> = HashSet::new();
    if let Some(k) = h2.iter().next() {
        if *k == "" {
            r += 1000;
        }
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut b1: BTreeSet<String> = BTreeSet::new();
    b1.insert("b".to_string());
    b1.insert("a".to_string());
    b1.insert("c".to_string());
    if let Some(k) = b1.iter().next() {
        if *k == "a" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k2) = b1.iter().last() {
        if *k2 == "c" {
            r += bit;
        }
    }
    bit = bit * 2;

    b1.remove("a");
    if let Some(k3) = b1.iter().next() {
        if *k3 == "b" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b2: BTreeSet<String> = BTreeSet::new();
    b2.insert("ab".to_string());
    b2.insert("aa".to_string());
    if let Some(k) = b2.iter().next() {
        if *k == "aa" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b3: BTreeSet<String> = BTreeSet::new();
    b3.insert("z".to_string());
    if let Some(k) = b3.iter().next() {
        if *k == "z" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(k2) = b3.iter().last() {
        if *k2 == "z" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b4: BTreeSet<String> = BTreeSet::new();
    b4.insert("10".to_string());
    b4.insert("1".to_string());
    if let Some(k) = b4.iter().next() {
        if *k == "1" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b5: BTreeSet<String> = BTreeSet::new();
    b5.insert("b".to_string());
    b5.insert("a".to_string());
    b5.insert("a".to_string());
    if let Some(k) = b5.iter().next() {
        if *k == "a" && b5.len() == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut h3: HashSet<String> = HashSet::new();
    h3.insert("p".to_string());
    h3.insert("q".to_string());
    h3.insert("s".to_string());
    let mut seen: i32 = 0;
    if let Some(k) = h3.iter().next() {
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
    bit = bit * 2;

    let mut b6: BTreeSet<String> = BTreeSet::new();
    b6.insert("a".to_string());
    b6.insert("A".to_string());
    if let Some(k) = b6.iter().next() {
        if *k == "A" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b7: BTreeSet<String> = BTreeSet::new();
    b7.insert("a".to_string());
    b7.insert("b".to_string());
    b7.remove("b");
    if let Some(k) = b7.iter().last() {
        if *k == "a" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut b8: BTreeSet<String> = BTreeSet::new();
    b8.insert("m".to_string());
    b8.insert("n".to_string());
    if let Some(k) = b8.iter().last() {
        if *k == "n" {
            r += bit;
        }
    }

    r + n * 0
}
