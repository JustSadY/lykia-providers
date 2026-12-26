//! Lykia provider ABI 1. One instance serves one call. No host imports or WASI.
use serde_json::{json, Value};
use std::cell::RefCell;
mod catalog;
mod guest;
mod player;
fn dispatch(op: &str, q: &Value) -> Option<Value> {
    if op == "describe" {
        return serde_json::from_str(include_str!("../descriptor.json")).ok();
    }
    if op.starts_with("catalog") {
        return catalog::run(op, q);
    }
    if op.starts_with("guest") {
        return guest::run(op, q);
    }
    if op == "route" {
        let descriptor = dispatch("describe", &Value::Null)?;
        let tools = &descriptor["service"]["tools"];
        let path = tools["routes"][q["operation"].as_str()?].as_str()?;
        let path = match (path.contains("{id}"), q["id"].as_str()) {
            (false, None) => path.to_string(),
            (true, Some(id))
                if (1..=128).contains(&id.len())
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)) =>
            {
                path.replace("{id}", id)
            }
            _ => return None,
        };
        return Some(json!(format!("{}/{}", tools["apiBase"].as_str()?, path)));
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
