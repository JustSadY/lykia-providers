use form_urlencoded::Serializer;
use serde_json::{json, Value};

pub fn run(op: &str, q: &Value) -> Option<Value> {
    let mut query = Serializer::new(String::new());
    if op == "searchUrl" {
        query.append_pair("q", q["text"].as_str()?);
        return Some(
            json!({"url": format!("https://music.youtube.com/search?{}", query.finish())}),
        );
    }
    if op != "embed" {
        return None;
    }

    // The host supplies a public canonical link and checked language codes.
    let url = q["url"].as_str()?;
    let path = match q["kind"].as_str()? {
        "video" => url.strip_prefix("https://www.youtube.com/watch?v=")?,
        "playlist" => {
            query.append_pair(
                "list",
                url.strip_prefix("https://www.youtube.com/playlist?list=")?,
            );
            "videoseries"
        }
        _ => return None,
    };
    query.append_pair("playsinline", "1");
    if q["captions"] == true && q["captionLanguage"] != "youtube" {
        let fallback = if q["lang"] == "en" { "en" } else { "tr" };
        query.append_pair("cc_load_policy", "1");
        query.append_pair(
            "cc_lang_pref",
            q["captionLanguage"].as_str().unwrap_or(fallback),
        );
    }
    if q["manualVideo"] == true || q["paused"] == true {
        query.append_pair("autoplay", "0");
    }
    if q["compact"] == true {
        query.append_pair("controls", "0");
    }
    if let Some(start) = q["start"]
        .as_u64()
        .filter(|&s| s > 0 && q["kind"] == "video")
    {
        query.append_pair("start", &start.to_string());
    }
    let embed = format!("https://www.youtube.com/embed/{path}?{}", query.finish());
    let mut player = json!({"embed":embed});
    if q["manualVideo"] == true {
        player["manualVideo"] = json!(true);
    }
    Some(player)
}
