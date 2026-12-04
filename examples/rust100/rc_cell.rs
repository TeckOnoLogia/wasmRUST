use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let c: Cell<i32> = Cell::new(n);
    c.set(n + 1);
    let a = c.get();
    let old = c.replace(n + 2);
    let b = c.get();

    let rf: RefCell<i32> = RefCell::new(n + 3);
    let x = *rf.borrow();
    let o = rf.replace(n + 4);
    let y = *rf.borrow_mut();

    let r: Rc<i32> = Rc::new(n + 5);
    let sc = Rc::strong_count(&r) as i32;
    let r2: Rc<i32> = Rc::clone(&r);
    let v1 = *r2;

    let ar: Arc<i32> = Arc::new(n + 6);
    let sc2 = Arc::strong_count(&ar) as i32;
    let ar2: Arc<i32> = Arc::clone(&ar);
    let v2 = *ar2;

    a * 100000 + old * 10000 + b * 1000 + x * 100 + o * 10 + y + v1 + v2 * 10000000 + sc + sc2
}
