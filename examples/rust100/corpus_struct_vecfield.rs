struct Bucket {
    xs: Vec<i32>,
    name: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: Bucket = Bucket { xs: Vec::new(), name: String::from("b") };
    let mut i: i32 = 0;
    while i < 4 {
        b.xs.push(i * i);
        i = i + 1;
    }
    let mut sum: i32 = 0;
    for x in b.xs.iter() {
        sum = sum + x;
    }
    let mut names: Vec<String> = Vec::new();
    names.push(b.name.clone());
    names.push(format!("{}{}", b.name, 2));
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if sum == 14 { r = r + bit; } bit = bit * 2;
    if b.xs.len() == 4 { r = r + bit; } bit = bit * 2;
    if b.name == "b" { r = r + bit; } bit = bit * 2;
    if names[1] == "b2" { r = r + bit; } bit = bit * 2;
    b.xs.retain(|x| *x % 2 == 0);
    if b.xs.len() == 3 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
