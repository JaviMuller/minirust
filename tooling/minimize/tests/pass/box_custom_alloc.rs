#![feature(allocator_api)]
extern crate intrinsics;
use intrinsics::*;

use std::alloc::{AllocError, Allocator, Layout};
use std::ptr::NonNull;

// `Box` with an allocator other than `Global` is a regular struct.
// Boxes are created by transmuting since allocation is not supported yet.

struct ZstAlloc;

unsafe impl Allocator for ZstAlloc {
    fn allocate(&self, _layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Err(AllocError)
    }

    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _layout: Layout) {
        print(1);
    }
}

struct FieldAlloc(i32);

unsafe impl Allocator for FieldAlloc {
    fn allocate(&self, _layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        Err(AllocError)
    }

    unsafe fn deallocate(&self, _ptr: NonNull<u8>, _layout: Layout) {
        print(self.0);
    }
}

#[repr(C)]
struct RawBox<A> {
    ptr: *mut i32,
    alloc: A,
}

fn main() {
    let mut x = 42;
    let b: Box<i32, ZstAlloc> =
        unsafe { std::mem::transmute(RawBox { ptr: &raw mut x, alloc: ZstAlloc }) };
    print(*b);
    drop(b);

    let mut y = 43;
    let b: Box<i32, FieldAlloc> =
        unsafe { std::mem::transmute(RawBox { ptr: &raw mut y, alloc: FieldAlloc(2) }) };
    print(*b);
    drop(b);
}
