use serde_json::{json, Value};

pub fn run(op: &str, q: &Value) -> Option<Value> {
    if op != "embed" {
        return None;
    }
    let path = q["url"]
        .as_str()?
        .strip_prefix("https://music.apple.com/")?;
    Some(json!({"embed":format!("https://embed.music.apple.com/{path}"), "standalone":true}))
}
