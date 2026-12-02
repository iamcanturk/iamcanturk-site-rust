//! Ana sayfa, bağlantılar, Pixel Shorts bölümü, 404 ve route'u olmayan her şey (fallback):
//! eski adres yönlendirmeleri, .md sürümleri, kökteki yazılar ve honeypot tuzakları.
//! Kurallar `deploy/nginx-iamcanturk.dev.conf` ile aynı sırada.

use std::sync::LazyLock;

use laravel::prelude::*;
use laravel::view::Html;
use regex::Regex;
use serde_json::{Value, json};

use crate::http::handlers::pages::{self, Page};
use crate::http::page::{Meta, render_string};
use crate::http::vm;
use crate::site::i18n::{self, Lang, duz, encode_uri_component, fmt, js_num, rakam, url};
use crate::site::seo::{abs, breadcrumbs, person_id, site_id};
use crate::site::{docs, iso, now, short_text, site, yayin_ani};

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_owned()
}

fn say(l: Lang, tr: &str, en: &str) -> String {
    if l.tr() { tr } else { en }.to_owned()
}

fn page(l: Lang, p: Page) -> laravel::Result<Response> {
    crate::routes::web::html(l, p)
}

// ---------- Ana sayfa ----------

static BOT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(bot|crawl|spider|slurp|facebookexternalhit|embedly|preview|lighthouse|headless|curl|wget|python|httpclient|go-http|java/|okhttp|node-fetch|axios)").unwrap()
});

/// `dil` çerezini ham başlıktan okur: istemci betiği yazar, şifreli değildir
fn cookie(request: &Request, name: &str) -> Option<String> {
    request.header("cookie")?.split(';').find_map(|c| {
        let (k, v) = c.trim().split_once('=')?;
        (k == name).then(|| v.to_owned())
    })
}

/// `/`: Türkiye dışından gelen, dil seçmemiş ve bot olmayan ziyaretçi İngilizce sayfaya (nginx'teki harita)
pub fn ingilizceye(request: &Request) -> bool {
    let ulke = request.header("cf-ipcountry").unwrap_or("");
    let ulke_ok = ulke.len() == 2
        && ulke.as_bytes()[0].is_ascii_uppercase()
        && (ulke.as_bytes()[1].is_ascii_uppercase() || ulke.as_bytes()[1].is_ascii_digit())
        && ulke != "TR"
        && ulke != "XX";
    let ua = request.header("user-agent").unwrap_or("");
    let bot = ua.is_empty() || BOT.is_match(ua);
    ulke_ok && cookie(request, "dil").unwrap_or_default().is_empty() && !bot
}

pub async fn root(request: Request) -> laravel::Result<Response> {
    if ingilizceye(&request) {
        let q = request.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        return Ok(Redirect::to(format!("/en/{q}")).into_response());
    }
    home(Lang::Tr)
}

struct Oda {
    id: &'static str,
    page: &'static str,
    bg: &'static str,
    poz: &'static str,
    kat: u8,
    renk: &'static str,
    dur: f64,
    soz: (&'static str, &'static str),
    fx: &'static [(&'static str, f64, f64, f64, f64, &'static str)],
}

