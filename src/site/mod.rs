//! Sitenin bütün içeriği: Markdown koleksiyonları, Pixel Shorts, sözlükler.
//! Açılışta bir kez okunur ve bellekte durur. Astro'daki `src/lib/content.ts` karşılığı.

pub mod docs;
pub mod i18n;
pub mod markdown;
pub mod seo;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use jiff::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

pub use i18n::{Lang, LANGS};

/// Markdown koleksiyonundaki bir kayıt (yazı, proje ya da CVE).
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    /// "tr/dockerima-bir-doktor-yazdim"
    pub id: String,
    pub slug: String,
    pub lang: Lang,
    /// Ham Markdown gövdesi (frontmatter hariç)
    pub body: String,
    /// Gövdenin HTML'i
    pub html: String,
    pub headings: Vec<markdown::Heading>,
    /// Frontmatter, olduğu gibi
    pub data: Value,
    pub date: Option<Timestamp>,
}

impl Entry {
    pub fn str(&self, key: &str) -> &str {
        self.data.get(key).and_then(Value::as_str).unwrap_or("")
    }
    pub fn tags(&self) -> Vec<String> {
        self.data
            .get("tags")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|t| t.as_str().map(str::to_owned)).collect())
            .unwrap_or_default()
    }
}

pub struct Site {
    pub yazilar: Vec<Entry>,
    pub projeler: Vec<Entry>,
    pub guvenlik: Vec<Entry>,
    /// shorts.json, tarih sırasıyla (eskiden yeniye)
    pub shorts: Vec<Value>,
    pub ui: Value,
    pub about: Value,
    pub social: Value,
    pub root: PathBuf,
}

static SITE: OnceLock<Site> = OnceLock::new();

/// İçerik kökü: `APP_BASE_PATH` (Laravel'in temel dizini) ya da çalışma dizini.
fn root() -> PathBuf {
    std::env::var_os("APP_BASE_PATH").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

pub fn site() -> &'static Site {
    SITE.get_or_init(|| Site::load(&root()).unwrap_or_else(|e| panic!("içerik okunamadı: {e}")))
}

impl Site {
    pub fn load(root: &Path) -> Result<Site, String> {
        let c = root.join("content");
        let read_json = |p: &str| -> Result<Value, String> {
            let s = std::fs::read_to_string(c.join(p)).map_err(|e| format!("{p}: {e}"))?;
            serde_json::from_str(&s).map_err(|e| format!("{p}: {e}"))
        };
        let mut yazilar = collection(&c.join("yazilar"))?;
        yazilar.retain(|p| !p.data.get("draft").and_then(Value::as_bool).unwrap_or(false));
        yazilar.sort_by_key(|e| std::cmp::Reverse(e.date));
        let mut projeler = collection(&c.join("projeler"))?;
        projeler.sort_by_key(|p| p.data["order"].as_i64().unwrap_or(0));
        let mut guvenlik = collection(&c.join("guvenlik"))?;
        guvenlik.sort_by(|a, b| {
            b.date.cmp(&a.date).then(
                b.data["cvss"].as_f64().unwrap_or(0.0).total_cmp(&a.data["cvss"].as_f64().unwrap_or(0.0)),
            )
        });
        let mut shorts = match read_json("data/shorts.json")? {
            Value::Array(a) => a,
            _ => return Err("shorts.json dizi değil".into()),
        };
        // Astro koleksiyonu kimliğe göre sıralı verir, sonra tarihe göre kararlı sıralanır (aynı gün: kimlik sırası)
        shorts.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
        shorts.sort_by_key(|s| parse_date(s["date"].as_str().unwrap_or("")));
        Ok(Site {
            yazilar,
            projeler,
            guvenlik,
            shorts,
            ui: read_json("data/ui.json")?,
            about: read_json("data/hakkimda.json")?,
            social: read_json("data/sosyal.json")?,
            root: root.to_path_buf(),
        })
    }

    pub fn t(&self, l: Lang) -> &Value {
        &self.ui[l.code()]
    }

    pub fn posts(&self, l: Lang) -> Vec<&Entry> {
        self.yazilar.iter().filter(|p| p.lang == l).collect()
    }
    pub fn projects(&self, l: Lang) -> Vec<&Entry> {
        self.projeler.iter().filter(|p| p.lang == l).collect()
    }
    pub fn cves(&self, l: Lang) -> Vec<&Entry> {
        self.guvenlik.iter().filter(|p| p.lang == l).collect()
    }

    /// Yayın saati gelmiş bölümler. Saati gelmeyen bölüm sitede hiçbir yerde görünmez.
    pub fn live_shorts(&self) -> Vec<&Value> {
        let now = now();
        self.shorts.iter().filter(|s| yayin_ani(s) <= now).collect()
    }

    /// Aynı `key` ile eşleşen dil sürümlerinin adresleri
    pub fn alternates(&self, coll: &str, e: &Entry) -> HashMap<Lang, String> {
        type Adres = fn(Lang, &str) -> String;
        let (list, build): (&[Entry], Adres) = match coll {
            "yazilar" => (&self.yazilar, i18n::url::post),
            "projeler" => (&self.projeler, i18n::url::project),
            _ => (&self.guvenlik, i18n::url::cve),
        };
        let mut out = HashMap::from([(e.lang, build(e.lang, &e.slug))]);
        let key = e.str("key");
        if !key.is_empty() {
            for x in list.iter().filter(|x| x.str("key") == key && x.lang != e.lang) {
                out.insert(x.lang, build(x.lang, &x.slug));
            }
        }
        out
    }
}

