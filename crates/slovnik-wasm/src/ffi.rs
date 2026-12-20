//! Keep ownership in Rust. Only exact, live (address, length) pairs are valid;
//! no raw pointer is ever dereferenced, even for malformed calls.
use std::{cell::RefCell, collections::BTreeMap, str};
thread_local! {
    static BUFFERS: RefCell<BTreeMap<usize,Box<[u8]>>> = const {RefCell::new(BTreeMap::new())};
}
fn store(mut bytes: Box<[u8]>) -> *mut u8 {
    let ptr = bytes.as_mut_ptr();
    BUFFERS.with_borrow_mut(|buffers| buffers.insert(ptr as usize, bytes));
    ptr
}
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    if len > 4 * 1024 * 1024 {
        return std::ptr::null_mut();
    }
    store(vec![0; len].into_boxed_slice())
}
#[unsafe(no_mangle)]
pub extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    BUFFERS.with_borrow_mut(|buffers| {
        let key = ptr as usize;
        if buffers.get(&key).is_some_and(|b| b.len() == len) {
            buffers.remove(&key);
        }
    });
}
#[unsafe(no_mangle)]
pub extern "C" fn dispatch(
    op_ptr: *const u8,
    op_len: usize,
    req_ptr: *const u8,
    req_len: usize,
) -> u64 {
    let response = BUFFERS.with_borrow(|buffers| {
        let read = |ptr: *const u8, len| {
            buffers
                .get(&(ptr as usize))
                .filter(|b| b.len() == len)
                .and_then(|b| str::from_utf8(b).ok())
        };
        match (read(op_ptr, op_len), read(req_ptr, req_len)) {
            (Some(op), Some(req)) => crate::dispatch_json(op, req),
            _ => r#"{"ok":false,"error":"invalid buffer or UTF-8"}"#.into(),
        }
    });
    let len = response.len();
    ((store(response.into_bytes().into_boxed_slice()) as u64) << 32) | len as u64
}