// Efekt: tür, x, y, genişlik, yükseklik (0 = yok), renk ("" = yok). Konumlar çizimin % koordinatı.
const ODALAR: [Oda; 6] = [
    Oda { id: "yazilar", page: "blog", bg: "kutuphane", poz: "reading", kat: 2, renk: "blue", dur: 0.6,
        soz: ("Uzun notlar burada.", "Long-form notes live here."),
        fx: &[("isik", 86., 52., 22., 22., ""), ("isik", 63., 12., 8., 8., ""), ("isik", 89., 12., 8., 8., ""), ("yildiz", 6., 30., 0., 0., ""), ("yildiz", 10., 42., 0., 0., ""), ("yildiz", 4., 50., 0., 0., "")] },
    Oda { id: "shorts", page: "shorts", bg: "ev", poz: "point_viewer", kat: 2, renk: "gold", dur: 0.42,
        soz: ("Her gün bir bölüm, bu ekrandan.", "One episode a day, on this screen."),
        fx: &[("tv", 92., 47., 14., 22., ""), ("yildiz", 48., 24., 0., 0., ""), ("yildiz", 60., 28., 0., 0., ""), ("yildiz", 70., 22., 0., 0., ""), ("led", 66., 44., 0.8, 0.8, "#ffe39a"), ("led", 57., 48., 0.8, 0.8, "#ffe39a")] },
    Oda { id: "projeler", page: "projects", bg: "ofis", poz: "present", kat: 2, renk: "green", dur: 0.48,
        soz: ("DoctorDock, Erklig, MergenFlow. Hepsi açık kaynak.", "DoctorDock, Erklig, MergenFlow. All open source."),
        fx: &[("ekran", 55., 52., 10., 9., ""), ("ekran", 71., 53., 10., 9., ""), ("ekran", 86., 53., 10., 9., ""), ("led", 40., 36., 0.8, 0.8, "#ffe39a"), ("led", 52., 30., 0.8, 0.8, "#ffe39a"), ("led", 64., 40., 0.8, 0.8, "#ffe39a")] },
    Oda { id: "guvenlik", page: "security", bg: "soc", poz: "magnify", kat: 1, renk: "red", dur: 0.6,
        soz: ("Açıkları burada kovalıyorum. Yerdeki bug'ları ez!", "This is where I hunt vulnerabilities. Squash the bugs!"),
        fx: &[("led", 17., 26., 1.2, 1.2, "#ff5c6c"), ("led", 22., 33., 1.2, 1.2, "#ff5c6c"), ("led", 28., 24., 1.2, 1.2, "#ffa24d"), ("led", 33., 37., 1.2, 1.2, "#ff5c6c"), ("led", 38., 29., 1.2, 1.2, "#ffa24d"),
              ("ekran", 24., 54., 44., 14., ""), ("led", 92., 38., 0.9, 0.9, "#3ddc84"), ("led", 95., 46., 0.9, 0.9, "#ff5c6c"), ("led", 91., 55., 0.9, 0.9, "#3ddc84"), ("led", 96., 62., 0.9, 0.9, "#a4b5ff")] },
    Oda { id: "hakkimda", page: "about", bg: "oda", poz: "wave", kat: 1, renk: "violet", dur: 0.56,
        soz: ("Selam, ben Can.", "Hi, I'm Can."),
        fx: &[("ekran", 50., 50., 10., 10., ""), ("isik", 60., 50., 14., 16., ""), ("yildiz", 38., 24., 0., 0., ""), ("yildiz", 46., 30., 0., 0., ""), ("yildiz", 54., 22., 0., 0., "")] },
    Oda { id: "iletisim", page: "contact", bg: "kafe", poz: "coffee_sip", kat: 1, renk: "gold", dur: 0.4,
        soz: ("Bir kahve içelim mi? Yaz, dönerim.", "Coffee? Write me, I'll get back to you."),
        fx: &[("isik", 57., 31., 9., 10., ""), ("isik", 64., 34., 9., 10., ""), ("isik", 72., 33., 9., 10., ""), ("yagmur", 81., 40., 36., 66., ""), ("buhar", 63., 44., 0., 0., "")] },
];

pub fn home(l: Lang) -> laravel::Result<Response> {
    page(l, home_page(l))
}

