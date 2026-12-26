use form_urlencoded::Serializer;
use serde_json::{json, Value};

pub fn run(op: &str, q: &Value) -> Option<Value> {
    if op != "embed" {
        return None;
    }
    let mut query = Serializer::new(String::new());
    query
        .append_pair("url", q["url"].as_str()?)
        .append_pair("auto_play", "false")
        .append_pair("show_artwork", "true");
    if let Some(start) = q["start"]
        .as_u64()
        .filter(|&s| s > 0 && q["kind"] == "track")
    {
        query.append_pair("resume_ms", &start.checked_mul(1000)?.to_string());
    }
    Some(json!({"embed":format!("https://w.soundcloud.com/player/?{}", query.finish())}))
}
