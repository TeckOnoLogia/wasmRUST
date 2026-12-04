
#[derive(Debug)]
struct P {
    x: i32,
    name: String,
    b: bool,
}

#[derive(Debug)]
enum E {
    A,
    B(i32, String),
    C { f: i32, s: String },
}

#[derive(Debug)]
enum Outer {
    U,
    V(E),
}

#[derive(Debug)]
struct Q {
    e: E,
    n: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let p: P = P { x: n, name: "hi".to_string(), b: true };
    let sp: String = format!("{:#?}", p);
    if sp == "P {\n    x: 5,\n    name: \"hi\",\n    b: true,\n}" { r = r + bit; } bit = bit * 2;
    let e: E = E::B(n, "z".to_string());
    let se: String = format!("{:#?}", e);
    if se == "B(\n    5,\n    \"z\",\n)" { r = r + bit; } bit = bit * 2;
    let e2: E = E::C { f: 7, s: "w".to_string() };
    let se2: String = format!("{:#?}", e2);
    if se2 == "C {\n    f: 7,\n    s: \"w\",\n}" { r = r + bit; } bit = bit * 2;
    let e3: E = E::A;
    let se3: String = format!("{:#?}", e3);
    if se3 == "A" { r = r + bit; } bit = bit * 2;
    let q: Q = Q { e: E::C { f: 7, s: "w".to_string() }, n: 9 };
    let sq: String = format!("{:#?}", q);
    if sq == "Q {\n    e: C {\n        f: 7,\n        s: \"w\",\n    },\n    n: 9,\n}" { r = r + bit; } bit = bit * 2;
    let o: Outer = Outer::V(E::B(1, "q".to_string()));
    let so: String = format!("{:#?}", o);
    if so == "V(\n    B(\n        1,\n        \"q\",\n    ),\n)" { r = r + bit; } bit = bit * 2;
    let si: String = format!("{:#?}", 5);
    if si == "5" { r = r + bit; } bit = bit * 2;
    let ss: String = format!("{:#?}", "a\"b");
    if ss == "\"a\\\"b\"" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
