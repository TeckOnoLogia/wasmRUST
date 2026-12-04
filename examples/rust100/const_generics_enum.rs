enum Buf<const N: usize> {
    Empty,
    Data([i32; N]),
}

impl Buf<4> {
    fn tag(&self) -> i32 {
        4
    }
}

impl Buf<8> {
    fn tag(&self) -> i32 {
        8
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 4] = [n, 1, 2, 3];
    let b: Buf<4> = Buf::Data(a);
    let c: [i32; 8] = [n, 1, 2, 3, 4, 5, 6, 7];
    let d: Buf<8> = Buf::Data(c);
    let mut r: i32 = 0;
    match b {
        Buf::Empty => { r = 0; }
        Buf::Data(v) => { r = r + v[0] + v[1] + v[2] + v[3]; }
    }
    match d {
        Buf::Empty => { r = r + 100; }
        Buf::Data(w) => { r = r + w[0] + w[1] + w[2] + w[3] + w[4] + w[5] + w[6] + w[7]; }
    }
    r + b.tag() * 1000 + d.tag() * 100000
}
