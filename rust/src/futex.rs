//! Overrides libc's (weak) futex wait hook: busy-waits where `memory.atomic.wait` is disallowed (see `src/napi.ts`)
//! Defined here since emnapi's prebuilt `wasi_wait.c` targets the futex ABI of wasi-libc before Rust 1.100

use std::sync::atomic::{AtomicI32, Ordering};

const ETIMEDOUT: i32 = 73;

unsafe extern "C" {
    fn __wasilibc_futex_wait_atomic_wait(addr: *const AtomicI32, val: i32, max_wait_ns: i64)
    -> i32;
    fn _emnapi_is_main_browser_thread() -> i32;
    fn _emnapi_get_now() -> f64;
}

/// Returns 0 or a negative errno, negative `max_wait_ns` waits forever.
#[unsafe(no_mangle)]
unsafe extern "C" fn __wasilibc_futex_wait_maybe_busy(
    addr: *const AtomicI32,
    val: i32,
    max_wait_ns: i64,
) -> i32 {
    unsafe {
        if _emnapi_is_main_browser_thread() == 0 {
            return __wasilibc_futex_wait_atomic_wait(addr, val, max_wait_ns);
        }
        let end = if max_wait_ns < 0 {
            f64::INFINITY
        } else {
            _emnapi_get_now() + max_wait_ns as f64 / 1e6
        };
        while (*addr).load(Ordering::SeqCst) == val {
            if _emnapi_get_now() >= end {
                return -ETIMEDOUT;
            }
        }
        0
    }
}

/// Unused by `src/napi.ts`, but exported by `napi-build`, which would link emnapi's `wasi_wait.c` for it
#[unsafe(no_mangle)]
extern "C" fn emnapi_thread_crashed() {}
