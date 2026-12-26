use serde_json::{json, Value};

pub fn run(op: &str, q: &Value) -> Option<Value> {
    if op != "embed"
        || !q["url"]
            .as_str()?
            .starts_with("https://www.jiosaavn.com/song/")
    {
        return None;
    }
    // An empty frame keeps opening the public link a separate user action.
    Some(json!({"embed":"", "standalone":true}))
}
