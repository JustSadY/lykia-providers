//! Spotify catalogue records in, display metadata out. Image handles are
//! opaque indices supplied by the host, never remote or signed URLs.
use serde_json::{json, Value};

fn label(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_default()
        .trim()
        .chars()
        .filter(|ch| !ch.is_control())
        .take(120)
        .collect()
}

fn entry(kind: &str, data: &Value, parent_art: Option<u64>) -> Option<Value> {
    let id = data["id"].as_str()?;
    if data["type"] != kind || id.len() != 22 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    let title = label(&data["name"]);
    let song = kind == "track";
    if title.is_empty() || song && data["is_local"] == true {
        return None;
    }
    let artists = data["artists"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let artist = if kind == "playlist" {
        label(&data["owner"]["display_name"])
    } else {
        artists
            .first()
            .map(|a| label(&a["name"]))
            .unwrap_or_default()
    };
    let mut out = json!({
        "title": title,
        "artist": artist,
        "url": format!("https://open.spotify.com/{kind}/{id}"),
        "embeddable": data["is_playable"] != false
    });
    if artists.len() > 1 {
        let names: Vec<_> = artists.iter().map(|a| label(&a["name"])).collect();
        out["credits"] = json!(names
            .iter()
            .take(30)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>());
        out["otherArtists"] = json!(&names[1..]);
    }
    if data["explicit"] == true || data["restrictions"]["reason"] == "explicit" {
        out["explicit"] = json!(true);
    }
    let release = if song { &data["album"] } else { data };
    if let Some(year) = release["release_date"]
        .as_str()
        .and_then(|s| s.trim().get(..4))
        .filter(|y| y.bytes().all(|b| b.is_ascii_digit()))
    {
        out["year"] = json!(year);
    }
    if song {
        out["album"] = json!(label(&release["name"]));
        out["durationMs"] = json!(data["duration_ms"]
            .as_u64()
            .unwrap_or_default()
            .min(86_400_000));
        out["isrc"] = json!(label(&data["external_ids"]["isrc"]));
    } else if kind == "album" {
        out["trackCount"] = json!(data["total_tracks"].as_u64());
    }
    if let Some(index) = release["art"]
        .as_u64()
        .or(if song { parent_art } else { None })
    {
        out["art"] = json!(index);
    }
    Some(out)
}

pub fn run(op: &str, q: &Value) -> Option<Value> {
    let kind = q["kind"].as_str()?;
    let rows = q["rows"].as_array()?;
    if op != "catalogPage"
        || !matches!(kind, "artist" | "album" | "track" | "playlist")
        || rows.len() > 10
    {
        return None;
    }
    let parent_art = q["parentArt"].as_u64();
    let hits = rows
        .iter()
        .filter_map(|data| entry(kind, data, parent_art))
        .collect();
    Some(Value::Array(hits))
}
