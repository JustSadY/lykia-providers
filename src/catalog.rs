//! Decode YouTube Data API search, playlist and chart records. Matching by
//! video ID preserves the original order when detail rows arrive out of order.
use serde_json::{json, Value};

fn label(s: &Value) -> String {
    s.as_str()
        .unwrap_or_default()
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(120)
        .collect()
}

fn identifier(text: &str, playlist: bool) -> bool {
    let length = if playlist { 2..=100 } else { 11..=11 };
    length.contains(&text.len())
        && text
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

fn video_id(row: &Value, from_playlist: bool) -> Option<&str> {
    let field = if from_playlist {
        "contentDetails"
    } else {
        "id"
    };
    let value = row[field]["videoId"].as_str()?.trim();
    identifier(value, false).then_some(value)
}

fn milliseconds(text: &str) -> Option<u64> {
    let mut rest = text.trim().strip_prefix("PT")?;
    let mut seconds = 0u64;
    for (symbol, unit) in [('H', 3600), ('M', 60), ('S', 1)] {
        if let Some((number, suffix)) = rest.split_once(symbol) {
            seconds += u64::from(number.parse::<u16>().ok()?) * unit;
            rest = suffix;
        }
    }
    (rest.is_empty() && seconds <= 86_400).then_some(seconds * 1000)
}

fn entry(data: &Value, playlist: bool, fallback_art: Option<u64>) -> Option<Value> {
    let snippet = &data["snippet"];
    let title = label(&snippet["title"]);
    let id = if playlist {
        &data["id"]["playlistId"]
    } else {
        &data["id"]
    }
    .as_str()?
    .trim();
    if title.is_empty() || !identifier(id, playlist) {
        return None;
    }
    let mut out = json!({"title":title,"artist":label(&snippet["channelTitle"])});
    if playlist {
        out["url"] = json!(format!("https://www.youtube.com/playlist?list={id}"));
    } else {
        let status = &data["status"];
        if snippet["categoryId"] != "10" || status["embeddable"] == false {
            return None;
        }
        let details = &data["contentDetails"];
        out["url"] = json!(format!("https://www.youtube.com/watch?v={id}"));
        out["embeddable"] = json!(true);
        out["durationMs"] = json!(details["duration"]
            .as_str()
            .and_then(milliseconds)
            .unwrap_or_default());
        out["captions"] = json!(details["caption"] == "true");
        if details["contentRating"]["ytRating"] == "ytAgeRestricted" {
            out["explicit"] = json!(true);
        }
        if status["containsSyntheticMedia"] == true {
            out["synthetic"] = json!(true);
        }
    }
    if let Some(index) = snippet["art"].as_u64().or(fallback_art) {
        out["art"] = json!(index);
    }
    Some(out)
}

pub fn run(op: &str, q: &Value) -> Option<Value> {
    let rows = q["rows"].as_array()?;
    if rows.len() > 10 {
        return None;
    }
    let playlist = q["fromPlaylist"] == true;
    let hits = match (op, q["kind"].as_str()?) {
        ("catalogIds", "video") => rows
            .iter()
            .filter_map(|row| video_id(row, playlist).map(Value::from))
            .collect(),
        ("catalogPage", kind @ ("playlist" | "chart")) => rows
            .iter()
            .filter_map(|row| entry(row, kind == "playlist", None))
            .collect(),
        ("catalogPage", "video") => {
            let details = q["details"].as_array()?;
            if details.len() > 10 {
                return None;
            }
            let mut used = Vec::new();
            let mut hits = Vec::new();
            for row in rows {
                let Some(id) = video_id(row, playlist) else {
                    continue;
                };
                if used.contains(&id) {
                    continue;
                }
                used.push(id);
                if let Some(hit) = details
                    .iter()
                    .find(|d| d["id"] == id)
                    .and_then(|data| entry(data, false, row["snippet"]["art"].as_u64()))
                {
                    hits.push(hit);
                }
            }
            hits
        }
        _ => return None,
    };
    Some(Value::Array(hits))
}
