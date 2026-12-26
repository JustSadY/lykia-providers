//! Lykia provider ABI 1. One instance serves one call. No host imports or WASI.
use serde_json::Value;
use std::cell::RefCell;
mod player;

fn dispatch(op: &str, q: &Value) -> Option<Value> {
    if op == "describe" {
        return serde_json::from_str(include_str!("../descriptor.json")).ok();
    }

    player::run(op, q)
}

thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
}

#[no_mangle]
pub extern "C" fn lykia_abi() -> i32 {
    1
}

#[no_mangle]
pub extern "C" fn lykia_alloc(size: u32) -> u32 {
    if size > 4194304 {
        return 0;
    }
    BUFFER.with_borrow_mut(|buf| {
        buf.resize(size as usize, 0);
        buf.as_mut_ptr() as u32
    })
}

#[no_mangle]
pub extern "C" fn lykia_call() -> u64 {
    BUFFER.with_borrow_mut(|buf| {
        let Ok(input) = serde_json::from_slice::<Value>(buf) else {
            return 0;
        };
        let Some(op) = input["op"].as_str() else {
            return 0;
        };
        let Some(reply) = dispatch(op, &input["args"]) else {
            return 0;
        };
        buf.clear();
        if serde_json::to_writer(&mut *buf, &reply).is_err() || buf.len() > 2097152 {
            return 0;
        }
        ((buf.as_ptr() as u64) << 32) | buf.len() as u64
    })
}
