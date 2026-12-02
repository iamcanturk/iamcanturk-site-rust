//! RSS, llms.txt ve site haritası. Site haritası seo-son.mjs gibi sayfaların kendisinden üretilir:
//! hreflang bağlantıları, noindex ve lastmod sayfanın HTML'inden okunur.

use std::sync::LazyLock;

use laravel::prelude::*;
use regex::Regex;
use serde_json::Value;

use crate::http::handlers::{pages, special};
use crate::site::i18n::{LANGS, Lang, url};
use crate::site::seo::abs;
use crate::site::{docs, site};

fn text(body: String, tur: &'static str) -> Response {
    (StatusCode::OK, body).into_response().with_header("content-type", tur)
}

pub fn rss(l: Lang) -> Response {
    text(docs::rss(l), "text/xml; charset=utf-8")
}

pub fn llms(l: Lang) -> Response {
    text(docs::llms(l), "text/plain; charset=utf-8")
}

pub async fn llms_full() -> Response {
    text(docs::llms_full(), "text/plain; charset=utf-8")
}

/// Site haritasına giren bütün sayfaların adresleri (404 hariç, @astrojs/sitemap gibi)
fn sayfalar() -> Vec<(Lang, String, pages::Page)> {
    let st = site();
    let mut v = Vec::new();
    for l in LANGS {
        v.push((l, url::page(l, "home"), special::home_page(l)));
        v.push((l, url::page(l, "blog"), pages::blog(l)));
        v.push((l, url::page(l, "projects"), pages::projects(l)));
        v.push((l, url::page(l, "security"), pages::security(l)));
        v.push((l, url::page(l, "shorts"), pages::shorts(l)));
        v.push((l, url::page(l, "about"), pages::about(l)));
        v.push((l, url::page(l, "contact"), pages::contact(l)));
        v.push((l, if l.tr() { "/linkler/" } else { "/en/links/" }.into(), special::links(l)));
        for p in st.posts(l) {
            v.push((l, url::post(l, &p.slug), pages::post(l, &p.slug)));
            for t in p.tags() {
                let u = url::tag(l, &t);
                if !v.iter().any(|x| x.1 == u) {
                    v.push((l, u, pages::tag(l, &t)));
                }
            }
        }
        for p in st.projects(l) {
            v.push((l, url::project(l, &p.slug), pages::project(l, &p.slug)));
        }
        for c in st.cves(l) {
            v.push((l, url::cve(l, &c.slug), pages::cve(l, &c.slug)));
        }
        for x in st.live_shorts() {
            let id = x["id"].as_str().unwrap_or("");
            v.push((l, url::short(l, id), special::short(l, id)));
        }
    }
    v
}

static ALT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<link rel="alternate" hreflang="([^"]+)" href="([^"]+)">"#).unwrap());
static LD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"<script type="application/ld\+json">([\s\S]*?)</script>"#).unwrap());

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;")
}

fn lastmod(h: &str) -> Option<String> {
    let ld: Value = serde_json::from_str(LD.captures(h)?.get(1)?.as_str()).ok()?;
    ld["@graph"].as_array()?.iter().filter(|x| ["BlogPosting", "TechArticle", "SoftwareSourceCode", "VideoObject"].iter().any(|t| x["@type"] == *t)).find_map(|x| {
        ["dateModified", "datePublished", "uploadDate"].iter().find_map(|k| x[*k].as_str().filter(|s| !s.is_empty())).map(|d| d.chars().take(10).collect())
    })
}

fn urlset() -> laravel::Result<String> {
    let mut urls = Vec::new();
    for (_, path, page) in sayfalar() {
        let Some(h) = page? else { continue };
        if h.contains(r#"<meta name="robots" content="noindex"#) {
            continue;
        }
        let alt: String = ALT.captures_iter(&h).map(|c| format!(r#"<xhtml:link rel="alternate" hreflang="{}" href="{}"/>"#, &c[1], esc(&c[2]))).collect();
        let m = lastmod(&h).map(|d| format!("<lastmod>{d}</lastmod>")).unwrap_or_default();
        urls.push((abs(&path), format!("<url><loc>{}</loc>{m}{alt}</url>", esc(&abs(&path)))));
    }
    urls.sort_by(|a, b| a.0.cmp(&b.0));
    let body: String = urls.into_iter().map(|u| u.1).collect();
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">{body}</urlset>"#
    ))
}

/// /sitemap.xml ve /sitemap-0.xml aynı içerik (tek parça)
pub async fn sitemap() -> laravel::Result<Response> {
    Ok(text(urlset()?, "text/xml; charset=utf-8"))
}

pub async fn sitemap_index() -> Response {
    text(
        r#"<?xml version="1.0" encoding="UTF-8"?><sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><sitemap><loc>https://iamcanturk.dev/sitemap-0.xml</loc></sitemap></sitemapindex>"#.into(),
        "text/xml; charset=utf-8",
    )
}