pub fn home_page(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let tr = l.tr();
    let (posts, projects, cves) = (st.posts(l), st.projects(l), st.cves(l));
    let live = st.live_shorts();
    let n = now();
    let son_bolum = live.iter().max_by_key(|x| yayin_ani(x)).copied();
    let siradaki = st.shorts.iter().filter(|x| yayin_ani(x) > n).min_by_key(|x| yayin_ani(x));
    let vitrin_ad = son_bolum.map(|x| short_title(x, l)).unwrap_or_default();
    let son_cve = cves.first();
    let ilk_tarih = siradaki.map(|x| fmt::short(l, yayin_ani(x)));
    let on = |id: &str| -> String {
        match id {
            "yazilar" => posts.first().map(|p| format!("{}: {}", say(l, "Son", "Latest"), p.str("title"))).unwrap_or_default(),
            "shorts" => match (son_bolum, &ilk_tarih) {
                (Some(_), _) => format!("{}: {vitrin_ad}", say(l, "Son bölüm", "Latest")),
                (None, Some(d)) => format!("{}: {d}", say(l, "İlk bölüm", "First episode")),
                _ => String::new(),
            },
            "projeler" => projects.iter().map(|p| p.str("title")).collect::<Vec<_>>().join(" · "),
            "guvenlik" => son_cve.map(|c| format!("{} · CVSS {}", c.str("cve"), js_num(c.data["cvss"].as_f64().unwrap_or(0.0)))).unwrap_or_default(),
            "hakkimda" => say(l, "Uygulama güvenliği mühendisi · Bursa", "Application security engineer · Bursa"),
            _ => "X · Instagram · TikTok · LinkedIn".into(),
        }
    };
    let not = |id: &str| -> String {
        let c = &t["count"];
        match id {
            "yazilar" => i18n::tf(&c["blog"], &[posts.len().to_string()]),
            "shorts" if !live.is_empty() => i18n::tf(&c["shorts"], &[live.len().to_string()]),
            "shorts" => ilk_tarih.as_ref().map(|d| if tr { format!("{d}'de başlıyor") } else { format!("starts {d}") }).unwrap_or_default(),
            "projeler" => i18n::tf(&c["projects"], &[projects.len().to_string()]),
            "guvenlik" => i18n::tf(&c["security"], &[cves.len().to_string()]),
            "hakkimda" => "Can Türk".into(),
            _ => say(l, "bir kahveye gel", "grab a coffee"),
        }
    };
    let odalar: Vec<Value> = ODALAR
        .iter()
        .map(|o| {
            let fx: Vec<Value> = o
                .fx
                .iter()
                .enumerate()
                .map(|(i, (tur, x, y, w, h, renk))| {
                    let (x, y) = (js_num(*x), js_num(*y));
                    if *tur == "buhar" {
                        return json!({ "buhar": true, "style": format!("left:{x}%;top:{y}%") });
                    }
                    let mut st = format!("left:{x}%;top:{y}%;");
                    if *w != 0.0 {
                        st += &format!("width:{}%;", js_num(*w));
                    }
                    if *h != 0.0 {
                        st += &format!("height:{}%;", js_num(*h));
                    }
                    if !renk.is_empty() {
                        st += &format!("--c:{renk};");
                    }
                    st += &format!("--g:{}s", js_num((i as f64 * 0.37) % 2.0));
                    json!({ "tur": tur, "style": st })
                })
                .collect();
            json!({
                "id": o.id, "href": url::page(l, o.page), "ad": t["nav"][o.page], "not": not(o.id), "bg": o.bg, "poz": o.poz,
                "kat": o.kat, "renk": o.renk, "dur": js_num(o.dur), "soz": if tr { o.soz.0 } else { o.soz.1 }, "fx": fx, "on": on(o.id),
            })
        })
        .collect();
    let home = url::page(l, "home");
    let mut m = Meta::new(l, home.clone()).pages("home");
    m.page = Some("home");
    m.jsonld = vec![json!({
        "@type": "WebPage", "@id": abs(&home) + "#sayfa", "url": abs(&home),
        "name": say(l, "Can Türk · Uygulama güvenliği, yazılım ve Pixel Shorts", "Can Türk · Application security, software and Pixel Shorts"),
        "description": t["siteDesc"], "inLanguage": l.code(), "isPartOf": { "@id": site_id() }, "about": { "@id": person_id() }, "mainEntity": { "@id": person_id() },
        "primaryImageOfPage": { "@type": "ImageObject", "url": abs(if tr { "/og/index.jpg" } else { "/og/en.jpg" }), "width": 1200, "height": 630 },
        "significantLink": ODALAR.iter().map(|o| abs(&url::page(l, o.page))).collect::<Vec<_>>(),
    })];
    let h1 = format!("Can Türk · {}", s(&t["heroLead"]));
    let labels = if tr {
        json!({ "h1": h1, "selam": "Selam, ben Can! Uygulama güvenliği ve yazılım üzerine çalışıyorum. Bir oda seç, götüreyim.", "selamKisa": "Selam, ben Can! Bir oda seç.", "odalar": "Bölümler", "hemen": "Geliyorum… Acelen varsa tekrar tıkla." })
    } else {
        json!({ "h1": h1, "selam": "Hi, I'm Can! I work on application security and software. Pick a room, I'll take you there.", "selamKisa": "Hi, I'm Can! Pick a room.", "odalar": "Sections", "hemen": "On my way… Click again to skip." })
    };
    // Gündüz çizimleri varsa gündüz/gece seçimi açılır
    let gunduz = st.root.join("public/img/odalar/gun-kutuphane.webp").exists();
    Ok(Some(render_string(
        "pages.home",
        m,
        json!({ "L": labels, "odalar": odalar, "gunduz": gunduz, "vitrin_poster": son_bolum.map(|x| x["poster"].clone()) }),
    )?))
}

fn short_title(x: &Value, l: Lang) -> String {
    short_text(x, l)["title"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap_or("")).collect::<Vec<_>>().join(" ")).unwrap_or_default()
}

// ---------- Bağlantılar (link-in-bio) ----------

