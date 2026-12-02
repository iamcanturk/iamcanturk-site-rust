//! Yapılandırılmış veri (JSON-LD) ve derleme sonu SEO düzeltmeleri.
//! `src/lib/seo.ts` ve `seo-son.mjs` karşılığı. Astro bu düzeltmeleri derleme sonunda dosyalara
//! yazıyordu; burada her HTML yanıtına gönderilmeden önce uygulanır.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use regex::Regex;
use serde_json::{Value, json};

use super::{Lang, site};

pub const SITE: &str = "https://iamcanturk.dev";

pub fn abs(p: &str) -> String {
    if p.starts_with("http") { p.to_owned() } else { format!("{SITE}{p}") }
}

pub fn person_id() -> String {
    format!("{SITE}/#can")
}
pub fn site_id() -> String {
    format!("{SITE}/#site")
}

/// Hesaplar content/data/sosyal.json içinde; boş olanlar gösterilmez. Sıra Astro ile aynı.
pub fn social() -> Vec<(&'static str, String)> {
    let h = &site().social;
    let get = |k: &str| h[k].as_str().unwrap_or("").to_owned();
    [
        ("x", format!("https://x.com/{}", get("x"))),
        ("instagram", format!("https://www.instagram.com/{}/", get("instagram"))),
        ("tiktok", format!("https://www.tiktok.com/@{}", get("tiktok"))),
        ("youtube", format!("https://www.youtube.com/@{}", get("youtube"))),
        ("linkedin", format!("https://www.linkedin.com/in/{}/", get("linkedin"))),
        ("github", format!("https://github.com/{}", get("github"))),
    ]
    .into_iter()
    .filter(|(k, _)| !get(k).is_empty())
    .collect()
}

pub fn social_name(k: &str) -> &'static str {
    match k {
        "x" => "X",
        "instagram" => "Instagram",
        "tiktok" => "TikTok",
        "youtube" => "YouTube",
        "linkedin" => "LinkedIn",
        _ => "GitHub",
    }
}

pub fn person(l: Lang) -> Value {
    let tr = l.tr();
    let mut same_as: Vec<Value> = social().into_iter().map(|(_, v)| json!(v)).collect();
    same_as.extend(
        ["https://dev.to/iamcanturk", "https://hashnode.com/@iamcanturk", "https://hub.docker.com/u/iamcanturk"].map(|x| json!(x)),
    );
    json!({
        "@type": "Person",
        "@id": person_id(),
        "name": "Can Türk",
        "alternateName": ["Yusuf Can Türk", "iamcanturk"],
        "url": abs(if tr { "/hakkimda/" } else { "/en/about/" }),
        "image": [abs("/img/foto/can-turk.webp"), abs("/img/front.webp")],
        "jobTitle": if tr { "Uygulama Güvenliği Mühendisi" } else { "Application Security Engineer" },
        "description": if tr {
            "Uygulama güvenliğine yoğunlaşmış fullstack geliştirici. İki CVE kaydı (CVE-2026-28403, CVE-2026-28412), açık kaynak araçlar DoctorDock ve Erklig."
        } else {
            "Full-stack developer focused on application security. Two CVE records (CVE-2026-28403, CVE-2026-28412) and open-source tools DoctorDock and Erklig."
        },
        "worksFor": [{ "@type": "Organization", "name": "Kuark" }, { "@type": "Organization", "name": "Echomerce" }],
        "alumniOf": [
            { "@type": "CollegeOrUniversity", "name": "Sivas Cumhuriyet Üniversitesi" },
            { "@type": "CollegeOrUniversity", "name": "Anadolu Üniversitesi" },
            { "@type": "CollegeOrUniversity", "name": "Bursa Uludağ Üniversitesi" }
        ],
        "address": { "@type": "PostalAddress", "addressLocality": "Bursa", "addressCountry": "TR" },
        "knowsLanguage": ["tr", "en"],
        "knowsAbout": ["Application security", "Software development", "Artificial intelligence", "AI-assisted development", "LLM security", "Penetration testing", "OWASP Top 10", "Threat modeling", "Web security", "PHP", "Laravel", "TypeScript", "Go", "Docker security", "Brand identity design"],
        "sameAs": same_as,
    })
}

