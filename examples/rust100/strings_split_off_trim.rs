fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut s1: String = String::from("abcdef");
    let t1: String = s1.split_off(3);
    if s1 == "abc" && t1 == "def" {
        r += bit;
    }
    bit = bit * 2;
    if s1.len() == 3 && t1.len() == 3 {
        r += bit;
    }
    bit = bit * 2;

    let mut s2: String = String::from("xyz");
    let t2: String = s2.split_off(0);
    if s2 == "" && t2 == "xyz" {
        r += bit;
    }
    bit = bit * 2;

    let mut s3: String = String::from("pq");
    let t3: String = s3.split_off(2);
    if s3 == "pq" && t3 == "" {
        r += bit;
    }
    bit = bit * 2;

    let mut s4: String = String::from("");
    let t4: String = s4.split_off(0);
    if t4 == "" {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("xxabcxx");
    let t5: String = s5.trim_matches('x').to_string();
    if t5 == "abc" {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("abc");
    let t6: String = s6.trim_matches('z').to_string();
    if t6 == "abc" {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("xxxx");
    let t7: String = s7.trim_matches('x').to_string();
    if t7 == "" {
        r += bit;
    }
    bit = bit * 2;

    let s8: String = String::from("--ab--");
    let t8: String = s8.trim_start_matches('-').to_string();
    if t8 == "ab--" {
        r += bit;
    }
    bit = bit * 2;

    let s9: String = String::from("--ab--");
    let t9: String = s9.trim_end_matches('-').to_string();
    if t9 == "--ab" {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = String::from("12ab34");
    let t10: String = s10.trim_matches(|c| c >= '0' && c <= '9').to_string();
    if t10 == "ab" {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("5hi6");
    let t11: String = s11.trim_matches(|c| is_digit(c)).to_string();
    if t11 == "hi" {
        r += bit;
    }
    bit = bit * 2;

    let s12: String = String::from("");
    let t12: String = s12.trim_matches('x').to_string();
    if t12 == "" {
        r += bit;
    }
    bit = bit * 2;

    let mut s13: String = String::from("mmidmm");
    s13.trim_matches('m');
    if s13.len() == 6 {
        r += bit;
    }
    bit = bit * 2;

    let mut s14: String = String::from("abcd");
    s14.split_off(2);
    if s14 == "ab" {
        r += bit;
    }
    bit = bit * 2;

    let mut s15: String = String::from("xabcdx");
    let tt: String = s15.split_off(1);
    let uu: String = tt.trim_matches('x').to_string();
    if uu == "abcd" {
        r += bit;
    }

    r + n * 0
}
