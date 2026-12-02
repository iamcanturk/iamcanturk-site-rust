//! İki dil: Türkçe kökte (eski adresler korunur), İngilizce /en/ altında. `src/i18n.ts` karşılığı.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Tr,
    En,
}

pub const LANGS: [Lang; 2] = [Lang::Tr, Lang::En];

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Tr => "tr",
            Lang::En => "en",
        }
    }
    pub fn other(self) -> Lang {
        match self {
            Lang::Tr => Lang::En,
            Lang::En => Lang::Tr,
        }
    }
    pub fn tr(self) -> bool {
        self == Lang::Tr
    }
}

/// Bölümler (menüde işaretlenir, vurgu rengi buradan gelir)
pub const PAGES: [&str; 7] = ["home", "blog", "shorts", "projects", "security", "about", "contact"];

pub mod url {
    use super::Lang;

    pub fn page(l: Lang, p: &str) -> String {
        let (tr, en) = match p {
            "home" => ("/", "/en/"),
            "blog" => ("/yazilar/", "/en/writing/"),
            "shorts" => ("/shorts/", "/en/shorts/"),
            "projects" => ("/projeler/", "/en/projects/"),
            "security" => ("/guvenlik/", "/en/security/"),
            "about" => ("/hakkimda/", "/en/about/"),
            "contact" => ("/iletisim/", "/en/contact/"),
            _ => panic!("bilinmeyen sayfa: {p}"),
        };
        if l.tr() { tr } else { en }.to_owned()
    }
    pub fn post(l: Lang, slug: &str) -> String {
        if l.tr() { format!("/{slug}/") } else { format!("/en/{slug}/") }
    }
    pub fn tag(l: Lang, t: &str) -> String {
        if l.tr() { format!("/etiket/{t}/") } else { format!("/en/tag/{t}/") }
    }
    pub fn project(l: Lang, slug: &str) -> String {
        if l.tr() { format!("/proje/{slug}/") } else { format!("/en/proje/{slug}/") }
    }
    pub fn cve(l: Lang, slug: &str) -> String {
        if l.tr() { format!("/guvenlik/{slug}/") } else { format!("/en/security/{slug}/") }
    }
    pub fn short(l: Lang, slug: &str) -> String {
        if l.tr() { format!("/shorts/{slug}/") } else { format!("/en/shorts/{slug}/") }
    }
    pub fn rss(l: Lang) -> &'static str {
        if l.tr() { "/rss.xml" } else { "/en/rss.xml" }
    }
    pub fn llms(l: Lang) -> &'static str {
        if l.tr() { "/llms.txt" } else { "/en/llms.txt" }
    }
    /// Her sayfanın sade metin sürümü: adresin sonundaki "/" yerine ".md"
    pub fn md(path: &str) -> String {
        match path {
            "/" => "/index.md".into(),
            "/en/" => "/en/index.md".into(),
            p => format!("{}.md", p.trim_end_matches('/')),
        }
    }
}

pub fn accent(page: &str) -> &'static str {
    match page {
        "shorts" => "gold",
        "projects" => "green",
        "security" => "red",
        "about" => "violet",
        _ => "blue",
    }
}

const MONTHS_TR: [&str; 12] =
    ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
const MONTHS_EN: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

/// Tarihler İstanbul saatine göre gösterilir
pub fn parts(t: Timestamp) -> (i16, usize, i8) {
    let z = t.to_zoned_datetime(TimeZone::get("Europe/Istanbul").expect("tzdb"));
    (z.year(), z.month() as usize - 1, z.day())
}

fn month(l: Lang, m: usize) -> &'static str {
    if l.tr() { MONTHS_TR[m] } else { MONTHS_EN[m] }
}

pub mod fmt {
    use super::*;

    pub fn short(l: Lang, t: Timestamp) -> String {
        let (_, m, d) = parts(t);
        let mm: String = super::month(l, m).chars().take(3).collect();
        if l.tr() { format!("{d} {mm}") } else { format!("{mm} {d}") }
    }
    pub fn long(l: Lang, t: Timestamp) -> String {
        let (y, m, d) = parts(t);
        if l.tr() { format!("{d} {} {y}", MONTHS_TR[m]) } else { format!("{} {d}, {y}", MONTHS_EN[m]) }
    }
    pub fn month(l: Lang, t: Timestamp) -> String {
        let (y, m, _) = parts(t);
        format!("{} {y}", super::month(l, m))
    }
    /// JavaScript `String(n)`: tam sayıda nokta yok, Türkçede ondalık virgül
    pub fn num(l: Lang, n: f64) -> String {
        let s = js_num(n);
        if l.tr() { s.replace('.', ",") } else { s }
    }
}

/// JavaScript sayı yazımı (7.6 → "7.6", 7 → "7")
pub fn js_num(n: f64) -> String {
    if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{n}") }
}

