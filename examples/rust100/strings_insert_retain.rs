fn keep_nonspace(c: char) -> bool {
    c != ' '
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut s1: String = String::from("abcd");
    s1.insert_str(2, "XY");
    if s1 == "abXYcd" {
        r += bit;
    }
    bit = bit * 2;
    if s1.len() == 6 {
        r += bit;
    }
    bit = bit * 2;

    let mut s2: String = String::from("abc");
    s2.insert_str(0, "Z");
    if s2 == "Zabc" {
        r += bit;
    }
    bit = bit * 2;

    let mut s3: String = String::from("abc");
    s3.insert_str(s3.len(), "Q");
    if s3 == "abcQ" {
        r += bit;
    }
    bit = bit * 2;

    let t: String = String::from("MN");
    let mut s4: String = String::from("ab");
    s4.insert_str(1, &t);
    if s4 == "aMNb" {
        r += bit;
    }
    bit = bit * 2;

    let mut s5: String = String::from("ab");
    s5.insert_str(1, "");
    if s5 == "ab" {
        r += bit;
    }
    bit = bit * 2;

    let mut q1: String = String::from("hello world");
    q1.retain(|c| c != 'l');
    if q1 == "heo word" {
        r += bit;
    }
    bit = bit * 2;
    if q1.len() == 8 {
        r += bit;
    }
    bit = bit * 2;

    let mut q2: String = String::from("hello");
    q2.retain(|c| c != 'z');
    if q2 == "hello" {
        r += bit;
    }
    bit = bit * 2;

    let mut q3: String = String::from("hello");
    q3.retain(|c| c == 'x');
    if q3 == "" {
        r += bit;
    }
    bit = bit * 2;

    let mut q4: String = String::from("");
    q4.retain(|c| c != 'a');
    if q4 == "" {
        r += bit;
    }
    bit = bit * 2;

    let k: char = 'l';
    let mut q5: String = String::from("hello world");
    q5.retain(|c| c < k);
    if q5 == "he d" {
        r += bit;
    }
    bit = bit * 2;

    let mut q6: String = String::from("a b c");
    q6.retain(|c| keep_nonspace(c));
    if q6 == "abc" {
        r += bit;
    }
    bit = bit * 2;

    let mut q7: String = String::from("aaaa");
    q7.retain(|c| c != 'a');
    if q7 == "" {
        r += bit;
    }

    r + n * 0
}
