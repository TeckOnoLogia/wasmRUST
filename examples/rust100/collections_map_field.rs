use std::collections::HashMap;

struct Store {
    map: HashMap<String, i32>,
    name: String,
}

impl Store {
    fn put(&mut self, k: String, v: i32) {
        self.map.insert(k, v);
    }
    fn total(&self) -> i32 {
        let mut t: i32 = 0;
        for (k, v) in &self.map {
            t = t + k.len() as i32 + v;
        }
        t
    }
}

struct SStr {
    m: HashMap<String, String>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: Store = Store {
        map: HashMap::new(),
        name: "s".to_string(),
    };
    s.map.insert("a".to_string(), 1);
    s.put("b".to_string(), 2);
    let mut r: i32 = s.map.len() as i32 * 1000;
    if s.map.contains_key(&"a".to_string()) {
        r = r + 100;
    }
    if let Some(v) = s.map.get(&"b".to_string()) {
        r = r + v;
    }
    s.map.remove(&"a".to_string());
    r = r + s.total();

    let mut q: SStr = SStr { m: HashMap::new() };
    q.m.insert("x".to_string(), "hi".to_string());
    if let Some(w) = q.m.get(&"x".to_string()) {
        r = r + w.len() as i32;
    }
    let mut t2: i32 = 0;
    for (k, v) in &q.m {
        t2 = t2 + k.len() as i32 + v.len() as i32;
    }
    r + t2 + n * 0
}
