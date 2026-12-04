fn insertion_sort(v: &mut Vec<i32>) {
    let n: usize = v.len();
    let mut i: usize = 1;
    while i < n {
        let key: i32 = v[i];
        let mut j: usize = i;
        while j > 0 && v[j - 1] > key {
            v[j] = v[j - 1];
            j -= 1;
        }
        v[j] = key;
        i += 1;
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        let x: i32 = ((i * 37 + 11) % 101) - 50;
        v.push(x);
        i += 1;
    }
    insertion_sort(&mut v);
    let mut s: i32 = 0;
    let mut j: usize = 0;
    while j < v.len() {
        s = s * 2 + v[j] % 7;
        j += 1;
    }
    s
}