const IKON: &[(&str, &str)] = &[
    ("web", "M2 0h4v1h1v1h1v4H7v1H6v1H2V7H1V6H0V2h1V1h1zm0 2v4h1V2zm3 0v4h1V2zM1 3v2h6V3z"),
    ("shorts", "M1 0h6v8H1zm2 2v4h1V5h1V4h1V3H5V2z"),
    ("blog", "M0 1h3v1h1v5h-1V6H0zm4 1h1V1h3v5H5v1H4z"),
    ("mail", "M0 1h8v6H0zm1 1v1h1v1h1v1h2V4h1V3h1V2zm0 3v1h6V5H6v1H2V5z"),
];

pub fn links(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let lt = &t["links"];
    let here = if l.tr() { "/linkler/" } else { "/en/links/" };
    let n = now();
    let son = st.live_shorts().last().map(|x| {
        let mut v = vm::short(l, x);
        v["yayin_short"] = json!(fmt::short(l, yayin_ani(x)));
        v
    });
    let ilk = st.shorts.iter().map(yayin_ani).filter(|d| *d > n).min().map(|d| {
        json!({ "short": fmt::short(l, d), "starts": i18n::tf(&t["shortsStarts"], &[fmt::long(l, d)]) })
    });
    let ikon = |k: &str| IKON.iter().find(|(a, _)| *a == k).map(|(_, p)| *p).unwrap_or("");
    let site_items = vec![
        json!({ "k": "web", "label": "iamcanturk.dev", "sub": lt["site"], "href": url::page(l, "home"), "color": "#4f6bff", "icon": ikon("web") }),
        json!({ "k": "shorts", "label": lt["shorts"], "sub": lt["shortsSub"], "href": url::page(l, "shorts"), "color": "#ffc94a", "icon": ikon("shorts") }),
        json!({ "k": "blog", "label": lt["blog"], "sub": lt["blogSub"], "href": url::page(l, "blog"), "color": "#a4b5ff", "icon": ikon("blog") }),
        json!({ "k": "mail", "label": lt["contact"], "sub": lt["contactSub"], "href": url::page(l, "contact"), "color": "#3ddc84", "icon": ikon("mail") }),
    ];
    // Links.astro'daki sıra: X, Instagram, TikTok, YouTube, LinkedIn, GitHub (hesabı olmayan atlanır)
    let mut social: Vec<Value> = vm::social_items()
        .into_iter()
        .filter(|i| !i["url"].is_null())
        .map(|i| json!({ "k": i["k"], "label": i["name"], "sub": i["handle"], "href": i["url"], "color": i["color"], "icon": i["icon"] }))
        .collect();
    social.sort_by_key(|i| ["x", "instagram", "tiktok", "youtube", "linkedin", "github"].iter().position(|k| i["k"] == *k));
    let mut m = Meta::new(l, here);
    m.bare = true;
    m.title = Some(s(&lt["title"]));
    m.head_title = Some(say(l, "Bağlantılar: X, Instagram, TikTok, YouTube, GitHub · Can Türk", "Links: X, Instagram, TikTok, YouTube, GitHub · Can Türk"));
    m.description = Some(format!("Can Türk · {}", s(&lt["bio"])));
    m.alt = [(Lang::Tr, "/linkler/".to_owned()), (Lang::En, "/en/links/".to_owned())].into();
    m.og_type = "profile";
    m.md = false;
    m.jsonld = vec![json!({ "@type": "ProfilePage", "url": abs(here), "inLanguage": l.code(), "mainEntity": { "@id": person_id() } })];
    Ok(Some(render_string(
        "pages.links",
        m,
        json!({ "L": lt, "son": son, "ilk": ilk, "shorts_href": url::page(l, "shorts"), "site_items": site_items, "social_items": social }),
    )?))
}

// ---------- Pixel Shorts bölümü ----------

static IG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https://www\.instagram\.com/(reel|p)/[\w-]+/?").unwrap());

