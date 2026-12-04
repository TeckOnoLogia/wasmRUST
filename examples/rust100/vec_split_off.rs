#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut v1: Vec<i32> = Vec::new();
    v1.push(1);
    v1.push(2);
    v1.push(3);
    v1.push(4);
    let b1: Vec<i32> = v1.split_off(2);
    if v1.len() == 2 && b1.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v1[0] == 1 && v1[1] == 2 {
        r += bit;
    }
    bit = bit * 2;
    if b1[0] == 3 && b1[1] == 4 {
        r += bit;
    }
    bit = bit * 2;

    let mut v2: Vec<i32> = Vec::new();
    v2.push(7);
    v2.push(8);
    let b2: Vec<i32> = v2.split_off(0);
    if v2.len() == 0 && b2.len() == 2 && b2[0] == 7 {
        r += bit;
    }
    bit = bit * 2;

    let mut v3: Vec<i32> = Vec::new();
    v3.push(5);
    v3.push(6);
    let b3: Vec<i32> = v3.split_off(2);
    if v3.len() == 2 && b3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut v4: Vec<i32> = Vec::new();
    let b4: Vec<i32> = v4.split_off(0);
    if b4.len() == 0 && v4.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut s1: Vec<String> = Vec::new();
    s1.push(String::from("aa"));
    s1.push(String::from("bb"));
    s1.push(String::from("cc"));
    let sb: Vec<String> = s1.split_off(1);
    let x: String = s1[0].clone();
    let y: String = sb[0].clone();
    let z: String = sb[1].clone();
    if x == "aa" && y == "bb" && z == "cc" {
        r += bit;
    }
    bit = bit * 2;
    if s1.len() == 1 && sb.len() == 2 {
        r += bit;
    }
    bit = bit * 2;

    let mut l1: Vec<i64> = Vec::new();
    l1.push(10);
    l1.push(20);
    l1.push(30);
    let lb: Vec<i64> = l1.split_off(1);
    if l1.len() == 1 && lb.len() == 2 && lb[1] == 30 {
        r += bit;
    }
    bit = bit * 2;

    let mut f1: Vec<f64> = Vec::new();
    f1.push(1.5);
    f1.push(2.5);
    let fb: Vec<f64> = f1.split_off(1);
    if fb[0] == 2.5 && f1[0] == 1.5 {
        r += bit;
    }
    bit = bit * 2;

    let mut v5: Vec<i32> = Vec::new();
    v5.push(1);
    v5.push(2);
    v5.split_off(0);
    if v5.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut v6: Vec<i32> = Vec::new();
    v6.push(1);
    v6.push(2);
    v6.push(3);
    let mut b6: Vec<i32> = v6.split_off(1);
    v6.push(9);
    if v6.len() == 2 && v6[1] == 9 {
        r += bit;
    }
    bit = bit * 2;
    b6.push(5);
    if b6.len() == 3 && b6[2] == 5 {
        r += bit;
    }
    bit = bit * 2;

    let mut v7: Vec<i32> = Vec::new();
    v7.push(1);
    v7.push(2);
    v7.push(3);
    v7.push(4);
    let b7: Vec<i32> = v7.split_off(2);
    let mut sum: i32 = 0;
    let mut i: i32 = 0;
    while i < b7.len() as i32 {
        sum += b7[i as usize];
        i += 1;
    }
    if sum == 7 {
        r += bit;
    }
    bit = bit * 2;

    let mut v8: Vec<i32> = Vec::new();
    v8.push(4);
    v8.push(5);
    v8.push(6);
    let b8: Vec<i32> = v8.split_off(1);
    let mut s2: i32 = 0;
    for q in b8.iter() {
        s2 += q;
    }
    if s2 == 11 {
        r += bit;
    }
    bit = bit * 2;

    let mut v9: Vec<i32> = Vec::new();
    v9.push(1);
    v9.push(2);
    v9.push(3);
    let b9: Vec<i32> = v9.split_off(1);
    v9.push(100);
    v9.push(101);
    v9.push(102);
    if v9.len() == 4 && v9[3] == 102 && b9.len() == 2 {
        r += bit;
    }

    r + n * 0
}
