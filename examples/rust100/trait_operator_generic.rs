struct Pair<T> {
    a: T,
    b: T,
}

impl<T: std::ops::Add<Output = T> + Copy> std::ops::Add for Pair<T> {
    type Output = Pair<T>;

    fn add(self, rhs: Pair<T>) -> Pair<T> {
        Pair {
            a: self.a + rhs.a,
            b: self.b + rhs.b,
        }
    }
}

impl<T: std::ops::Div<Output = T> + Copy> std::ops::Div for Pair<T> {
    type Output = Pair<T>;

    fn div(self, rhs: Pair<T>) -> Pair<T> {
        Pair {
            a: self.a / rhs.a,
            b: self.b / rhs.b,
        }
    }
}

impl<T: std::ops::Rem<Output = T> + Copy> std::ops::Rem for Pair<T> {
    type Output = Pair<T>;

    fn rem(self, rhs: Pair<T>) -> Pair<T> {
        Pair {
            a: self.a % rhs.a,
            b: self.b % rhs.b,
        }
    }
}

fn pair<T>(a: T, b: T) -> Pair<T> {
    Pair { a: a, b: b }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a1 = pair(n * 10, 20);
    let b1 = pair(3, 6);
    let q1: Pair<i32> = a1 / b1;
    let a2 = pair(n * 10, 20);
    let b2 = pair(3, 6);
    let r1: Pair<i32> = a2 % b2;
    let a3 = pair(n * 10, 20);
    let b3 = pair(3, 6);
    let m1: Pair<i32> = a3 + b3;
    q1.a * 100 + q1.b * 10 + r1.a + r1.b + m1.a
}