pub fn short(l: Lang, id: &str) -> Page {
    let st = site();
    let t = st.t(l);
    let live = st.live_shorts();
    let Some(i) = live.iter().position(|x| x["id"] == id) else { return Ok(None) };
    let x = live[i];
    let tx = short_text(x, l);
    let title = short_title(x, l);
    let href = url::short(l, id);
    let link = abs(&href);
    let anma = x["kind"] == "anma";
    let links = &x["links"];
    let ig = links["instagram"].as_str().filter(|u| IG.is_match(u)).map(|u| {
        let u = u.split('?').next().unwrap_or(u);
        format!("{}/", u.trim_end_matches('/'))
    });
    let strs = |v: &Value| v.as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_owned()).collect::<Vec<_>>()).unwrap_or_default();
    let says = strs(&tx["says"]).join(" ");
    let metin = if l.tr() { says.clone() } else { strs(&tx["captions"]).iter().map(|c| duz(c)).collect::<Vec<_>>().join(" ") };
    let hook = s(&tx["hook"]);
    let desc = format!("{hook} {}", s(&tx["desc"])).trim().to_owned();
    let checklist = strs(&tx["checklist"]);
    let mut jsonld = Vec::new();
    if let Some(ig) = &ig {
        let mut v = json!({ "@type": "VideoObject", "name": title, "description": tx["ozet"].as_str().map(str::to_owned).unwrap_or_else(|| desc.clone()) });
        if let Some(o) = tx["ozet"].as_str() {
            v["abstract"] = json!(o);
        }
        for (k, val) in [
            ("thumbnailUrl", json!(abs(x["poster"].as_str().unwrap_or("/og.png")))),
            ("uploadDate", json!(iso(yayin_ani(x)))),
            ("embedUrl", json!(format!("{ig}embed/"))),
            ("url", json!(ig)),
            ("inLanguage", json!("tr")),
            ("creator", json!({ "@id": person_id() })),
            ("transcript", json!(says)),
        ] {
            v[k] = val;
        }
        jsonld.push(v);
    }
    if !checklist.is_empty() {
        jsonld.push(json!({
            "@type": "HowTo", "name": format!("{title}: {}", s(&t["checkTitle"])),
            "step": checklist.iter().enumerate().map(|(i, c)| json!({ "@type": "HowToStep", "position": i + 1, "text": c })).collect::<Vec<_>>(),
        }));
    }
    let home = url::page(l, "home");
    let shorts = url::page(l, "shorts");
    jsonld.push(breadcrumbs(&[(&s(&t["nav"]["home"]), &home), ("Pixel Shorts", &shorts), (&title, &href)]));
    let mut m = Meta::new(l, href.clone());
    m.page = Some("shorts");
    m.title = Some(title.clone());
    m.description = Some(desc);
    m.alt = [(Lang::Tr, url::short(Lang::Tr, id)), (Lang::En, url::short(Lang::En, id))].into();
    m.og_type = "article";
    m.image = Some(format!("/og/shorts/{id}-{}.jpg", l.code()));
    m.jsonld = jsonld;
    m.buddy = Some(("point_viewer".into(), say(l, "Kontrol listesini kaydet, lazım olacak.", "Save the checklist, you'll need it.")));
    let nav = |y: Option<&&Value>| y.map(|y| json!({ "href": url::short(l, y["id"].as_str().unwrap_or("")), "title_html": rakam(&short_title(y, l)) }));
    let share_x = format!(
        "https://x.com/intent/post?text={}&url={}&via=iamcanturk",
        encode_uri_component(&hook),
        encode_uri_component(&link)
    );
    Ok(Some(render_string(
        "pages.short",
        m,
        json!({
            "s": vm::short(l, x), "x": tx, "ig": ig, "anma": anma, "links": if links.is_object() { links.clone() } else { Value::Null },
            "metin": metin, "link": link, "share_x": share_x, "shorts_href": shorts,
            "prev": nav(i.checked_sub(1).and_then(|j| live.get(j))), "next": nav(live.get(i + 1)),
        }),
    )?))
}

/// `/shorts/{file}`: uzantısız ise bölüm sayfası, .mp4/.jpg ise videonun dosyası. Saati gelmeyen bölümün hiçbiri açılmaz.
pub async fn short_or_media(Params(file): Params<String>) -> laravel::Result<Response> {
    match file.rsplit_once('.') {
        None => page(Lang::Tr, short(Lang::Tr, &file)),
        Some((_, "md")) => Ok(md(&format!("/shorts/{file}"))),
        Some((id, _)) => media(&format!("shorts/{file}"), id.trim_end_matches("-en").trim_end_matches("-tr")).await,
    }
}

/// `/og/shorts/{id}-{dil}.jpg`: bölümün paylaşım görseli
pub async fn short_og(Params(file): Params<String>) -> laravel::Result<Response> {
    let id = file.trim_end_matches(".jpg").trim_end_matches("-tr").trim_end_matches("-en");
    media(&format!("og/shorts/{file}"), id).await
}

async fn media(rel: &str, id: &str) -> laravel::Result<Response> {
    let canli = site().live_shorts().iter().any(|x| x["id"] == id);
    let path = site().root.join("public").join(rel);
    if !canli || rel.contains("..") || !path.is_file() {
        return Ok(not_found(Lang::Tr));
    }
    Ok(laravel::http::File::new(path).into_response())
}

