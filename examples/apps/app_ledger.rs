// T2-App: Ledger mit Konten, Buchungen, Ueberweisungen, Gebuehren und
// abgelehnten Posten. Erzeugt Journal, Salden, Top-3 und Gruppensummen.
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum EntryKind {
    Debit,
    Credit,
}

#[derive(Clone)]
struct Account {
    name: String,
    balance: i32,
    entries: i32,
}

struct Ledger {
    accounts: Vec<Account>,
    journal: Vec<String>,
    rejected: i32,
    fees: i32,
}

fn account_idx(accounts: &Vec<Account>, name: &String) -> i32 {
    let mut i: i32 = 0;
    while i < accounts.len() as i32 {
        let a: Account = accounts[i as usize].clone();
        if a.name.as_str() == name.as_str() {
            return i;
        }
        i += 1;
    }
    -1
}

fn kind_text(kind: EntryKind) -> String {
    match kind {
        EntryKind::Debit => String::from("D"),
        EntryKind::Credit => String::from("C"),
    }
}

impl Ledger {
    fn new() -> Ledger {
        let mut accounts: Vec<Account> = Vec::new();
        let mut i: i32 = 0;
        while i < 5 {
            let name: String = format!("acct{}", i);
            accounts.push(Account {
                name: name,
                balance: 100 + i * 25,
                entries: 0,
            });
            i += 1;
        }
        Ledger {
            accounts: accounts,
            journal: Vec::new(),
            rejected: 0,
            fees: 0,
        }
    }

    fn post(&mut self, name: &String, amount: i32, kind: EntryKind) -> bool {
        let idx: i32 = account_idx(&self.accounts, name);
        if idx < 0 || amount <= 0 {
            self.rejected += 1;
            return false;
        }
        let signed: i32 = if kind == EntryKind::Debit { amount } else { -amount };
        let fee: i32 = if kind == EntryKind::Credit && amount >= 20 { 2 } else { 0 };
        if self.accounts[idx as usize].balance + signed - fee < 0 {
            self.rejected += 1;
            return false;
        }
        self.accounts[idx as usize].balance += signed - fee;
        self.accounts[idx as usize].entries += 1;
        self.fees += fee;
        let text: String = kind_text(kind);
        self.journal.push(text);
        true
    }

    fn transfer(&mut self, from: &String, to: &String, amount: i32) -> bool {
        if from.as_str() == to.as_str() || amount <= 0 {
            self.rejected += 1;
            return false;
        }
        let a: i32 = account_idx(&self.accounts, from);
        let b: i32 = account_idx(&self.accounts, to);
        if a < 0 || b < 0 {
            self.rejected += 1;
            return false;
        }
        if self.accounts[a as usize].balance < amount + 1 {
            self.rejected += 1;
            return false;
        }
        self.accounts[a as usize].balance -= amount + 1;
        self.accounts[a as usize].entries += 1;
        self.accounts[b as usize].balance += amount;
        self.accounts[b as usize].entries += 1;
        self.fees += 1;
        self.journal.push(String::from("T"));
        true
    }

    fn total(&self) -> i32 {
        let mut sum: i32 = 0;
        for a in self.accounts.iter() {
            sum += a.balance;
        }
        sum
    }

    fn entry_count(&self) -> i32 {
        let mut sum: i32 = 0;
        for a in self.accounts.iter() {
            sum += a.entries;
        }
        sum
    }

    fn name_chars(&self) -> i32 {
        let mut sum: i32 = 0;
        for a in self.accounts.iter() {
            sum += a.name.len() as i32;
        }
        sum
    }
}

fn build_ops(n: i32) -> Vec<i32> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 6 + base % 7;
    let mut ops: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        ops.push((i * 5 + base) % 4);
        let amount: i32 = 5 + (i * 13 + base) % 40;
        ops.push(amount);
        ops.push((i * 3 + 1 + base) % 5);
        i += 1;
    }
    ops
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let ops: Vec<i32> = build_ops(n);
    let mut ledger: Ledger = Ledger::new();
    let mut i: i32 = 0;
    while i + 2 < ops.len() as i32 {
        let kind: i32 = ops[i as usize];
        let amount: i32 = ops[(i + 1) as usize];
        let target: i32 = ops[(i + 2) as usize];
        if kind == 0 {
            let name: String = format!("acct{}", target % 5);
            ledger.post(&name, amount, EntryKind::Credit);
        } else if kind == 1 {
            let name: String = format!("acct{}", target % 5);
            ledger.post(&name, amount, EntryKind::Debit);
        } else if kind == 2 {
            let from: String = format!("acct{}", (i / 3) % 5);
            let to: String = format!("acct{}", target % 5);
            ledger.transfer(&from, &to, amount);
        } else {
            let name: String = format!("acct{}", (i / 3 + 2) % 5);
            ledger.post(&name, amount + 3, EntryKind::Credit);
        }
        i += 3;
    }

    let mut by_kind: BTreeMap<String, i32> = BTreeMap::new();
    for entry in ledger.journal.iter() {
        let key: String = entry.clone();
        let mut old: i32 = 0;
        let mut found: bool = false;
        for (k, v) in &by_kind {
            if k.as_str() == key.as_str() {
                old = *v;
                found = true;
            }
        }
        if found {
            by_kind.insert(key, old + 1);
        } else {
            by_kind.insert(key, 1);
        }
    }
    let mut kind_sum: i32 = 0;
    let mut kind_len: i32 = 0;
    for (k, v) in &by_kind {
        kind_sum += *v;
        kind_len += k.len() as i32 * *v;
    }

    let mut top: Vec<i32> = Vec::new();
    for a in ledger.accounts.iter() {
        top.push(a.balance);
    }
    let mut j: i32 = 1;
    while j < top.len() as i32 {
        let mut k: i32 = j;
        while k > 0 {
            if top[(k - 1) as usize] < top[k as usize] {
                let tmp: i32 = top[(k - 1) as usize];
                top[(k - 1) as usize] = top[k as usize];
                top[k as usize] = tmp;
                k -= 1;
            } else {
                break;
            }
        }
        j += 1;
    }
    let mut top_sum: i32 = 0;
    let mut t: i32 = 0;
    while t < 3 && t < top.len() as i32 {
        top_sum = top_sum * 10 + top[t as usize];
        t += 1;
    }

    ledger.total() * 1000
        + ledger.entry_count() * 137
        + ledger.journal.len() as i32 * 53
        + ledger.rejected * 31
        + ledger.fees * 17
        + ledger.name_chars() * 7
        + kind_sum * 11
        + kind_len * 5
        + top_sum
        + n
}

#[no_mangle]
pub extern "C" fn test_ledger() -> i32 {
    if run(5) == 728196 { 0 } else { 1 }
}
