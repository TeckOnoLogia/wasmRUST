trait Error {
    fn source(&self) -> Option<String>;
}

struct E {
    msg: String,
    source: Option<String>,
}

impl Error for E {
    fn source(&self) -> Option<String> {
        self.source.clone()
    }
}

fn root() -> E {
    E {
        msg: String::from("root"),
        source: None,
    }
}

fn mid() -> E {
    E {
        msg: String::from("mid"),
        source: Some(String::from("root")),
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e = mid();
    let s0: Option<String> = e.source();
    if let Some(a) = s0 {
        if a == "root" {
            r += 1;
        }
    }
    let e2 = root();
    let s1: Option<String> = e2.source();
    if s1.is_none() {
        r += 2;
    }
    r + n * 0
}