// ---------- 404 ----------

pub fn not_found(l: Lang) -> Response {
    let st = site();
    let t = st.t(l);
    let g = &t["game"];
    let mut game = g.clone();
    if let Some(o) = game.as_object_mut() {
        for k in ["squashed", "shareText", "lost"] {
            o.shift_remove(k);
        }
    }
    let mut m = Meta::new(l, if l.tr() { "/404/" } else { "/en/404/" });
    m.title = Some(s(&t["nfTitle"]));
    m.description = Some(s(&t["nfText"]));
    m.md = false;
    m.noindex = true;
    let data = json!({
        "game": serde_json::to_string(&game).unwrap(),
        "share_tpl": i18n::tf(&g["shareText"], &["999999".into(), "§".into()]),
        "lost_tpl": i18n::tf(&g["lost"], &["999999".into()]),
        "lost0": i18n::tf(&g["lost"], &["0".into()]),
        "share": abs(&url::page(l, "home")),
    });
    match render_string("pages.not-found", m, data) {
        Ok(h) => Html::raw(h).into_response().with_status(StatusCode::NOT_FOUND),
        Err(e) => e.into_response(),
    }
}

fn nf(path: &str) -> Response {
    not_found(if path.starts_with("/en/") { Lang::En } else { Lang::Tr })
}

// ---------- Fallback ----------

/// Eski WordPress adresleri (nginx `rewrite ... permanent`). Kernel sondaki "/"yi zaten sildiği için desenler "/"siz.
static ESKI: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"^/en/home/?$", "/en/"),
        (r"^/(l|links|bio)/?$", "/linkler/"),
        (r"^/en/(l|bio)/?$", "/en/links/"),
        (r"^/\.md$", "/index.md"),
        (r"^/en/home\.md$", "/en/index.md"),
        (r"^/(en/)?wp-sitemap[^/]*\.xml$", "/sitemap-index.xml"),
        (r"^/(comments/)?feed/?$", "/rss.xml"),
        (r"^/en/(comments/)?feed/?$", "/en/rss.xml"),
        (r"^/([^/]+)/feed/?$", "/$1/"),
        (r"^/category/genel/?.*$", "/yazilar/"),
        (r"^/category/guvenlik/?.*$", "/etiket/guvenlik/"),
        (r"^/category/.*$", "/yazilar/"),
        (r"^/en/category/security/?.*$", "/en/tag/security/"),
        (r"^/en/category/.*$", "/en/writing/"),
        (r"^/tag/(.+?)/?$", "/etiket/$1/"),
        (r"^/proje-kategori/.*$", "/projeler/"),
        (r"^/en/proje-kategori/.*$", "/en/projects/"),
        (r"^/proje/?$", "/projeler/"),
        (r"^/en/proje/?$", "/en/projects/"),
        (r"^/(deneyim|egitim|etkinlik)(/.*)?$", "/hakkimda/"),
        (r"^/en/(deneyim|egitim|etkinlik)(/.*)?$", "/en/about/"),
        (r"^/cve/websocket-origin-dogrulamasi-eksikligi-cross-site-websocket-hijacking/?$", "/guvenlik/cve-2026-28403/"),
        (r"^/cve/baglanti-limiti-olmamasi-kaynakli-kaynak-tuketimi-dos/?$", "/guvenlik/cve-2026-28412/"),
        (r"^/cve/?.*$", "/guvenlik/"),
        (r"^/en/cve/missing-websocket-origin-validation-cross-site-websocket-hijacking/?$", "/en/security/cve-2026-28403/"),
        (r"^/en/cve/resource-exhaustion-through-unlimited-connections-dos/?$", "/en/security/cve-2026-28412/"),
        (r"^/en/cve/?.*$", "/en/security/"),
        (r"^/author/.*$", "/hakkimda/"),
        (r"^/en/author/.*$", "/en/about/"),
        (r"^/20[0-9][0-9]/.*$", "/yazilar/"),
        (r"^/en/20[0-9][0-9]/.*$", "/en/writing/"),
        (r"^/(yazilar|en/writing)/page/[0-9]+/?$", "/$1/"),
        // Eski WordPress'te yazının altındaki ek sayfalar (/yazi/ek-adi/) yazıya döner. nginx'teki `(?!index\.html$)` ayrıca aşağıda.
        (r"^/(dockerima-bir-doktor-yazdim|ai-caginda-tersine-gelisim)/[^/]+/?$", "/$1/"),
        (r"^/en/(i-wrote-a-doctor-for-my-docker)/[^/]+/?$", "/en/$1/"),
    ]
    .into_iter()
    .map(|(r, to)| (Regex::new(r).unwrap(), to))
    .collect()
});

