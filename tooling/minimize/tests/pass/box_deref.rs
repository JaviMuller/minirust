extern crate intrinsics;
use intrinsics::*;

// MIR derefs a `Box` through the fields of the `Box` struct.
// Boxes are created by transmuting since allocation is not supported yet, and no call happens
// while a box is live, since dropping a box needs `__rust_dealloc`.

trait Get {
    fn get(&self) -> i32;
}

impl Get for i32 {
    fn get(&self) -> i32 {
        *self
    }
}

fn main() {
    let mut x = 42;
    let mut b: Box<i32> = unsafe { std::mem::transmute(&raw mut x) };
    let before = *b;
    *b = 43;
    let after = *b;
    std::mem::forget(b);
    print(before);
    print(after);
    print(x);

    let mut arr = [1, 2, 3];
    let s: Box<[i32]> = unsafe { std::mem::transmute(&raw mut arr as *mut [i32]) };
    let s_ptr = &raw const *s;
    std::mem::forget(s);
    unsafe {
        print((&*s_ptr).len());
        print((&*s_ptr)[2]);
    }

    let mut y = 7;
    let d: Box<dyn Get> = unsafe { std::mem::transmute(&raw mut y as *mut dyn Get) };
    let d_ptr = &raw const *d;
    std::mem::forget(d);
    unsafe {
        print((&*d_ptr).get());
    }
}
