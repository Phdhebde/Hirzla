//! The C interface of `libhirzla_ios.a`, declared in `include/hirzla.h` (ADR 0090,
//! decision 2): one call that takes a JSON command and returns a JSON reply, and the function
//! that erases and frees a reply. Nothing else is exported.
//!
//! A reply may hold a revealed secret: the interface copies it, then calls
//! [`hirzla_buffer_free`], which erases the bytes before freeing them.

use zeroize::{Zeroize, Zeroizing};

/// Largest command accepted, bytes: a secret's notes (1 MiB) and their JSON escaping.
const MAX_REQUEST: usize = 8 * 1024 * 1024;

/// A reply owned by Rust until [`hirzla_buffer_free`].
#[repr(C)]
pub struct HirzlaBuffer {
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

fn into_buffer(mut reply: Zeroizing<Vec<u8>>) -> HirzlaBuffer {
    // Moved out, not copied: the bytes are erased by `hirzla_buffer_free`.
    let mut v = std::mem::ManuallyDrop::new(std::mem::take(&mut *reply));
    HirzlaBuffer {
        ptr: v.as_mut_ptr(),
        len: v.len(),
        cap: v.capacity(),
    }
}

/// `HirzlaBuffer hirzla_call(const uint8_t *request, size_t len)`.
#[no_mangle]
pub extern "C" fn hirzla_call(request: *const u8, len: usize) -> HirzlaBuffer {
    let input: &[u8] = if request.is_null() || len == 0 || len > MAX_REQUEST {
        &[]
    } else {
        // SAFETY: `hirzla.h` requires `request` to point to `len` readable bytes that stay
        // valid and unmodified for the duration of the call; it is not null (checked above)
        // and `len` is bounded, so the slice does not outlive the call nor exceed `isize::MAX`.
        unsafe { std::slice::from_raw_parts(request, len) }
    };
    into_buffer(crate::call(input))
}

/// `void hirzla_buffer_free(HirzlaBuffer buffer)`.
#[no_mangle]
pub extern "C" fn hirzla_buffer_free(buffer: HirzlaBuffer) {
    if buffer.ptr.is_null() {
        return;
    }
    // SAFETY: `hirzla.h` requires `buffer` to be a value returned by `hirzla_call` and not
    // freed before; its three fields are then those of the `Vec<u8>` leaked by `into_buffer`,
    // allocated by this library's allocator, so it is rebuilt exactly once here.
    let mut v = unsafe { Vec::from_raw_parts(buffer.ptr, buffer.len, buffer.cap) };
    v.zeroize();
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn round_trip(input: &[u8]) -> Vec<u8> {
        let b = hirzla_call(input.as_ptr(), input.len());
        // SAFETY: `b` was returned by `hirzla_call` above and is freed once, below.
        let out = unsafe { std::slice::from_raw_parts(b.ptr, b.len) }.to_vec();
        hirzla_buffer_free(b);
        out
    }

    #[test]
    fn a_command_before_start_is_refused_in_json() {
        let out = round_trip(br#"{"cmd":"status"}"#);
        let v: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(v["error"]["code"], "core");
    }

    #[test]
    fn null_empty_and_garbage_inputs_answer_an_error() {
        let b = hirzla_call(std::ptr::null(), 10);
        // SAFETY: as above.
        let out = unsafe { std::slice::from_raw_parts(b.ptr, b.len) }.to_vec();
        hirzla_buffer_free(b);
        assert!(serde_json::from_slice::<serde_json::Value>(&out).unwrap()["error"].is_object());
        for input in [&b""[..], b"\xff\xfe", b"{\"cmd\":\"nope\"}"] {
            let v: serde_json::Value = serde_json::from_slice(&round_trip(input)).unwrap();
            assert!(v["error"]["code"].is_string());
        }
        hirzla_buffer_free(HirzlaBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
            cap: 0,
        });
    }

    #[test]
    fn the_embedded_start_is_ios_only() {
        let v: serde_json::Value =
            serde_json::from_slice(&round_trip(br#"{"cmd":"start","dir":"/tmp/x"}"#)).unwrap();
        assert!(v["error"].is_object());
    }
}
