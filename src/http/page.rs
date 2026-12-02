//! Sayfa iskeleti: `src/layouts/Base.astro`'nun hesapladığı her şey (başlık, meta, hreflang, JSON-LD,
//! menüdeki işaret) burada hesaplanır, `layouts.base` görünümü sadece yazar.

use std::collections::HashMap;

use laravel::prelude::*;
use laravel::view::Html;
use serde_json::{Map, Value, json};

use crate::site::i18n::{self, Lang, url};
use crate::site::seo::{self, abs};
use crate::site::{self as content};

pub struct Meta {
    pub lang: Lang,
    pub path: String,
    pub page: Option<&'static str>,
    pub title: Option<String>,
    pub head_title: Option<String>,
    pub description: Option<String>,
    pub alt: HashMap<Lang, String>,
    pub og_type: &'static str,
    pub image: Option<String>,
    pub jsonld: Vec<Value>,
    pub buddy: Option<(String, String)>,
    pub md: bool,
    pub noindex: bool,
    pub preload: Option<&'static str>,
    pub bare: bool,
    /// <head> sonuna eklenecek sayfaya özel etiketler (article:*, Vite girişleri)
    pub head: String,
}

impl Meta {
    pub fn new(lang: Lang, path: impl Into<String>) -> Self {
        Meta {
            lang,
            path: path.into(),
            page: None,
            title: None,
            head_title: None,
            description: None,
            alt: HashMap::new(),
            og_type: "website",
            image: None,
            jsonld: Vec::new(),
            buddy: None,
            md: true,
            noindex: false,
            preload: None,
            bare: false,
            head: String::new(),
        }
    }

    /// Her iki dildeki sabit sayfa adresleri
    pub fn pages(mut self, p: &'static str) -> Self {
        self.alt = HashMap::from([(Lang::Tr, url::page(Lang::Tr, p)), (Lang::En, url::page(Lang::En, p))]);
        self
    }

    fn context(&self) -> Value {
        let st = content::site();
        let (l, o) = (self.lang, self.lang.other());
        let t = st.t(l);
        let path = &self.path;
        // Paylaşım görseli: verilmediyse sayfanın kendi görseli (public/og/<yol>.jpg), yoksa genel og.png
        let og_ad = path.trim_matches('/').replace('/', "-");
        let og_ad = if og_ad.is_empty() { "index".to_owned() } else { og_ad };
        let image = self.image.clone().unwrap_or_else(|| {
            if st.root.join("public/og").join(format!("{og_ad}.jpg")).exists() {
                format!("/og/{og_ad}.jpg")
            } else {
                "/og.png".into()
            }
        });
        let full_title = self.head_title.clone().unwrap_or_else(|| match &self.title {
            Some(t) => format!("{t} · Can Türk"),
            None => format!(
                "Can Türk · {}",
                if l.tr() { "Uygulama güvenliği, yazılım ve Pixel Shorts" } else { "Application security, software and Pixel Shorts" }
            ),
        });
        let desc = i18n::kisalt(
            self.description.as_deref().filter(|d| !d.is_empty()).unwrap_or(t["siteDesc"].as_str().unwrap_or("")),
            158,
        );
        let mut alts = self.alt.clone();
        alts.entry(l).or_insert_with(|| path.clone());
        let switch_href = alts.get(&o).cloned().unwrap_or_else(|| url::page(o, "home"));
        let nav: Vec<Value> = ["blog", "shorts", "projects", "security", "about", "contact"]
            .iter()
            .map(|p| json!({ "href": url::page(l, p), "name": t["nav"][p], "current": self.is_current(p) }))
            .collect();
        let tabs: Vec<Value> =
            ["home", "blog", "shorts", "projects"].iter().map(|p| json!({ "key": p, "href": url::page(l, p), "current": self.is_current(p) })).collect();
        let mut graph = vec![seo::website(l), seo::person(l)];
        graph.extend(self.jsonld.iter().cloned());
        let ld = serde_json::to_string(&json!({ "@context": "https://schema.org", "@graph": graph })).unwrap();
        let social: Vec<Value> = seo::social().into_iter().map(|(k, v)| json!({ "k": k, "name": seo::social_name(k), "url": v })).collect();
        json!({
            "lang": l.code(),
            "other": o.code(),
            "T": t,
            "TO": st.t(o),
            "m": {
                "path": path,
                "full_title": full_title,
                "desc": desc,
                "canonical": abs(path),
                "noindex": self.noindex,
                "alt_tr": alts.get(&Lang::Tr).map(|p| abs(p)),
                "alt_en": alts.get(&Lang::En).map(|p| abs(p)),
                "md": if self.md { Some(url::md(path)) } else { None },
                "rss": url::rss(l),
                "llms": url::llms(l),
                "og_type": self.og_type,
                "image": abs(&image),
                "image_alt": self.title.clone().unwrap_or_else(|| full_title.clone()),
                "preload": self.preload,
                "ld": ld,
                "head": self.head,
                "accent": self.page.map(i18n::accent).unwrap_or("blue"),
                "bare": self.bare,
                "home": url::page(l, "home"),
                "nav": nav,
                "tabs": tabs,
                "switch_href": switch_href,
                "social": social,
                "links": if l.tr() { "/linkler/" } else { "/en/links/" },
                "buddy": self.buddy.as_ref().map(|(pose, say)| json!({ "pose": pose, "say": say })),
                "year": content::now().strftime("%Y").to_string(),
            }
        })
    }

    fn is_current(&self, p: &str) -> bool {
        if p == "home" {
            return self.path == url::page(self.lang, "home");
        }
        self.path.starts_with(&url::page(self.lang, p)) || self.page == Some(p)
    }
}

/// Görünümü iskeletle birlikte işler, seo-son düzeltmelerini uygular.
pub fn render(view_name: &str, meta: Meta, data: Value) -> laravel::Result<Html> {
    Ok(Html::raw(render_string(view_name, meta, data)?))
}

pub fn render_string(view_name: &str, meta: Meta, data: Value) -> laravel::Result<String> {
    let mut ctx: Map<String, Value> = match meta.context() {
        Value::Object(m) => m,
        _ => unreachable!(),
    };
    if let Value::Object(d) = data {
        ctx.extend(d);
    }
    let html = view(view_name, Value::Object(ctx)).render()?.into_string();
    Ok(seo::seo_son(&html))
}
