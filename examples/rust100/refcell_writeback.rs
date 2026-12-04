use std::cell::RefCell;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let rf: RefCell<i32> = RefCell::new(3);
    {
        let mut b = rf.borrow_mut();
        *b += 2;
    }
    let x: i32 = *rf.borrow();
    let mut r: i32 = x;
    {
        let mut b2 = rf.borrow_mut();
        *b2 = *b2 * 10;
    }
    r += *rf.borrow() / 5;
    {
        let mut b3 = rf.borrow_mut();
        *b3 = 7;
    }
    r += *rf.borrow();
    {
        let mut c = rf.borrow_mut();
        *c -= 1;
        *c += 4;
    }
    r += *rf.borrow();
    r + n * 0
}
