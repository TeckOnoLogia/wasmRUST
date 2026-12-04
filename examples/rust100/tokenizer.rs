fn count_words(bytes: &Vec<u8>) -> i32 {
    let mut words: i32 = 0;
    let mut in_word: bool = false;
    let mut i: usize = 0;
    while i < bytes.len() {
        let c: i32 = bytes[i] as i32;
        if c == 32 {
            in_word = false;
        } else if !in_word {
            words += 1;
            in_word = true;
        }
        i += 1;
    }
    words
}

fn checksum(bytes: &Vec<u8>) -> i32 {
    let mut h: i32 = 0;
    let mut i: usize = 0;
    while i < bytes.len() {
        h = (h * 31 + bytes[i] as i32) % 1000003;
        i += 1;
    }
    h
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut bytes: Vec<u8> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        let v: i32 = if i % 7 == 0 { 32 } else { 97 + (i % 26) };
        bytes.push(v as u8);
        i += 1;
    }
    count_words(&bytes) * 1000 + checksum(&bytes)
}
