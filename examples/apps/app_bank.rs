// T2-App: Bank-Simulation mit Konten, Einzahlung, Abhebung und Ueberweisung.
// Fehlerpfade (unbekanntes Konto, Deckung, Selbsttransfer) werden gezaehlt.
#[derive(Clone, Copy, PartialEq)]
enum TxKind {
    Deposit,
    Withdraw,
    Transfer,
}

#[derive(Clone)]
struct Account {
    id: i32,
    balance: i32,
    txns: i32,
}

struct Bank {
    accounts: Vec<Account>,
    fees: i32,
    rejected: i32,
}

fn kind_of(k: i32) -> TxKind {
    if k == 0 {
        TxKind::Deposit
    } else if k == 1 {
        TxKind::Withdraw
    } else {
        TxKind::Transfer
    }
}

fn account_idx(accounts: &Vec<Account>, id: i32) -> i32 {
    let mut i: i32 = 0;
    while i < accounts.len() as i32 {
        if accounts[i as usize].id == id {
            return i;
        }
        i += 1;
    }
    -1
}

impl Bank {
    fn new() -> Bank {
        let mut accounts: Vec<Account> = Vec::new();
        let mut i: i32 = 0;
        while i < 5 {
            accounts.push(Account { id: i, balance: 120, txns: 0 });
            i += 1;
        }
        Bank { accounts: accounts, fees: 0, rejected: 0 }
    }

    fn deposit(&mut self, id: i32, amount: i32) -> bool {
        let idx: i32 = account_idx(&self.accounts, id);
        if idx < 0 || amount <= 0 {
            self.rejected += 1;
            return false;
        }
        self.accounts[idx as usize].balance += amount;
        self.accounts[idx as usize].txns += 1;
        true
    }

    fn withdraw(&mut self, id: i32, amount: i32) -> bool {
        let idx: i32 = account_idx(&self.accounts, id);
        if idx < 0 || amount <= 0 {
            self.rejected += 1;
            return false;
        }
        let fee: i32 = if amount >= 40 { 2 } else { 1 };
        if self.accounts[idx as usize].balance < amount + fee {
            self.rejected += 1;
            return false;
        }
        self.accounts[idx as usize].balance -= amount + fee;
        self.accounts[idx as usize].txns += 1;
        self.fees += fee;
        true
    }

    fn transfer(&mut self, from: i32, to: i32, amount: i32) -> bool {
        if from == to || amount <= 0 {
            self.rejected += 1;
            return false;
        }
        let a: i32 = account_idx(&self.accounts, from);
        let b: i32 = account_idx(&self.accounts, to);
        if a < 0 || b < 0 {
            self.rejected += 1;
            return false;
        }
        if self.accounts[a as usize].balance < amount {
            self.rejected += 1;
            return false;
        }
        self.accounts[a as usize].balance -= amount;
        self.accounts[a as usize].txns += 1;
        self.accounts[b as usize].balance += amount;
        self.accounts[b as usize].txns += 1;
        true
    }

    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for a in self.accounts.iter() {
            s += a.balance;
        }
        s
    }

    fn txns(&self) -> i32 {
        let mut s: i32 = 0;
        for a in self.accounts.iter() {
            s += a.txns;
        }
        s
    }
}

fn build_transactions(n: i32) -> Vec<i32> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 7 + base % 6;
    let mut rows: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        rows.push((i * 3 + base) % 3);
        let amount: i32 = 10 + (i * 11 + base) % 45;
        rows.push(amount);
        rows.push((i + 2 + base) % 5);
        i += 1;
    }
    rows
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let rows: Vec<i32> = build_transactions(n);
    let mut bank: Bank = Bank::new();
    let mut journal: String = String::new();
    let mut i: i32 = 0;
    while i + 2 < rows.len() as i32 {
        let kind: TxKind = kind_of(rows[i as usize]);
        let amount: i32 = rows[(i + 1) as usize];
        let target: i32 = rows[(i + 2) as usize];
        if kind == TxKind::Deposit {
            if bank.deposit((i / 3) % 5, amount) {
                journal.push_str("D");
            } else {
                journal.push_str("d");
            }
        } else if kind == TxKind::Withdraw {
            if bank.withdraw((i / 3 + 1) % 5, amount) {
                journal.push_str("W");
            } else {
                journal.push_str("w");
            }
        } else if bank.transfer((i / 3) % 5, target, amount) {
            journal.push_str("T");
        } else {
            journal.push_str("t");
        }
        i += 3;
    }
    let mut min_balance: i32 = 1000000;
    let mut max_balance: i32 = 0;
    for a in bank.accounts.iter() {
        if a.balance < min_balance {
            min_balance = a.balance;
        }
        if a.balance > max_balance {
            max_balance = a.balance;
        }
    }
    bank.total() * 1000
        + bank.txns() * 137
        + bank.fees * 17
        + bank.rejected * 7
        + journal.len() as i32 * 3
        + min_balance
        + max_balance * 2
        + n
}
