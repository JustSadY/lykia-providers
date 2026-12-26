use percent_encoding::{utf8_percent_encode, AsciiSet, CONTROLS};
use serde_json::{json, Value};

// Keep the search term in one HTTPS path segment, including literal % and /.
const SEGMENT: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'\\')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'}');

pub fn run(op: &str, q: &Value) -> Option<Value> {
    match op {
        "searchUrl" => {
            let term = utf8_percent_encode(q["text"].as_str()?, SEGMENT);
            Some(json!({"url":format!("https://open.spotify.com/search/{term}")}))
        }
        "embed" => {
            let path = q["url"]
                .as_str()?
                .strip_prefix("https://open.spotify.com/")?;
            Some(json!({"embed":format!("https://open.spotify.com/embed/{path}")}))
        }
        _ => None,
    }
}
