//! The binaries' global allocator: an allocator that ends the process through the binary's allocation-failure hook
//! (`latexml_core::watchdog::alloc_failed`) when an allocation returns null. It replaces the nightly-only
//! `std::alloc::set_alloc_error_hook` (issue #143): the hook's `Fatal:oom:alloc_failed` line and exit 137 are kept
//! for every allocation, and a fallible one (`try_reserve`, std's `fs::read`) now ends the same way instead of
//! returning an error. `cortex_worker`'s address-space cap (`--child-mem-limit-mb`) reaches the hook through it.

use std::alloc::{GlobalAlloc, Layout};

/// `A` with every null result ending in the allocation-failure hook (see the module docs).
pub struct HookedAlloc<A>(A);

impl<A> HookedAlloc<A> {
  /// Wraps `inner`, for a `#[global_allocator]` static.
  pub const fn new(inner: A) -> Self { HookedAlloc(inner) }

  /// The wrapped allocator, whose null results return to the caller.
  pub fn inner(&self) -> &A { &self.0 }
}

// SAFETY: each method forwards to `A` under the caller's contract unchanged, and returns `A`'s pointer; a null one
// never returns (the hook ends the process). The forwarding calls are the only unsafe operations, hence the allow.
#[allow(unsafe_op_in_unsafe_fn)]
unsafe impl<A: GlobalAlloc> GlobalAlloc for HookedAlloc<A> {
  #[inline]
  unsafe fn alloc(&self, layout: Layout) -> *mut u8 { non_null(self.0.alloc(layout), layout) }

  #[inline]
  unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
    non_null(self.0.alloc_zeroed(layout), layout)
  }

  #[inline]
  unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { self.0.dealloc(ptr, layout) }

  #[inline]
  unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    let grown = self.0.realloc(ptr, layout, new_size);
    if grown.is_null() {
      // The failed request, as `handle_alloc_error` receives it from a growing `Vec`.
      failed(Layout::from_size_align(new_size, layout.align()).unwrap_or(layout));
    }
    grown
  }
}

#[inline(always)]
fn non_null(ptr: *mut u8, layout: Layout) -> *mut u8 {
  if ptr.is_null() {
    failed(layout);
  }
  ptr
}

#[cold]
#[inline(never)]
fn failed(layout: Layout) -> ! { latexml_core::watchdog::alloc_failed(layout) }
