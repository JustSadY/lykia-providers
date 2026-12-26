//! Convert anonymous catalogue metadata into display rows. Image references
//! are local indices. This module does not fetch resources or construct URLs.
use serde_json::{json, Value};

const SEARCH: &str =
    "/tabbedSearchResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents";
const SINGLE: &str =
    "/singleColumnBrowseResultsRenderer/tabs/0/tabRenderer/content/sectionListRenderer/contents";
const DOUBLE: &str =
    "/twoColumnBrowseResultsRenderer/secondaryContents/sectionListRenderer/contents";

fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn label(run: &Value) -> String {
    run["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect()
}

fn phrase(runs: &[Value]) -> String {
    runs.iter()
        .filter_map(|v| v["text"].as_str())
        .flat_map(str::chars)
        .filter(|c| !c.is_control())
        .take(120)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn duration(raw: &str) -> Option<u64> {
    let mut count = 0;
    let mut seconds = 0;
    for piece in raw.split(':') {
        let n = piece.parse::<u64>().ok()?;
        if count == 3 || n > if count == 0 { 999 } else { 59 } {
            return None;
        }
        seconds = 60 * seconds + n;
        count += 1;
    }
    (count >= 2 && seconds <= 86400).then_some(seconds * 1000)
}

fn explicit(badges: &Value) -> bool {
    list(badges)
        .iter()
        .any(|b| b["musicInlineBadgeRenderer"]["icon"]["iconType"] == "MUSIC_EXPLICIT_BADGE")
}

fn browse_id(row: &Value) -> Option<&str> {
    row["navigationEndpoint"]["browseEndpoint"]["browseId"].as_str()
}

fn column(renderer: &Value, index: usize) -> &[Value] {
    list(
        &renderer["flexColumns"][index]["musicResponsiveListItemFlexColumnRenderer"]["text"]
            ["runs"],
    )
}

fn recording(row: &Value, song: bool) -> Option<Value> {
    let r = &row["musicResponsiveListItemRenderer"];
    if r["musicItemRendererDisplayPolicy"] == "MUSIC_ITEM_RENDERER_DISPLAY_POLICY_GREY_OUT" {
        return None;
    }
    let id = r["playlistItemData"]["videoId"].as_str().or_else(|| {
        r.pointer("/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId")?.as_str()
    })?;
    let title = label(column(r, 0).first()?);
    let info = column(r, 1);
    let mut fields =
        info.split(|run| matches!(run["text"].as_str().map(str::trim), Some("•" | "·")));
    let artists = fields.next()?;
    let album = match (song, fields.next(), fields.next()) {
        (true, Some(name), Some(_)) => phrase(name),
        _ => String::new(),
    };
    let others: Vec<_> = artists
        .iter()
        .filter(|v| v["navigationEndpoint"].is_object())
        .take(32)
        .map(label)
        .collect();
    let ms = info
        .last()
        .and_then(|run| run["text"].as_str())
        .and_then(duration)
        .or_else(|| {
            duration(
                r.pointer(
                    "/fixedColumns/0/musicResponsiveListItemFixedColumnRenderer/text/runs/0/text",
                )?
                .as_str()?,
            )
        })
        .unwrap_or_default();
    Some(
        json!({"id":id,"title":title,"artist":phrase(artists),"album":album,
        "otherArtists":others,"durationMs":ms,"explicit":explicit(&r["badges"]),"cover":r["cover"]}),
    )
}

fn year(details: &[Value]) -> Option<&str> {
    details
        .iter()
        .filter_map(|v| v["text"].as_str())
        .find(|s| s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
}

fn container(row: &Value, kind: &str) -> Option<Value> {
    let r = &row["musicResponsiveListItemRenderer"];
    let title = label(column(r, 0).first()?);
    let details = column(r, 1);
    let names: Vec<_> = details
        .iter()
        .filter(|v| {
            browse_id(v).is_some_and(|id| {
                id.starts_with("UC")
                    && id.len() == 24
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            })
        })
        .take(10)
        .map(label)
        .collect();
    let artist = match kind {
        "artist" => String::new(),
        "playlist" if names.is_empty() => details.first().map(label).unwrap_or_default(),
        _ => names.join(", "),
    };
    Some(
        json!({"id":browse_id(r)?,"title":title,"artist":artist,"otherArtists":names,
        "year":year(details),"cover":r["cover"]}),
    )
}

fn search(data: &Value, kind: &str) -> Option<Value> {
    let sections = data.pointer(SEARCH)?.as_array()?;
    let rows = sections
        .iter()
        .flat_map(|s| list(&s["musicShelfRenderer"]["contents"]));
    Some(
        rows.filter_map(|row| match kind {
            "track" | "video" => recording(row, kind == "track"),
            "artist" | "album" | "playlist" => container(row, kind),
            _ => None,
        })
        .take(100)
        .collect(),
    )
}

fn suggestions(data: &Value) -> Value {
    let mut queries = vec![];
    for section in list(data).iter().take(5) {
        let rows = section["sectionListRenderer"]["contents"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_else(|| std::slice::from_ref(section));
        for shelf in rows.iter().take(4) {
            for key in ["searchSuggestionsSectionRenderer", "musicShelfRenderer"] {
                for row in list(&shelf[key]["contents"]).iter().take(12) {
                    let r = &row["searchSuggestionRenderer"];
                    let query = match r["navigationEndpoint"]["searchEndpoint"]["query"].as_str() {
                        Some(q) => q.to_owned(),
                        None => list(&r["suggestion"]["runs"])
                            .iter()
                            .filter_map(|v| v["text"].as_str())
                            .collect(),
                    };
                    let query = query.trim();
                    if !query.is_empty() && query.chars().count() <= 160 {
                        queries.push(json!(query));
                    }
                }
            }
        }
    }
    Value::Array(queries)
}

fn carousels(data: &Value) -> impl Iterator<Item = &[Value]> {
    data.pointer(SINGLE)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| list(&s["musicCarouselShelfRenderer"]["contents"]))
}

fn releases(data: &Value) -> Value {
    carousels(data)
        .flatten()
        .filter_map(|row| {
            let r = &row["musicTwoRowItemRenderer"];
            let details = list(&r["subtitle"]["runs"]);
            Some(
                json!({"id":browse_id(r)?,"title":label(&r["title"]["runs"][0]),
            "year":year(details),"cover":r["cover"]}),
            )
        })
        .take(150)
        .collect()
}

fn recordings(data: &Value) -> Option<Value> {
    let sections = data
        .pointer(DOUBLE)
        .or_else(|| data.pointer(SINGLE))?
        .as_array()?;
    Some(
        sections
            .iter()
            .filter_map(|s| {
                s["musicShelfRenderer"]["contents"]
                    .as_array()
                    .or_else(|| s["musicPlaylistShelfRenderer"]["contents"].as_array())
            })
            .flatten()
            .filter_map(|row| recording(row, true))
            .take(150)
            .collect(),
    )
}

fn tile(row: &Value) -> Option<(&'static str, Value)> {
    let r = &row["musicTwoRowItemRenderer"];
    let (key, id) = match r["navigationEndpoint"]["watchEndpoint"]["videoId"].as_str() {
        Some(id) => ("videos", id),
        None => ("releases", r.pointer("/thumbnailOverlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchPlaylistEndpoint/playlistId")?.as_str()?),
    };
    let parts = r["subtitle"]["runs"].as_array()?;
    let artist = parts
        .iter()
        .find(|v| browse_id(v).is_some())
        .or_else(|| parts.get(if key == "releases" { 2 } else { 0 }))
        .map(label)
        .unwrap_or_default();
    let mut out = json!({"id":id,"title":label(&r["title"]["runs"][0]),"artist":artist,
        "explicit":explicit(&r["subtitleBadges"]),"cover":r["cover"]});
    if key == "releases" {
        out["format"] = json!(label(parts.first()?));
    }
    Some((key, out))
}

fn ranked(row: &Value, position: usize) -> Option<Value> {
    let mut out = recording(row, false)?;
    let index = &row["musicResponsiveListItemRenderer"]["customIndexColumn"]
        ["musicCustomIndexColumnRenderer"];
    let rank = index["text"]["runs"][0]["text"]
        .as_str()
        .and_then(|n| n.parse::<u32>().ok())
        .unwrap_or(position as u32 + 1);
    out["rank"] = json!(rank);
    out["change"] = match index["icon"]["iconType"].as_str() {
        Some("ARROW_DROP_UP") => json!("up"),
        Some("ARROW_DROP_DOWN") => json!("down"),
        Some("ARROW_CHART_NEUTRAL") => json!("same"),
        _ => Value::Null,
    };
    Some(out)
}

fn explore(data: &Value) -> Value {
    let mut out = json!({"releases":[],"videos":[],"moods":[],"trending":[],"top":[]});
    for carousel in carousels(data) {
        for (i, row) in carousel.iter().take(60).enumerate() {
            let (key, value) = if let Some(run) =
                row.pointer("/musicNavigationButtonRenderer/buttonText/runs/0")
            {
                ("moods", json!(label(run)))
            } else if let Some(tile) = tile(row) {
                tile
            } else if let Some(track) = ranked(row, i) {
                (
                    if track["change"].is_null() {
                        "trending"
                    } else {
                        "top"
                    },
                    track,
                )
            } else {
                continue;
            };
            let rows = out[key].as_array_mut().unwrap();
            if rows.len() < 150 {
                rows.push(value);
            }
        }
    }
    out
}

pub fn run(op: &str, q: &Value) -> Option<Value> {
    let data = &q["contents"];
    match op {
        "guestSearch" => search(data, q["kind"].as_str()?),
        "guestSuggestions" => Some(suggestions(data)),
        "guestReleases" => Some(releases(data)),
        "guestRecordings" => recordings(data),
        "guestExplore" => Some(explore(data)),
        "guestCharts" => Some(
            carousels(data)
                .flatten()
                .filter_map(|row| browse_id(&row["musicTwoRowItemRenderer"]))
                .filter(|id| id.starts_with("VLPL"))
                .map(Value::from)
                .collect(),
        ),
        "guestRanking" => {
            let rows = data
                .pointer(DOUBLE)?
                .get(0)?
                .get("musicPlaylistShelfRenderer")?
                .get("contents")?
                .as_array()?;
            Some(
                rows.iter()
                    .enumerate()
                    .filter_map(|(i, row)| ranked(row, i))
                    .take(150)
                    .collect(),
            )
        }
        _ => None,
    }
}