/// Şu anki zaman. `laravel::now()` testlerde ileri/geri alınabilir.
pub fn now() -> Timestamp {
    laravel::now().timestamp()
}

/// Bölüm sosyal medyada paylaşılacağı anda (yayin) sitede de açılır
pub fn yayin_ani(s: &Value) -> Timestamp {
    parse_date(s["yayin"].as_str().or(s["date"].as_str()).unwrap_or(""))
}

/// `z.coerce.date()` gibi: tam zaman damgası ya da sadece tarih (UTC gece yarısı).
pub fn parse_date(s: &str) -> Timestamp {
    if let Ok(t) = s.parse::<Timestamp>() {
        return t;
    }
    s.parse::<jiff::civil::Date>()
        .ok()
        .and_then(|d| d.in_tz("UTC").ok())
        .map(|z| z.timestamp())
        .unwrap_or(Timestamp::UNIX_EPOCH)
}

/// JavaScript `toISOString()` biçimi: 2026-08-14T13:58:27.000Z
pub fn iso(t: Timestamp) -> String {
    t.strftime("%Y-%m-%dT%H:%M:%S.%3fZ").to_string()
}

fn collection(dir: &Path) -> Result<Vec<Entry>, String> {
    let mut out = Vec::new();
    for l in LANGS {
        let d = dir.join(l.code());
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut files: Vec<_> = rd.filter_map(Result::ok).map(|e| e.path()).collect();
        files.sort();
        for f in files.into_iter().filter(|f| f.extension().is_some_and(|x| x == "md")) {
            let raw = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
            let (fm, body) = split_frontmatter(&raw).ok_or_else(|| format!("{}: frontmatter yok", f.display()))?;
            let yaml: serde_yaml::Value = serde_yaml::from_str(fm).map_err(|e| format!("{}: {e}", f.display()))?;
            let data = serde_json::to_value(yaml).map_err(|e| e.to_string())?;
            let slug = f.file_stem().unwrap().to_string_lossy().into_owned();
            let rendered = markdown::render(body);
            let date = data.get("date").and_then(Value::as_str).map(parse_date);
            out.push(Entry {
                id: format!("{}/{slug}", l.code()),
                slug,
                lang: l,
                body: body.to_owned(),
                html: rendered.html,
                headings: rendered.headings,
                data,
                date,
            });
        }
    }
    Ok(out)
}

fn split_frontmatter(raw: &str) -> Option<(&str, &str)> {
    let rest = raw.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let body = &rest[end + 4..];
    // Astro'nun `body`si: frontmatter'dan sonrası, iki uçtan kırpılmış (content-entry-type.js: `parsed.content.trim()`)
    Some((&rest[..end], body.trim()))
}

/// Pixel Shorts metni istenen dilde (İngilizce yoksa Türkçe). `shortText` karşılığı.
pub fn short_text(s: &Value, l: Lang) -> Value {
    let e = if l == Lang::En { s.get("en").filter(|v| v.is_object()) } else { None };
    let pick = |k: &str| e.and_then(|e| e.get(k)).filter(|v| !v.is_null()).unwrap_or(&s[k]).clone();
    let captions = match e.and_then(|e| e["captions"].as_array()).filter(|a| !a.is_empty()) {
        Some(a) => Value::Array(a.clone()),
        None => s["scenes"].as_array().map(|a| a.iter().map(|x| x["caption"].clone()).collect()).unwrap_or_default(),
    };
    json!({
        "title": pick("title"),
        "subtitle": pick("subtitle"),
        "hook": pick("hook"),
        "desc": e.map(|e| e.get("desc").cloned().unwrap_or(json!(""))).unwrap_or_else(|| s["desc"].clone()),
        "why": match e { Some(e) => e.get("why").cloned().unwrap_or(Value::Null), None => s.get("why").cloned().unwrap_or(Value::Null) },
        "ozet": match e { Some(e) => e.get("ozet").cloned().unwrap_or(Value::Null), None => s.get("ozet").cloned().unwrap_or(Value::Null) },
        // bölümün Türkçe teknik yazısı (site yolu); İngilizce sayfada gösterilmez
        "yazi": if e.is_some() { Value::Null } else { s.get("yazi").cloned().unwrap_or(Value::Null) },
        "captions": captions,
        "says": s["scenes"].as_array().map(|a| a.iter().map(|x| x["say"].clone()).collect::<Vec<_>>()).unwrap_or_default(),
        // zod varsayılanı: İngilizce varsa onun listesi (yoksa boş), yoksa Türkçe liste
        "checklist": e.map(|e| e.get("checklist").cloned().unwrap_or(json!([]))).unwrap_or_else(|| s.get("checklist").cloned().unwrap_or(json!([]))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tarih_ayrimi_astro_ile_ayni() {
        assert_eq!(iso(parse_date("2026-03-01")), "2026-03-01T00:00:00.000Z");
        assert_eq!(iso(parse_date("2026-08-14T16:58:27+03:00")), "2026-08-14T13:58:27.000Z");
    }

    #[test]
    fn frontmatter_ayrilir() {
        let (fm, body) = split_frontmatter("---\na: 1\n---\n\nmetin\n").unwrap();
        assert_eq!(fm, "a: 1");
        assert_eq!(body, "metin"); // Astro: parsed.content.trim()
    }
}