/// Sözlükteki "{0} yazı" biçimli metni doldurur; { one, other } ise 1 için tekil seçilir.
pub fn tf(v: &Value, args: &[String]) -> String {
    let s = match v {
        Value::Object(o) => {
            let key = if args.first().is_some_and(|a| a == "1") { "one" } else { "other" };
            o.get(key).and_then(Value::as_str).unwrap_or("")
        }
        v => v.as_str().unwrap_or(""),
    };
    args.iter().enumerate().fold(s.to_owned(), |acc, (i, a)| acc.replace(&format!("{{{i}}}"), a))
}

/// Etiket adresleri ASCII (eski WordPress adresleriyle aynı); görünen adlar Türkçe karakterli
pub fn etiket_adi(t: &str) -> String {
    match t {
        "acik-kaynak" => "açık kaynak".into(),
        "dusunce" => "düşünce".into(),
        "guvenlik" => "güvenlik".into(),
        "yapay-zeka" => "yapay zekâ".into(),
        t => t.replace('-', " "),
    }
}

pub fn sev_cls(s: &str) -> &'static str {
    match s {
        "kritik" => "crit",
        "yuksek" => "high",
        "orta" => "med",
        _ => "low",
    }
}

/// Okuma süresi (dakikada ~200 kelime), kod blokları sayılmaz
pub fn okuma_suresi(body: &str) -> i64 {
    let mut words = 0usize;
    let mut rest = body;
    while let Some(i) = rest.find("```") {
        words += rest[..i].split_whitespace().count();
        match rest[i + 3..].find("```") {
            Some(j) => rest = &rest[i + 3 + j + 3..],
            None => {
                rest = &rest[i..];
                break;
            }
        }
    }
    words += rest.split_whitespace().count();
    ((words as f64 / 200.0).round() as i64).max(1)
}

/// Metni meta açıklaması boyuna indirir (158 karakter)
pub fn kisalt(s: &str, n: usize) -> String {
    if s.encode_utf16().count() <= n {
        return s.to_owned();
    }
    let mut cut = String::new();
    let mut units = 0;
    for c in s.chars() {
        units += c.len_utf16();
        if units > n - 1 {
            break;
        }
        cut.push(c);
    }
    // sondaki yarım kelime atılır: /\s+\S*$/
    let trimmed = match cut.rfind(char::is_whitespace) {
        Some(i) if !cut[i..].trim_start().contains(char::is_whitespace) => {
            cut[..i].trim_end_matches(char::is_whitespace).to_owned()
        }
        _ => cut,
    };
    trimmed + "…"
}

/// JavaScript `encodeURIComponent`
pub fn encode_uri_component(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' => {
                (b as char).to_string()
            }
            b => format!("%{b:02X}"),
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Video altyazısındaki *vurgu* işaretini <b>'ye çevirir
pub fn vurgu(s: &str) -> String {
    let re = regex::Regex::new(r"\*([^*]+)\*").unwrap();
    re.replace_all(&esc(s), "<b>$1</b>").into_owned()
}

pub fn duz(s: &str) -> String {
    s.replace('*', "")
}

/// Piksel yazı tipinde rakamlar harfe benziyor (5 → S); rakamları terminal yazı tipine alır
pub fn rakam(s: &str) -> String {
    let re = regex::Regex::new(r"\d+").unwrap();
    re.replace_all(&esc(s), r#"<span class="dg">$0</span>"#).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kisalt_kelime_ortasinda_kesmez() {
        let s = "a".repeat(150) + " bir iki uc dort";
        let k = kisalt(&s, 158);
        assert!(k.ends_with('…'));
        assert!(k.chars().count() <= 158);
        assert_eq!(k, "a".repeat(150) + " bir…");
        assert_eq!(kisalt("kısa", 158), "kısa");
    }

    #[test]
    fn okuma_suresi_kodu_saymaz() {
        let s = format!("{}\n```\n{}\n```\n", "kelime ".repeat(300), "kod ".repeat(1000));
        assert_eq!(okuma_suresi(&s), 2);
        assert_eq!(okuma_suresi(""), 1);
    }

    #[test]
    fn tarihler_istanbul_saatiyle() {
        let t: Timestamp = "2026-10-20T21:30:00Z".parse().unwrap();
        assert_eq!(fmt::long(Lang::Tr, t), "21 Ekim 2026");
        assert_eq!(fmt::short(Lang::En, t), "Oct 21");
        assert_eq!(fmt::num(Lang::Tr, 7.6), "7,6");
    }

    #[test]
    fn sozluk_cogul() {
        let v = serde_json::json!({ "one": "{0} post", "other": "{0} posts" });
        assert_eq!(tf(&v, &["1".into()]), "1 post");
        assert_eq!(tf(&v, &["6".into()]), "6 posts");
        assert_eq!(tf(&serde_json::json!("{0} yazı"), &["6".into()]), "6 yazı");
    }

    #[test]
    fn vurgu_ve_rakam() {
        assert_eq!(vurgu("a *b* <c>"), "a <b>b</b> &lt;c&gt;");
        assert_eq!(rakam("Top 10"), r#"Top <span class="dg">10</span>"#);
    }
}
