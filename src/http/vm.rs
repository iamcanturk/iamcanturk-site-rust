//! Şablonların okuduğu hazır veriler: adresler ve biçimlenmiş tarihler Rust'ta hesaplanır.

use serde_json::{Value, json};

use crate::site::i18n::{self, Lang, etiket_adi, fmt, js_num, rakam, sev_cls, url};
use crate::site::seo::social;
use crate::site::{Entry, iso, parse_date, short_text, site};

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

pub fn post(l: Lang, p: &Entry) -> Value {
    let t = site().t(l);
    let date = p.date.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    json!({
        "href": url::post(l, &p.slug),
        "title": p.str("title"),
        "description": p.str("description"),
        "iso": iso(date),
        "short": fmt::short(l, date),
        "long": fmt::long(l, date),
        "year": i18n::parts(date).0,
        "read": i18n::tf(&t["readMin"], &[i18n::okuma_suresi(&p.body).to_string()]),
        "tags": p.tags().iter().map(|x| json!({ "slug": x, "name": etiket_adi(x), "href": url::tag(l, x) })).collect::<Vec<_>>(),
    })
}

pub fn project(l: Lang, p: &Entry) -> Value {
    let mut v = p.data.clone();
    v["href"] = json!(url::project(l, &p.slug));
    v
}

pub fn cve(l: Lang, c: &Entry) -> Value {
    let t = site().t(l);
    let cvss = c.data["cvss"].as_f64().unwrap_or(0.0);
    let mut v = c.data.clone();
    let date = c.date.unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    v["href"] = json!(url::cve(l, &c.slug));
    v["cls"] = json!(sev_cls(c.str("severity")));
    v["sev"] = t["sev"][c.str("severity")].clone();
    v["cvss"] = json!(js_num(cvss));
    v["cvss_fixed"] = json!(format!("{cvss:.1}"));
    v["cvss_num"] = json!(fmt::num(l, cvss));
    v["month"] = json!(fmt::month(l, date));
    v
}

pub fn short(l: Lang, x: &Value) -> Value {
    let t = site().t(l);
    let tx = short_text(x, l);
    let kind = s(&x["kind"]);
    let title = tx["title"].as_array().map(|a| a.iter().map(s).collect::<Vec<_>>().join(" ")).unwrap_or_default();
    let date = parse_date(s(&x["date"]));
    json!({
        "id": x["id"],
        "href": url::short(l, s(&x["id"])),
        "poster": x["poster"],
        "no": x["no"],
        "no2": format!("{:02}", x["no"].as_i64().unwrap_or(0)),
        "short": fmt::short(l, date),
        "long": fmt::long(l, date),
        "kind": t["kinds"][kind].as_str().unwrap_or(kind),
        "title": title,
        "title_html": rakam(&title),
        "hook": tx["hook"],
        "text": tx,
    })
}

/// "Beni takip et" alanı: hesabı belli olan platformlar bağlantı, olmayanlar "yakında"
pub fn social_items() -> Vec<Value> {
    let h = &site().social;
    let links: std::collections::HashMap<_, _> = social().into_iter().collect();
    let handle = |k: &str, at: bool| {
        let v = s(&h[k]);
        if v.is_empty() { Value::Null } else if at { json!(format!("@{v}")) } else { json!(v) }
    };
    [
        ("x", "X", "#5b74ff", true, "M0 0h2v1h1v1h1v1h1V2h1V1h1V0h1v1H7v1H6v1H5v1h1v1h1v1h1v2H6V7H5V6H4V5H3v1H2v1H1v1H0V7h1V6h1V5h1V4H2V3H1V2H0z"),
        ("instagram", "Instagram", "#b04dff", true, "M1 0h6v1h1v6H7v1H1V7H0V1h1zm0 1v6h6V1zm2 1h2v1h1v2H5v1H3V5H2V3h1zm3-1h1v1H6z"),
        ("tiktok", "TikTok", "#ff3d71", true, "M4 0h2v1h1v1h1v2H6v3H5v1H2V7H1V5h1V4h2zM2 5v2h2V5z"),
        ("youtube", "YouTube", "#ff4d4d", true, "M1 1h6v1h1v4H7v1H1V6H0V2h1zM3 2v4h1V5h1V3H4V2z"),
        ("linkedin", "LinkedIn", "#2f8fff", false, "M0 0h8v8H0zm1 3v4h1V3zm0-2v1h1V1zm2 2v4h1V5h1v2h1V4H5V3z"),
        ("github", "GitHub", "#1fb86a", false, "M2 0h4v1h1v1h1v4H7v1H6v1H5V6H3v2H2V7H1V6H0V2h1V1h1z"),
    ]
    .into_iter()
    .map(|(k, name, color, at, icon)| {
        json!({ "k": k, "name": name, "color": color, "icon": icon, "handle": handle(k, at), "url": links.get(k) })
    })
    .collect()
}
