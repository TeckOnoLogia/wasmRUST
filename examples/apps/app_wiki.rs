// T2-App: Mini-Wiki mit [[Links]], Backlinks, Orphan-Seiten und fehlenden
// Zielen. Die Linkliste wird aus dem Rohtext geparst (replace + split).
#[derive(Clone)]
struct Page {
    title: String,
    raw: String,
    links: Vec<String>,
}

fn parse_links(raw: &String) -> Vec<String> {
    let cleaned: String = raw.replace("[[", "").replace("]]", "");
    let mut out: Vec<String> = Vec::new();
    for part in cleaned.split(',') {
        let t: String = format!("{}", part.trim());
        if t.len() > 0 {
            out.push(t);
        }
    }
    out
}

fn add_page(pages: &mut Vec<Page>, title: &str, raw: &str) {
    let title_s: String = title.to_string();
    let raw_s: String = raw.to_string();
    let links: Vec<String> = parse_links(&raw_s);
    pages.push(Page {
        title: title_s,
        raw: raw_s,
        links: links,
    });
}

fn make_pages(n: i32) -> Vec<Page> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut pages: Vec<Page> = Vec::new();
    add_page(&mut pages, "Index", "[[Rust]],[[Wasm]],[[Compiler]]");
    add_page(&mut pages, "Rust", "[[Wasm]],[[Memory]]");
    add_page(&mut pages, "Wasm", "[[Compiler]],[[Memory]]");
    add_page(&mut pages, "Compiler", "[[Parser]],[[Wasm]]");
    add_page(&mut pages, "Memory", "[[Rust]]");
    add_page(&mut pages, "Parser", "[[Compiler]],[[Fehlt]]");
    if base % 2 == 0 {
        add_page(&mut pages, "Docs", "[[Index]],[[Rust]]");
    }
    pages
}

fn title_exists(pages: &Vec<Page>, title: &String) -> bool {
    let mut i: i32 = 0;
    while i < pages.len() as i32 {
        let page: Page = pages[i as usize].clone();
        if page.title == *title {
            return true;
        }
        i += 1;
    }
    false
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let pages: Vec<Page> = make_pages(base);
    let mut links: i32 = 0;
    let mut link_chars: i32 = 0;
    let mut raw_chars: i32 = 0;
    let mut title_chars: i32 = 0;
    let mut longest_title: i32 = 0;
    let mut targets: Vec<String> = Vec::new();
    let mut missing: i32 = 0;
    let mut i: i32 = 0;
    while i < pages.len() as i32 {
        let page: Page = pages[i as usize].clone();
        let page_title: String = page.title.clone();
        title_chars += page_title.len() as i32;
        if page_title.len() as i32 > longest_title {
            longest_title = page_title.len() as i32;
        }
        raw_chars += page.raw.len() as i32;
        let mut j: i32 = 0;
        while j < page.links.len() as i32 {
            let link: String = page.links[j as usize].clone();
            links += 1;
            link_chars += link.len() as i32;
            let mut known: bool = false;
            let mut t: i32 = 0;
            while t < targets.len() as i32 {
                if targets[t as usize] == link {
                    known = true;
                }
                t += 1;
            }
            if !known {
                targets.push(link.clone());
            }
            if !title_exists(&pages, &link) {
                missing += 1;
            }
            j += 1;
        }
        i += 1;
    }
    let mut backlink_sum: i32 = 0;
    let mut orphans: i32 = 0;
    let mut max_backlinks: i32 = 0;
    let mut p: i32 = 0;
    while p < pages.len() as i32 {
        let ppage: Page = pages[p as usize].clone();
        let ptitle: String = ppage.title;
        let mut count: i32 = 0;
        let mut a: i32 = 0;
        while a < pages.len() as i32 {
            let page: Page = pages[a as usize].clone();
            let mut b: i32 = 0;
            while b < page.links.len() as i32 {
                if page.links[b as usize] == ptitle {
                    count += 1;
                }
                b += 1;
            }
            a += 1;
        }
        backlink_sum += count;
        if count == 0 && ptitle != "Index" {
            orphans += 1;
        }
        if count > max_backlinks {
            max_backlinks = count;
        }
        p += 1;
    }
    pages.len() as i32 * 1000000
        + links * 100000
        + targets.len() as i32 * 10000
        + backlink_sum * 1000
        + missing * 100
        + orphans * 37
        + max_backlinks * 29
        + link_chars * 7
        + raw_chars * 3
        + title_chars * 5
        + longest_title * 11
        + base % 7
        + n
}

#[no_mangle]
pub extern "C" fn test_wiki() -> i32 {
    if run(5) == 7272282 { 0 } else { 1 }
}
