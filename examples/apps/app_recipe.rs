// T2-App: Rezept mit Zutaten-/Schritt-Parsing, Skalierung auf Portionen,
// Einkaufsliste (BTreeMap-Entry, String-Werte fuer Einheiten) und
// Textaufbau ueber lokale String-Puffer mit push_str.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Ingredient {
    name: String,
    amount: i32,
}

#[derive(Clone)]
struct Step {
    name: String,
    minutes: i32,
}

fn parse_qty(s: &str) -> i32 {
    let mut value: i32 = 0;
    for ch in s.chars() {
        if ch >= '0' && ch <= '9' {
            value = value * 10 + (ch as i32 - 48);
        }
    }
    value
}

fn recipe_text(base: i32) -> String {
    if base % 3 == 0 {
        String::from("flour:200;milk:300;egg:2;salt:5;sugar:40;sugar:10;")
    } else if base % 3 == 1 {
        String::from("rice:150;tofu:120;soy:30;ginger:10;rice:50;")
    } else {
        String::from("pasta:250;tomato:400;oil:15;basil:5;cheese:80;")
    }
}

fn step_text(base: i32) -> String {
    if base % 3 == 0 {
        String::from("mix:5;bake:25;cool:10;")
    } else if base % 3 == 1 {
        String::from("soak:10;fry:8;simmer:15;")
    } else {
        String::from("boil:12;dice:6;serve:2;")
    }
}

fn make_ingredients(base: i32) -> Vec<Ingredient> {
    let raw: String = recipe_text(base);
    let mut out: Vec<Ingredient> = Vec::new();
    for part in raw.split(';') {
        let p: String = part.trim().to_string();
        if !p.is_empty() {
            if let Some((name, qty)) = p.split_once(':') {
                let n: String = name.trim().to_string();
                let amount: i32 = parse_qty(qty);
                out.push(Ingredient { name: n, amount: amount });
            }
        }
    }
    out
}

fn make_steps(base: i32) -> Vec<Step> {
    let raw: String = step_text(base);
    let mut out: Vec<Step> = Vec::new();
    for part in raw.split(';') {
        let p: String = part.trim().to_string();
        if !p.is_empty() {
            if let Some((name, mins)) = p.split_once(':') {
                let n: String = name.trim().to_string();
                let minutes: i32 = parse_qty(mins);
                out.push(Step { name: n, minutes: minutes });
            }
        }
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let ingredients: Vec<Ingredient> = make_ingredients(base);
    let steps: Vec<Step> = make_steps(base);
    let base_servings: i32 = 2 + base % 3;
    let target_servings: i32 = 4 + base % 5;
    let mut amounts: BTreeMap<String, i32> = BTreeMap::new();
    let mut units: BTreeMap<String, String> = BTreeMap::new();
    let mut amount_sum: i32 = 0;
    let mut scaled_sum: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut i: i32 = 0;
    while i < ingredients.len() as i32 {
        let ing: Ingredient = ingredients[i as usize].clone();
        let scaled: i32 = ing.amount * target_servings / base_servings;
        let key: String = ing.name.clone();
        amounts.entry(key.clone()).and_modify(|v| { *v += scaled; }).or_insert(scaled);
        if ing.name.as_str() == "flour" || ing.name.as_str() == "sugar" {
            units.entry(key.clone()).and_modify(|v| { *v = format!("{}/{}", v, "g"); }).or_insert(String::from("g"));
        } else if ing.name.as_str() == "milk" || ing.name.as_str() == "oil" || ing.name.as_str() == "soy" {
            units.entry(key.clone()).or_insert(String::from("ml"));
        } else {
            units.entry(key.clone()).or_insert(String::from("stk"));
        }
        amount_sum += ing.amount;
        scaled_sum += scaled;
        name_chars += ing.name.len() as i32;
        i += 1;
    }
    let mut shopping: String = String::new();
    let mut merged: i32 = 0;
    for (k, v) in &amounts {
        shopping.push_str(k.as_str());
        shopping.push(':');
        shopping.push_str(format!("{}", v).as_str());
        shopping.push(';');
        merged += *v + k.len() as i32;
    }
    let mut unit_chars: i32 = 0;
    let mut gram_items: i32 = 0;
    for (k, v) in &units {
        unit_chars += k.len() as i32 + v.len() as i32;
        if v.as_str() == "g" {
            gram_items += 1;
        }
    }
    let mut total_minutes: i32 = 0;
    let mut longest: i32 = 0;
    let mut step_chars: i32 = 0;
    let mut j: i32 = 0;
    while j < steps.len() as i32 {
        let s: Step = steps[j as usize].clone();
        total_minutes += s.minutes;
        if s.minutes > longest {
            longest = s.minutes;
        }
        step_chars += s.name.len() as i32;
        j += 1;
    }
    let unique: i32 = amounts.len() as i32;
    let factor: i32 = target_servings / base_servings;
    let rtext: String = recipe_text(base);
    let stext: String = step_text(base);
    ingredients.len() as i32 * 1000000
        + amount_sum * 1000
        + scaled_sum * 100
        + unique * 10000
        + merged * 37
        + shopping.len() as i32 * 29
        + units.len() as i32 * 23
        + unit_chars * 19
        + gram_items * 17
        + steps.len() as i32 * 13
        + total_minutes * 11
        + longest * 7
        + step_chars * 5
        + name_chars * 3
        + factor * 41
        + base_servings * 43
        + target_servings * 47
        + rtext.len() as i32 * 31
        + stext.len() as i32 * 53
        + n
}

#[no_mangle]
pub extern "C" fn test_recipe() -> i32 {
    if parse_qty("123") != 123 {
        return 1;
    }
    if parse_qty("x9y0") != 90 {
        return 2;
    }
    let ings: Vec<Ingredient> = make_ingredients(0);
    if ings.len() != 6 {
        return 3;
    }
    let sts: Vec<Step> = make_steps(1);
    if sts.len() != 3 {
        return 4;
    }
    if run(5) == 5909399 {
        0
    } else {
        1
    }
}
