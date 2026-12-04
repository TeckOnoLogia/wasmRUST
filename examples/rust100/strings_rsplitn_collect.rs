#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a,b,c");
    let v1: Vec<&str> = s1.rsplitn(2, ",").collect();
    if v1.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v1[0] == "c" && v1[1] == "a,b" {
        r += bit;
    }
    bit = bit * 2;

    let v2: Vec<&str> = s1.rsplitn(10, ",").collect();
    if v2.len() == 3 && v2[0] == "c" && v2[1] == "b" && v2[2] == "a" {
        r += bit;
    }
    bit = bit * 2;

    let v3: Vec<&str> = s1.rsplitn(0, ",").collect();
    if v3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let v4: Vec<&str> = s1.rsplitn(1, ",").collect();
    if v4.len() == 1 && v4[0] == "a,b,c" {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("a,b,");
    let v5: Vec<&str> = s2.rsplitn(5, ",").collect();
    if v5.len() == 3 && v5[0] == "" && v5[1] == "b" && v5[2] == "a" {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("");
    let v6: Vec<&str> = e.rsplitn(3, ",").collect();
    if v6.len() == 1 && v6[0] == "" {
        r += bit;
    }
    bit = bit * 2;

    let x: String = String::from("none");
    let v7: Vec<&str> = x.rsplitn(4, ";").collect();
    if v7.len() == 1 && v7[0] == "none" {
        r += bit;
    }
    bit = bit * 2;

    let s3: String = String::from("x::y::z");
    let v8: Vec<&str> = s3.rsplitn(2, "::").collect();
    if v8.len() == 2 && v8[0] == "z" && v8[1] == "x::y" {
        r += bit;
    }
    bit = bit * 2;

    let sep: String = String::from("::");
    let v9: Vec<&str> = s3.rsplitn(5, &sep).collect();
    if v9.len() == 3 && v9[0] == "z" && v9[1] == "y" && v9[2] == "x" {
        r += bit;
    }
    bit = bit * 2;

    let s4: String = String::from(",a");
    let v10: Vec<&str> = s4.rsplitn(5, ",").collect();
    if v10.len() == 2 && v10[0] == "a" && v10[1] == "" {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("aXbXc");
    let v11: Vec<&str> = s5.rsplitn(3, "X").collect();
    if v11.len() == 3 && v11[0] == "c" && v11[1] == "b" && v11[2] == "a" {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("a,b,c,d");
    let v12: Vec<&str> = s6.rsplitn(2, ",").collect();
    if v12.len() == 2 && v12[0] == "d" && v12[1] == "a,b,c" {
        r += bit;
    }
    bit = bit * 2;

    let mut sum: i32 = 0;
    let mut i: i32 = 0;
    while i < v2.len() as i32 {
        let w: &str = v2[i as usize];
        sum += w.len() as i32;
        i += 1;
    }
    if sum == 3 {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("one two");
    let v13: Vec<&str> = s7.rsplitn(2, " ").collect();
    if v13.len() == 2 && v13[0] == "two" && v13[1] == "one" {
        r += bit;
    }
    bit = bit * 2;

    let v14: Vec<&str> = s7.rsplitn(1, " ").collect();
    if v14.len() == 1 && v14[0] == "one two" {
        r += bit;
    }

    r + n * 0
}