/// Eski adresin yeni karşılığı (nginx'te `server` düzeyindeki rewrite'lar: her şeyden önce çalışır)
pub fn eski_adres(path: &str) -> Option<String> {
    ESKI.iter().enumerate().find_map(|(i, (re, to))| {
        // Son iki kural (yazı ek sayfaları) nginx'te `(?!index\.html$)` ile index.html'i dışarıda bırakır
        (re.is_match(path) && !(i >= ESKI.len() - 2 && path.ends_with("/index.html"))).then(|| re.replace(path, *to).into_owned())
    })
}

/// Honeypot: kimseyi yasaklamaz, sahte bir dosya gösterir ve kaydeder (nginx'teki `location` sırası)
static TUZAK: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        (r"^(/en)?/wp-login\.php$", "wp-login.html"),
        (r"^(/en)?/xmlrpc\.php$", "xmlrpc.xml"),
        (r"^(/en)?/\.git/config$", "git-config.txt"),
        (r"^(/en)?/\.git/HEAD$", "git-head.txt"),
        (r"^(/en)?/\.env", "env.txt"),
        (r"^(/en)?/wp-json", "wp-json.json"),
        (r"^(/en)?/(wp-admin|yonetim)", "yakalandin.html"),
        (r"(?i)^(/en)?/(backup|backups|db|database|dump|site|www|iamcanturk)\.(sql|zip|tar|tar\.gz|tgz|rar|7z)$", "backup.sql"),
        (r"(?i)^(/en)?/(phpmyadmin|pma|myadmin|adminer|administrator|admin|cpanel|server-status|readme\.html|license\.txt|wp-config)", "yakalandin.html"),
        (r"(?i)\.(php|phtml|asp|aspx|jsp|cgi)$", "yakalandin.html"),
    ]
    .into_iter()
    .map(|(r, f)| (Regex::new(r).unwrap(), f))
    .collect()
});

static GIZLI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/\.(ht|svn|git|DS_Store)").unwrap());

macro_rules! tuzak_dosyalari {
    ($($f:literal),*) => {
        fn tuzak_dosyasi(en: bool, f: &str) -> &'static str {
            match (en, f) {
                $((false, $f) => include_str!(concat!("../../../resources/tuzak/", $f)),
                  (true, $f) => include_str!(concat!("../../../resources/tuzak/en/", $f)),)*
                _ => "",
            }
        }
    };
}
tuzak_dosyalari!("backup.sql", "env.txt", "git-config.txt", "git-head.txt", "wp-json.json", "wp-login.html", "xmlrpc.xml", "yakalandin.html");

fn tuzak(request: &Request, path: &str, mut dosya: &'static str) -> Response {
    if dosya == "wp-login.html" && *request.method() == laravel::http::Method::POST {
        dosya = "yakalandin.html";
    }
    // /en/ altı İngilizce; değilse Türkiye'den (veya ülkesi bilinmeyen) gelene Türkçe
    let ulke = request.header("cf-ipcountry").unwrap_or("");
    let en = path.starts_with("/en/") || !(ulke.is_empty() || ulke == "TR");
    let ip = request.ip().to_string();
    let zaman = now().to_zoned_datetime(jiff::tz::TimeZone::system()).strftime("%Y-%m-%dT%H:%M:%S%:z").to_string();
    tracing::warn!(target: "honeypot", %ip, method = %request.method(), %path, ua = request.header("user-agent").unwrap_or("-"), tuzak = dosya, "tuzak");
    let govde = tuzak_dosyasi(en, dosya).replace("{{IP}}", &ip).replace("{{ZAMAN}}", &zaman);
    let tur = match dosya.rsplit_once('.').map(|x| x.1) {
        Some("html") => "text/html; charset=utf-8",
        Some("xml") => "text/xml; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        _ => "text/plain; charset=utf-8",
    };
    // POST da 200 alır (nginx: error_page 405 =200)
    (StatusCode::OK, govde)
        .into_response()
        .with_headers([
            ("content-type", tur),
            ("cache-control", "no-store"),
            ("x-robots-tag", "noindex, nofollow"),
            ("x-powered-by", "nice-try/1.0"),
        ])
}