pub fn website(l: Lang) -> Value {
    json!({
        "@type": "WebSite",
        "@id": site_id(),
        "url": format!("{SITE}/"),
        "name": "iamcanturk.dev",
        "alternateName": "Can Türk",
        "inLanguage": ["tr-TR", "en-US"],
        "publisher": { "@id": person_id() },
        "description": if l.tr() {
            "Can Türk'ün kişisel sitesi: güvenlik araştırmaları, açık kaynak araçlar, not defteri ve Pixel Shorts."
        } else {
            "Can Türk's personal site: security research, open-source tools, a notebook and Pixel Shorts."
        },
    })
}

pub fn breadcrumbs(items: &[(&str, &str)]) -> Value {
    json!({
        "@type": "BreadcrumbList",
        "itemListElement": items.iter().enumerate().map(|(i, (name, path))| json!({
            "@type": "ListItem", "position": i + 1, "name": name, "item": abs(path)
        })).collect::<Vec<_>>(),
    })
}

// ---------- seo-son ----------

fn re(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).unwrap())
}

fn attr<'a>(tag: &'a str, a: &str) -> Option<&'a str> {
    let key = format!(" {a}=\"");
    let i = tag.find(&key)? + key.len();
    Some(&tag[i..i + tag[i..].find('"')?])
}

/// Yerel görselin boyutu (public/ altında). Sonuç önbellekte tutulur.
fn boyut(src: &str) -> Option<(usize, usize)> {
    type Boyutlar = Mutex<HashMap<String, Option<(usize, usize)>>>;
    static CACHE: OnceLock<Boyutlar> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(v) = cache.lock().unwrap().get(src) {
        return *v;
    }
    let path = src.split(['?', '#']).next().unwrap_or("");
    let f = site().root.join("public").join(percent_decode(path.trim_start_matches('/')));
    let v = imagesize::size(&f).ok().map(|s| (s.width, s.height));
    cache.lock().unwrap().insert(src.to_owned(), v);
    v
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// WebP/GIF paylaşım görselini 1200x630 JPG'ye çevirir (LinkedIn, Facebook, WhatsApp WebP'yi her zaman göstermiyor).
/// Dosya public/og/ altına bir kez yazılır.
fn og_jpg(src: &str) -> Option<String> {
    let ad = format!(
        "/og/{}.jpg",
        Regex::new(r"[^a-zA-Z0-9]+")
            .unwrap()
            .replace_all(&Regex::new(r"\.[a-zA-Z]+$").unwrap().replace(src.trim_start_matches('/'), ""), "-")
    );
    let public = site().root.join("public");
    let hedef = public.join(ad.trim_start_matches('/'));
    if !hedef.exists() {
        donustur(&public.join(src.trim_start_matches('/')), &hedef).ok()?;
    }
    Some(ad)
}

fn donustur(src: &Path, hedef: &Path) -> Result<(), String> {
    use image::{ImageBuffer, Rgb, imageops};
    let img = image::open(src).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = (1200u32, 630u32);
    let olcek = (w as f32 / img.width() as f32).min(h as f32 / img.height() as f32);
    let (nw, nh) = ((img.width() as f32 * olcek).round() as u32, (img.height() as f32 * olcek).round() as u32);
    let kucuk = imageops::resize(&img, nw, nh, imageops::FilterType::Lanczos3);
    let zemin = [0x0b, 0x0d, 0x18];
    let mut out: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_pixel(w, h, Rgb(zemin));
    let (ox, oy) = ((w - nw) / 2, (h - nh) / 2);
    for (x, y, p) in kucuk.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let c = |i: usize| (p[i] as f32 * a + zemin[i] as f32 * (1.0 - a)).round() as u8;
        out.put_pixel(ox + x, oy + y, Rgb([c(0), c(1), c(2)]));
    }
    std::fs::create_dir_all(hedef.parent().unwrap()).map_err(|e| e.to_string())?;
    let f = std::fs::File::create(hedef).map_err(|e| e.to_string())?;
    image::codecs::jpeg::JpegEncoder::new_with_quality(f, 86).encode_image(&out).map_err(|e| e.to_string())
}

