#[derive(Debug)]
struct P {
    x: i32,
    name: String,
}

#[derive(Debug)]
struct S {
    v: Vec<i32>,
    o: Option<String>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    if format!("{:?}", v) == "[5, 2]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", v) == "[\n    5,\n    2,\n]" { r = r + bit; } bit = bit * 2;
    let e: Vec<i32> = Vec::new();
    if format!("{:?}", e) == "[]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", e) == "[]" { r = r + bit; } bit = bit * 2;
    let mut vs: Vec<String> = Vec::new();
    vs.push("a".to_string());
    vs.push("b".to_string());
    if format!("{:?}", vs) == "[\"a\", \"b\"]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", vs) == "[\n    \"a\",\n    \"b\",\n]" { r = r + bit; } bit = bit * 2;
    let mut vf: Vec<f64> = Vec::new();
    vf.push(1.5);
    vf.push(-2.0);
    if format!("{:?}", vf) == "[1.5, -2.0]" { r = r + bit; } bit = bit * 2;
    let o: Option<i32> = Some(n);
    if format!("{:?}", o) == "Some(5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", o) == "Some(\n    5,\n)" { r = r + bit; } bit = bit * 2;
    let on: Option<i32> = None;
    if format!("{:?}", on) == "None" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", on) == "None" { r = r + bit; } bit = bit * 2;
    let os: Option<String> = Some("hi".to_string());
    if format!("{:?}", os) == "Some(\"hi\")" { r = r + bit; } bit = bit * 2;
    let s: S = S { v, o: Some("x".to_string()) };
    if format!("{:?}", s) == "S { v: [5, 2], o: Some(\"x\") }" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", s) == "S {\n    v: [\n        5,\n        2,\n    ],\n    o: Some(\n        \"x\",\n    ),\n}" { r = r + bit; } bit = bit * 2;
    let mut ve: Vec<P> = Vec::new();
    ve.push(P { x: 1, name: "a".to_string() });
    if format!("{:?}", ve) == "[P { x: 1, name: \"a\" }]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", ve) == "[\n    P {\n        x: 1,\n        name: \"a\",\n    },\n]" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