/// Sayfanın Markdown sürümü (adres kuralı: sondaki "/" yerine ".md")
pub fn md(path: &str) -> Response {
    match docs::all_docs().into_iter().find(|d| url::md(&d.path) == path) {
        Some(d) => (StatusCode::OK, d.md)
            .into_response()
            .with_headers([("content-type", "text/markdown; charset=utf-8"), ("x-robots-tag", "noindex, follow")]),
        None => nf(path),
    }
}

pub async fn fallback(request: Request) -> laravel::Result<Response> {
    let path = request.uri().path().to_owned();
    let query = request.uri().query().unwrap_or("").to_owned();

    // 1. Sunucu düzeyindeki yönlendirmeler route'lardan önce, middleware'de (eski_adres)
    // 2. /blog/...: eski blog yazıları, ?lang=en İngilizceye
    if path == "/blog" || path.starts_with("/blog/") {
        let en = query.split('&').any(|p| p.strip_prefix("lang=").is_some_and(|v| v.to_ascii_lowercase().starts_with("en")));
        let to = match (path.trim_end_matches('/'), en) {
            ("/blog/erklig-backdoor-analysis-engine", true) => "/en/proje/erklig-mighty-backdoor-analysis-engine/",
            ("/blog/erklig-backdoor-analysis-engine", false) => "/proje/erklig-backdoor-analiz-motoru/",
            _ if path == "/blog" => "/yazilar/",
            (_, false) => "/yazilar/",
            (_, true) => "/en/writing/",
        };
        return Ok(Redirect::to(to).permanent().into_response());
    }
    // 3. Tuzaklar, sonra gizli dosyalar
    for (re, f) in TUZAK.iter() {
        if re.is_match(&path) {
            return Ok(tuzak(&request, &path, f));
        }
    }
    // /_tuzak/ dışarıdan açılmaz (nginx: internal) ama o konumun başlıklarını taşır
    if path.starts_with("/_tuzak/") {
        return Ok(crate::http::middleware::durum_sayfasi(404, "Not Found").with_headers([("cache-control", "no-store"), ("x-robots-tag", "noindex, nofollow"), ("x-powered-by", "nice-try/1.0")]));
    }
    if GIZLI.is_match(&path) {
        return Ok(crate::http::middleware::durum_sayfasi(403, "Forbidden"));
    }
    if !matches!(*request.method(), laravel::http::Method::GET | laravel::http::Method::HEAD) {
        return Ok(crate::http::middleware::durum_sayfasi(405, "Not Allowed"));
    }
    // 4. Sayfaların Markdown sürümleri
    if path.ends_with(".md") {
        return Ok(md(&path));
    }
    // 5. public/'te aynı adlı klasör olduğu için kernel'in "/" silmediği sayfalar
    match path.as_str() {
        "/yazilar/" => return page(Lang::Tr, pages::blog(Lang::Tr)),
        "/shorts/" => return page(Lang::Tr, pages::shorts(Lang::Tr)),
        _ => {}
    }
    // 6. Kökteki yazılar: /{slug}/ ve /en/{slug}/
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match parts.as_slice() {
        [slug] => page(Lang::Tr, pages::post(Lang::Tr, slug)),
        ["en", slug] => page(Lang::En, pages::post(Lang::En, slug)),
        _ => Ok(nf(&path)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eski_adresler_nginx_gibi() {
        let git = eski_adres;
        assert_eq!(git("/dockerima-bir-doktor-yazdim/index.html"), None);
        assert_eq!(git("/tag/php/").as_deref(), Some("/etiket/php/"));
        assert_eq!(git("/yazilar/page/3/").as_deref(), Some("/yazilar/"));
        assert_eq!(git("/en/writing/page/2").as_deref(), Some("/en/writing/"));
        assert_eq!(git("/dockerima-bir-doktor-yazdim/ek/").as_deref(), Some("/dockerima-bir-doktor-yazdim/"));
        assert_eq!(git("/guvenlik/feed/").as_deref(), Some("/guvenlik/"));
        assert_eq!(git("/yazilar/"), None);
    }

    #[test]
    fn tuzak_sirasi() {
        let bul = |p: &str| TUZAK.iter().find(|(re, _)| re.is_match(p)).map(|x| x.1);
        assert_eq!(bul("/en/wp-login.php"), Some("wp-login.html"));
        assert_eq!(bul("/.env.local"), Some("env.txt"));
        assert_eq!(bul("/BACKUP.ZIP"), Some("backup.sql"));
        assert_eq!(bul("/x/y.aspx"), Some("yakalandin.html"));
        assert_eq!(bul("/yazilar"), None);
        assert!(!tuzak_dosyasi(true, "env.txt").is_empty());
    }
}
