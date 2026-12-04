#![feature(allocator_api)]
extern crate intrinsics;
use intrinsics::*;

use std::alloc::{AllocError, Allocator, Layout};
use std::ptr::NonNull;

// An allocator written in Rust does not need the `__rust_alloc` shims.
// A bump allocator over a local buffer:
struct Bump {
    buf: *mut u8,
}

unsafe impl Allocator for &Bump {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        assert!(layout.size() <= 16 && layout.align() <= 8);
        let ptr = NonNull::new(self.buf).unwrap();
        Ok(NonNull::slice_from_raw_parts(ptr, layout.size()))
    }

    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _layout: Layout) {
        print(0);
    }
}

fn main() {
    let mut buf = [0u64; 2];
    let bump = Bump { buf: (&raw mut buf).cast() };
    let b = Box::new_in(42i32, &bump);
    print(*b);
    drop(b);
}
