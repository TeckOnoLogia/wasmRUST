use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Class {
    Tool,
    Food,
    Book,
}

#[derive(Clone)]
struct Item {
    name: String,
    count: i32,
    price: i32,
    class: Class,
}

fn class_tag(c: Class) -> i32 {
    match c {
        Class::Tool => 1,
        Class::Food => 2,
        _ => 3,
    }
}

fn make(name: &str, count: i32, price: i32, class: Class) -> Item {
    Item {
        name: name.to_string(),
        count: count,
        price: price,
        class: class,
    }
}

fn item_value(it: &Item) -> i32 {
    it.count * it.price
}

fn main_group_checks(items: &Vec<Item>) -> i32 {
    let mut tool: i32 = 0;
    let mut food: i32 = 0;
    let mut book: i32 = 0;
    for it in items {
        let cl: Class = it.class;
        let tag: i32 = class_tag(cl);
        if tag == 1 {
            tool = tool + it.count;
        }
        if tag == 2 {
            food = food + it.count;
        }
        if tag == 3 {
            book = book + it.count;
        }
    }
    let mut by: HashMap<String, i32> = HashMap::new();
    by.insert(String::from("tools"), tool);
    by.insert(String::from("food"), food);
    by.insert(String::from("books"), book);
    let mut ksum: i32 = 0;
    for (k, v) in &by {
        ksum = ksum + (k.len() as i32) + *v;
    }
    tool * 100 + food * 10 + book + ksum
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut items: Vec<Item> = Vec::new();
    let i0: Item = make("hammer", 3, 12, Class::Tool);
    items.push(i0);
    let i1: Item = make("apple", 10, 2, Class::Food);
    items.push(i1);
    let i2: Item = make("rustbook", 2, 30, Class::Book);
    items.push(i2);
    let i3: Item = make("wrench", 4, 9, Class::Tool);
    items.push(i3);
    if n > 2 {
        let i4: Item = make("pear", n, 3, Class::Food);
        items.push(i4);
    }
    let mut total: i32 = 0;
    let mut maxv: i32 = 0;
    let mut namelen: i32 = 0;
    for it in &items {
        let v: i32 = item_value(it);
        total = total + v;
        if v > maxv {
            maxv = v;
        }
        namelen = namelen + it.name.len() as i32;
    }
    let groups: i32 = main_group_checks(&items);
    let mut score: i32 = 0;
    score = score + total;
    score = score + maxv * 3;
    score = score + namelen;
    score = score + groups * 2;
    score + n
}