/// seo-son.mjs'in HTML düzeltmeleri:
/// 1. Dış bağlantılar yeni sekmede açılır (target="_blank", rel="noopener").
/// 2. Boyutu yazılmamış yerel görsellere width/height eklenir.
/// 3. Paylaşım görseli WebP/GIF ise JPG'ye çevrilir; og:image:width/height/type ve twitter:image eklenir.
pub fn seo_son(html: &str) -> String {
    static A: OnceLock<Regex> = OnceLock::new();
    static IMG: OnceLock<Regex> = OnceLock::new();
    static DIS: OnceLock<Regex> = OnceLock::new();
    static REL: OnceLock<Regex> = OnceLock::new();
    static OG: OnceLock<Regex> = OnceLock::new();
    let dis = re(&DIS, r"(?i)^https?://");
    let ic = Regex::new(r"(?i)^https?://(www\.)?iamcanturk\.dev(/|$)").unwrap();

    // 1. Dış bağlantılar
    let mut h = re(&A, r"<a\b[^>]*>")
        .replace_all(html, |c: &regex::Captures| {
            let tag = &c[0];
            let href = attr(tag, "href").unwrap_or("");
            if href.is_empty() || !dis.is_match(href) || ic.is_match(href) || tag.contains(" target=") {
                return tag.to_owned();
            }
            let rel = re(&REL, r#"\srel="([^"]*)""#);
            let t = match rel.captures(tag) {
                Some(m) => {
                    let mut r: Vec<&str> = m[1].split_whitespace().collect();
                    if !r.contains(&"noopener") {
                        r.push("noopener");
                    }
                    tag.replacen(&m[0], &format!(" rel=\"{}\"", r.join(" ")), 1)
                }
                None => format!("{} rel=\"noopener\">", &tag[..tag.len() - 1]),
            };
            format!("{} target=\"_blank\">", &t[..t.len() - 1])
        })
        .into_owned();

    // 2. Görsel boyutları (aynı etiketin bütün tekrarları)
    let mut imgs: Vec<String> = re(&IMG, r"<img\b[^>]*>")
        .find_iter(&h)
        .map(|m| m.as_str().to_owned())
        .filter(|t| !t.contains(" width=") && attr(t, "src").is_some_and(|s| s.starts_with('/')))
        .collect();
    imgs.dedup();
    for tag in imgs {
        if let Some((w, hh)) = boyut(attr(&tag, "src").unwrap()) {
            h = h.replace(&tag, &tag.replacen("<img", &format!("<img width=\"{w}\" height=\"{hh}\""), 1));
        }
    }

    // 3. Paylaşım görseli
    let og = re(&OG, r#"<meta property="og:image" content="([^"]+)">"#);
    if let Some(m) = og.captures(&h)
        && m[1].starts_with(SITE)
    {
        let whole = m[0].to_owned();
        let mut src = m[1][SITE.len()..].to_owned();
        let webp = Regex::new(r"(?i)\.(webp|gif|avif)$").unwrap();
        if webp.is_match(&src)
            && site().root.join("public").join(src.trim_start_matches('/')).exists()
            && let Some(j) = og_jpg(&src)
        {
            src = j;
        }
        let tip = if src.ends_with(".png") { "image/png" } else { "image/jpeg" };
        let wh = boyut(&src)
            .map(|(w, hh)| {
                format!(r#"<meta property="og:image:width" content="{w}"><meta property="og:image:height" content="{hh}">"#)
            })
            .unwrap_or_default();
        h = h.replacen(
            &whole,
            &format!(r#"<meta property="og:image" content="{SITE}{src}">{wh}<meta property="og:image:type" content="{tip}">"#),
            1,
        );
        h = h.replacen(
            r#"<meta name="twitter:card""#,
            &format!(r#"<meta name="twitter:image" content="{SITE}{src}"><meta name="twitter:card""#),
            1,
        );
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dis_baglanti_yeni_sekmede() {
        let html = r#"<a href="https://github.com/x">a</a><a href="https://iamcanturk.dev/y/">b</a><a href="https://x.com" rel="me" target="_blank">c</a><a href="/z/">d</a><a href="https://a.b" rel="me">e</a>"#;
        let out = seo_son(html);
        assert!(out.contains(r#"<a href="https://github.com/x" rel="noopener" target="_blank">"#));
        assert!(out.contains(r#"<a href="https://iamcanturk.dev/y/">"#));
        assert!(out.contains(r#"<a href="https://x.com" rel="me" target="_blank">"#));
        assert!(out.contains(r#"<a href="https://a.b" rel="me noopener" target="_blank">"#));
    }
}
