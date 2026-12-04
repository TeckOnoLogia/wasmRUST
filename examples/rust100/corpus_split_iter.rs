struct Line {
    text: String,
}

fn parse_line(l: Line) -> i32 {
    let mut sum: i32 = 0;
    let mut fields: i32 = 0;
    for part in l.text.split(";") {
        for kv in part.split("=") {
            sum = sum + kv.len() as i32;
            fields = fields + 1;
        }
    }
    sum * 100 + fields
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let l: Line = Line { text: String::from("alpha=1;beta=2;gamma=3") };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let parsed: i32 = parse_line(l);
    if parsed == 1706 { r = r + bit; } bit = bit * 2;

    let csv: String = String::from("10,20,30,40");
    let mut total: i32 = 0;
    for cell in csv.split(",") {
        total = total + cell.len() as i32;
    }
    if total == 8 { r = r + bit; } bit = bit * 2;

    let mut nonempty: i32 = 0;
    let padded: String = String::from(";;a;;b;");
    for cell in padded.split(";") {
        if cell.len() > 0 {
            nonempty = nonempty + 1;
        }
    }
    if nonempty == 2 { r = r + bit; } bit = bit * 2;

    let mut first: i32 = 0 - 1;
    let mut last: i32 = 0 - 1;
    let mut idx: i32 = 0;
    let mut cnt: i32 = 0;
    for cell in format!("{}{}", "aa", "|bb|cc").split("|") {
        if idx == 0 { first = cell.len() as i32; }
        last = cell.len() as i32;
        idx = idx + 1;
        cnt = cnt + 1;
    }
    if first == 2 && last == 2 && cnt == 3 { r = r + bit; } bit = bit * 2;

    r + n * 0
}
