// T2-App: Kennzahlen/Perzentile auf einer Messreihe.
// Eine deterministische Folge wird sortiert; Mittelwert, Median, p25/p75/p90,
// Spannweite und Histogramm bilden die Checksumme. `stress(size)` ist der
// grosse 5k/10k-Pfad fuer APP-26 (run bleibt fuer den 200x-Bench klein).
fn make_values(size: i32, seed: i32) -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    let mut x: i32 = seed;
    while i < size {
        x = (x * 1103515245 + 12345) % 2147483647;
        if x < 0 {
            x = -x;
        }
        out.push((x / 65536) % 1000);
        i += 1;
    }
    out
}

fn analyze(size: i32, seed: i32) -> i32 {
    let mut values: Vec<i32> = make_values(size, seed);
    values.sort();
    let len: i32 = values.len() as i32;
    if len == 0 {
        return seed;
    }
    let mut sum: i32 = 0;
    let mut min_v: i32 = values[0];
    let mut max_v: i32 = values[0];
    let mut below: i32 = 0;
    let mut above: i32 = 0;
    let mut i: i32 = 0;
    while i < len {
        let v: i32 = values[i as usize];
        sum += v;
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
        i += 1;
    }
    let mean: i32 = sum / len;
    i = 0;
    while i < len {
        let v: i32 = values[i as usize];
        if v < mean {
            below += 1;
        }
        if v > mean {
            above += 1;
        }
        i += 1;
    }
    let median: i32 = values[(len / 2) as usize];
    let p25: i32 = values[(len / 4) as usize];
    let p75: i32 = values[((len * 3) / 4) as usize];
    let p90: i32 = values[((len * 9) / 10) as usize];
    let mut buckets: Vec<i32> = Vec::new();
    let mut b: i32 = 0;
    while b < 10 {
        buckets.push(0);
        b += 1;
    }
    i = 0;
    while i < len {
        let v: i32 = values[i as usize];
        let mut bi: i32 = v / 100;
        if bi < 0 {
            bi = 0;
        }
        if bi > 9 {
            bi = 9;
        }
        buckets[bi as usize] += 1;
        i += 1;
    }
    let mut bucket_sum: i32 = 0;
    b = 0;
    while b < 10 {
        bucket_sum += buckets[b as usize] * (b + 1);
        b += 1;
    }
    len * 1000000
        + mean * 10000
        + median * 1000
        + p25 * 100
        + p75 * 10
        + p90
        + (max_v - min_v) * 7
        + bucket_sum * 3
        + below * 13
        + above * 17
        + sum % 97
        + seed
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let size: i32 = 24 + base % 120;
    analyze(size, base + 7)
}

#[no_mangle]
pub extern "C" fn stress(size: i32) -> i32 {
    analyze(size, 42)
}

#[no_mangle]
pub extern "C" fn test_metrics() -> i32 {
    if run(5) == 33759234 { 0 } else { 1 }
}
