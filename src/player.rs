use serde_json::{json, Value};

pub fn run(op: &str, q: &Value) -> Option<Value> {
    if op != "embed" {
        return None;
    }
    let path = q["url"]
        .as_str()?
        .strip_prefix("https://tidal.com/browse/")?;
    let (kind, id) = path.split_once('/')?;
    Some(json!({"embed":format!("https://embed.tidal.com/{kind}s/{id}"), "standalone":true}))
}
