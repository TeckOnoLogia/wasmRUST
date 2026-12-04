pub fn f32_bits(x: f32) -> i32 {
    x.to_bits() as i32
}

pub fn f64_bits(x: f64) -> i64 {
    x.to_bits() as i64
}
