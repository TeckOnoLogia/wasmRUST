fn reduce(st: &mut Vec<i32>, add: bool) -> i32 {
    let n: usize = st.len();
    if n < 2 {
        return 0;
    }
    let b: i32 = st[n - 1];
    let a: i32 = st[n - 2];
    st.truncate(n - 2);
    if add {
        st.push(a + b);
        a + b
    } else {
        st.push(a - b);
        a - b
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut st: Vec<i32> = Vec::new();
    let mut i: i32 = 1;
    while i <= n {
        st.push(i * 3);
        if i % 2 == 0 {
            reduce(&mut st, true);
        }
        if i % 3 == 0 {
            reduce(&mut st, false);
        }
        i += 1;
    }
    let mut s: i32 = 0;
    let mut j: usize = 0;
    while j < st.len() {
        s += st[j];
        j += 1;
    }
    s
}
