//! Sayfalar. Her fonksiyon bir Astro görünümünün (src/views/*.astro) karşılığı.

use serde_json::{Value, json};

use crate::http::page::{Meta, render_string};
use crate::http::vm;
use crate::site::docs::{sss, sss_ld};
use crate::site::i18n::{self, Lang, encode_uri_component, etiket_adi, url};
use crate::site::seo::{abs, breadcrumbs, person_id, site_id};
use crate::site::{Entry, iso, site};

pub type Page = laravel::Result<Option<String>>;

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_owned()
}

fn say(l: Lang, tr: &str, en: &str) -> String {
    if l.tr() { tr } else { en }.to_owned()
}

fn crumbs(l: Lang, items: &[(String, String)]) -> Value {
    let t = site().t(l);
    let mut v = vec![(s(&t["nav"]["home"]), url::page(l, "home"))];
    v.extend(items.iter().cloned());
    let refs: Vec<(&str, &str)> = v.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    breadcrumbs(&refs)
}

// ---------- Not defteri ----------

pub fn blog(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let posts = st.posts(l);
    let mut tags: Vec<String> = posts.iter().flat_map(|p| p.tags()).collect();
    tags.sort_by(|a, b| tr_cmp(a, b));
    tags.dedup();
    let home = url::page(l, "blog");
    let jsonld = vec![
        json!({
            "@type": "Blog", "@id": format!("{}#blog", abs(&home)), "name": format!("{} · Can Türk", s(&t["blogTitle"])),
            "url": abs(&home), "inLanguage": l.code(), "author": { "@id": "https://iamcanturk.dev/#can" },
            "blogPost": posts.iter().map(|p| json!({ "@type": "BlogPosting", "headline": p.str("title"), "url": abs(&url::post(l, &p.slug)), "datePublished": iso(p.date.unwrap()) })).collect::<Vec<_>>(),
        }),
        crumbs(l, &[(s(&t["blogTitle"]), home.clone())]),
    ];
    let mut m = Meta::new(l, home).pages("blog");
    m.page = Some("blog");
    m.title = Some(s(&t["blogTitle"]));
    m.head_title = Some(say(l, "Not defteri: güvenlik, yazılım ve yapay zekâ · Can Türk", "Notebook: security, software and AI · Can Türk"));
    m.description = Some(s(&t["blogText"]));
    m.jsonld = jsonld;
    m.buddy = Some(("reading".into(), say(l, "Okurken ben de buradayım.", "I'll be here while you read.")));
    let tags: Vec<Value> = tags.iter().map(|x| json!({ "name": etiket_adi(x), "href": url::tag(l, x) })).collect();
    let posts: Vec<Value> = posts.iter().map(|p| vm::post(l, p)).collect();
    Ok(Some(render_string("pages.blog", m, json!({ "tags": tags, "posts": posts, "rss": url::rss(l) }))?))
}

/// `localeCompare` yerine: Türkçe/İngilizce etiketler ASCII, düz karşılaştırma yeterli
fn tr_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

pub fn tag(l: Lang, tag: &str) -> Page {
    let st = site();
    let t = st.t(l);
    let posts: Vec<&Entry> = st.posts(l).into_iter().filter(|p| p.tags().iter().any(|x| x == tag)).collect();
    if posts.is_empty() {
        return Ok(None);
    }
    let name = etiket_adi(tag);
    let mut m = Meta::new(l, url::tag(l, tag));
    m.page = Some("blog");
    m.title = Some(i18n::tf(&t["tagTitle"], std::slice::from_ref(&name)));
    m.description = Some(i18n::tf(&t["tagDesc"], std::slice::from_ref(&name)));
    m.md = false;
    m.noindex = true;
    m.buddy = Some(("magnify".into(), i18n::tf(&t["tagDesc"], std::slice::from_ref(&name))));
    let data = json!({
        "tag": tag,
        "title": i18n::tf(&t["tagTitle"], std::slice::from_ref(&name)),
        "text": i18n::tf(&t["tagText"], &[posts.len().to_string()]),
        "blog": url::page(l, "blog"),
        "posts": posts.iter().map(|p| vm::post(l, p)).collect::<Vec<_>>(),
    });
    Ok(Some(render_string("pages.tag", m, data)?))
}

pub fn post(l: Lang, slug: &str) -> Page {
    let st = site();
    let t = st.t(l);
    // önceki/sonraki: eskiden yeniye sıralı listede komşular
    let mut all = st.posts(l);
    all.reverse();
    let Some(i) = all.iter().position(|p| p.slug == slug) else { return Ok(None) };
    let p = all[i];
    let prev = i.checked_sub(1).map(|j| all[j]);
    let next = all.get(i + 1).copied();
    let o = l.other();
    let href = url::post(l, slug);
    let link = abs(&href);
    let alt = st.alternates("yazilar", p);
    let mins = i18n::okuma_suresi(&p.body);
    let date = p.date.unwrap();
    let updated = p.data.get("updated").and_then(Value::as_str).map(crate::site::parse_date).unwrap_or(date);
    let tags = p.tags();
    let mut posting = json!({
        "@type": "BlogPosting", "@id": format!("{link}#post"), "headline": p.str("title"), "description": p.str("description"),
        "datePublished": iso(date), "dateModified": iso(updated),
        "author": { "@id": person_id() }, "publisher": { "@id": person_id() }, "isPartOf": { "@id": site_id() },
        "mainEntityOfPage": link, "url": link, "inLanguage": l.code(),
        "keywords": tags.iter().map(|x| etiket_adi(x)).collect::<Vec<_>>().join(", "),
        "image": abs(p.data.get("cover").and_then(Value::as_str).unwrap_or("/og.png")),
        "wordCount": js_word_count(&p.body), "timeRequired": format!("PT{mins}M"),
    });
    if let Some(a) = alt.get(&o) {
        posting["workTranslation"] = json!({ "@type": "BlogPosting", "url": abs(a), "inLanguage": o.code() });
    }
    let jsonld = vec![posting, crumbs(l, &[(s(&t["blogTitle"]), url::page(l, "blog")), (p.str("title").into(), href.clone())])];
    let mut head = format!(
        r#"<meta property="article:published_time" content="{}"><meta property="article:modified_time" content="{}"><meta property="article:author" content="{}">"#,
        iso(date),
        iso(updated),
        abs(&url::page(l, "about"))
    );
    for x in &tags {
        head.push_str(&format!(r#"<meta property="article:tag" content="{}">"#, attr_esc(&etiket_adi(x))));
    }
    let mut m = Meta::new(l, href.clone());
    m.page = Some("blog");
    m.title = Some(p.str("title").into());
    m.description = Some(p.str("description").into());
    m.alt = alt.clone();
    m.og_type = "article";
    m.image = p.data.get("cover").and_then(Value::as_str).map(str::to_owned);
    m.jsonld = jsonld;
    m.preload = Some("/img/bg-kutuphane.webp");
    m.buddy = Some(("reading".into(), say(l, "İyi okumalar! Bitince bir sonrakine geçeriz.", "Enjoy! We'll move on to the next one after.")));
    m.head = head;
    let toc: Vec<_> = p.headings.iter().filter(|h| h.depth == 2).collect();
    let enc = encode_uri_component;
    let data = json!({
        "p": vm::post(l, p),
        "cover": p.data.get("cover"),
        "html": p.html,
        "blog": url::page(l, "blog"),
        "other_href": alt.get(&o),
        "other_lang": o.code(),
        "other_note": st.t(o)["otherLang"],
        "toc": if toc.len() > 2 { json!(toc) } else { Value::Null },
        "link": link,
        "share_x": format!("https://x.com/intent/post?text={}&url={}&via=iamcanturk", enc(p.str("title")), enc(&link)),
        "share_li": format!("https://www.linkedin.com/sharing/share-offsite/?url={}", enc(&link)),
        "prev": prev.map(|x| json!({ "href": url::post(l, &x.slug), "title": x.str("title") })),
        "next": next.map(|x| json!({ "href": url::post(l, &x.slug), "title": x.str("title") })),
    });
    Ok(Some(render_string("pages.post", m, data)?))
}

fn attr_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}

/// `body.split(/\s+/).length`: baştaki boşluk boş bir parça sayar
fn js_word_count(body: &str) -> usize {
    let n = body.split_whitespace().count();
    n + usize::from(body.starts_with(char::is_whitespace)) + usize::from(body.ends_with(char::is_whitespace))
}

// ---------- Projeler ----------

pub fn projects(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let list = st.projects(l);
    let home = url::page(l, "projects");
    let jsonld = vec![
        json!({ "@type": "CollectionPage", "name": t["projectsTitle"], "url": abs(&home), "inLanguage": l.code(),
            "mainEntity": { "@type": "ItemList", "itemListElement": list.iter().enumerate().map(|(i, p)| json!({ "@type": "ListItem", "position": i + 1, "url": abs(&url::project(l, &p.slug)), "name": p.str("title") })).collect::<Vec<_>>() } }),
        crumbs(l, &[(s(&t["projectsTitle"]), home.clone())]),
    ];
    let mut m = Meta::new(l, home).pages("projects");
    m.page = Some("projects");
    m.title = Some(s(&t["projectsTitle"]));
    m.description = Some(say(
        l,
        "Açık kaynak araçlar: MorseForge (Mors eğitmeni), DoctorDock (Docker teşhisi), Erklig (backdoor tespiti) ve MergenFlow (freelancer SaaS).",
        "Open-source tools: MorseForge (Morse code trainer), DoctorDock (Docker diagnostics), Erklig (backdoor detection) and MergenFlow (freelancer SaaS).",
    ));
    m.jsonld = jsonld;
    m.buddy = Some(("present".into(), say(l, "Hepsi açık kaynak. Yıldız atmayı unutma!", "All open source. Don't forget to star them!")));
    let projects: Vec<Value> = list.iter().map(|p| vm::project(l, p)).collect();
    Ok(Some(render_string("pages.projects", m, json!({ "projects": projects }))?))
}

pub fn project(l: Lang, slug: &str) -> Page {
    let st = site();
    let t = st.t(l);
    let all = st.projects(l);
    let Some(p) = all.iter().find(|p| p.slug == slug).copied() else { return Ok(None) };
    let d = &p.data;
    let href = url::project(l, slug);
    let mut sw = json!({
        "@type": "SoftwareSourceCode", "name": d["title"], "alternateName": format!("{} — {}", p.str("title"), p.str("tagline")),
        "description": d["description"], "url": abs(&href), "codeRepository": d["repo"], "programmingLanguage": d["tags"][0],
        "author": { "@id": person_id() }, "inLanguage": l.code(),
    });
    if let Some(lic) = d.get("license").and_then(Value::as_str) {
        sw["license"] = json!(format!("https://opensource.org/licenses/{lic}"));
    }
    if let Some(y) = d.get("year").and_then(Value::as_i64) {
        sw["dateCreated"] = json!(y.to_string());
    }
    if let Some(site_url) = d.get("site").and_then(Value::as_str) {
        sw["sameAs"] = json!([site_url]);
    }
    let jsonld = vec![sw, crumbs(l, &[(s(&t["projectsTitle"]), url::page(l, "projects")), (p.str("title").into(), href.clone())])];
    let mut m = Meta::new(l, href);
    m.page = Some("projects");
    m.title = Some(format!("{} — {}", p.str("title"), p.str("tagline")));
    m.description = Some(p.str("description").into());
    m.alt = st.alternates("projeler", p);
    m.jsonld = jsonld;
    let pose = d.get("pose").and_then(Value::as_str).unwrap_or("laptop");
    m.buddy = Some((
        pose.into(),
        if l.tr() { format!("{} hakkında her şey burada.", p.str("title")) } else { format!("Everything about {}.", p.str("title")) },
    ));
    let others: Vec<Value> = all
        .iter()
        .filter(|x| x.id != p.id)
        .map(|x| json!({ "href": url::project(l, &x.slug), "title": x.str("title"), "tagline": x.str("tagline") }))
        .collect();
    let data = json!({ "d": d, "pose": pose, "html": p.html, "others": others, "projects": url::page(l, "projects") });
    Ok(Some(render_string("pages.project", m, data)?))
}

// ---------- Güvenlik ----------

pub fn security(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let list = st.cves(l);
    let home = url::page(l, "security");
    let jsonld = vec![
        json!({ "@type": "CollectionPage", "name": t["secTitle"], "description": t["secText"], "url": abs(&home), "inLanguage": l.code(),
            "mainEntity": { "@type": "ItemList", "itemListElement": list.iter().enumerate().map(|(i, c)| json!({ "@type": "ListItem", "position": i + 1, "url": abs(&url::cve(l, &c.slug)), "name": format!("{}: {}", c.str("cve"), c.str("title")) })).collect::<Vec<_>>() } }),
        crumbs(l, &[(s(&t["secTitle"]), home.clone())]),
    ];
    let mut m = Meta::new(l, home).pages("security");
    m.page = Some("security");
    m.title = Some(s(&t["secTitle"]));
    m.description = Some(s(&t["secText"]));
    m.jsonld = jsonld;
    m.buddy = Some(("magnify".into(), say(l, "Bir açık mı buldun? Aşağıda nasıl bildireceğin yazıyor.", "Found a vulnerability? Here's how to report it.")));
    let data = json!({
        "cves": list.iter().map(|c| vm::cve(l, c)).collect::<Vec<_>>(),
        "count": i18n::tf(&t["secCount"], &[list.len().to_string()]),
        "contact": url::page(l, "contact"),
        "txt0": s(&t["secTxt"][0]).chars().skip(2).collect::<String>(),
    });
    Ok(Some(render_string("pages.security", m, data)?))
}

pub fn cve(l: Lang, slug: &str) -> Page {
    let st = site();
    let t = st.t(l);
    let Some(c) = st.cves(l).into_iter().find(|c| c.slug == slug) else { return Ok(None) };
    let d = &c.data;
    let href = url::cve(l, slug);
    let jsonld = vec![
        json!({ "@type": "TechArticle", "headline": format!("{}: {}", c.str("cve"), c.str("title")), "description": d["summary"], "url": abs(&href),
            "datePublished": iso(c.date.unwrap()), "author": { "@id": person_id() }, "inLanguage": l.code(),
            // SoftwareApplication Google'da puan/yorum ister (Ahrefs rich results hatası, 21 Ekim); etkilenen ürün kaynak kod olarak verilir
            "about": { "@type": "SoftwareSourceCode", "name": d["product"], "version": format!("< {}", c.str("fixed")), "runtimePlatform": "macOS" },
            "identifier": d["cve"], "citation": d["refs"].as_array().map(|a| a.iter().map(|r| r["url"].clone()).collect::<Vec<_>>()).unwrap_or_default(),
            "keywords": format!("{}, CVSS {}, {}", c.str("cve"), i18n::js_num(d["cvss"].as_f64().unwrap_or(0.0)), c.str("product")) }),
        crumbs(l, &[(s(&t["secTitle"]), url::page(l, "security")), (c.str("cve").into(), href.clone())]),
    ];
    let mut m = Meta::new(l, href);
    m.page = Some("security");
    m.title = Some(format!("{}: {}", c.str("cve"), c.str("title")));
    m.head_title = d.get("seoTitle").and_then(Value::as_str).map(|x| format!("{x} · Can Türk"));
    m.description = Some(c.str("summary").into());
    m.alt = st.alternates("guvenlik", c);
    m.og_type = "article";
    m.jsonld = jsonld;
    m.buddy = Some(("magnify".into(), say(l, "Güncellemeyi yaptın mı?", "Did you update?")));
    let data = json!({ "c": vm::cve(l, c), "html": c.html, "security": url::page(l, "security") });
    Ok(Some(render_string("pages.cve", m, data)?))
}

// ---------- Pixel Shorts listesi ----------

pub fn shorts(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let mut live = st.live_shorts();
    live.reverse();
    let home = url::page(l, "shorts");
    let items: Vec<Value> = live.iter().map(|x| vm::short(l, x)).collect();
    let jsonld = vec![
        json!({ "@type": "CollectionPage", "name": "Pixel Shorts", "url": abs(&home), "inLanguage": l.code(), "description": t["shortsText"],
            "mainEntity": { "@type": "ItemList", "itemListElement": items.iter().enumerate().map(|(i, x)| json!({ "@type": "ListItem", "position": i + 1, "url": abs(x["href"].as_str().unwrap()), "name": x["title"] })).collect::<Vec<_>>() } }),
        crumbs(l, &[("Pixel Shorts".into(), home.clone())]),
    ];
    let mut m = Meta::new(l, home).pages("shorts");
    m.page = Some("shorts");
    m.title = Some(s(&t["shortsTitle"]));
    m.head_title = Some(say(l, "Pixel Shorts: 30 saniyelik teknoloji videoları · Can Türk", "Pixel Shorts: 30-second tech videos · Can Türk"));
    m.description = Some(s(&t["shortsText"]));
    m.jsonld = jsonld;
    m.buddy = Some(("point_viewer".into(), say(l, "Bir bölümü aç, metni ve kontrol listesi de içinde.", "Open an episode: script and checklist are inside.")));
    let data = json!({
        "shorts": items,
        "live_text": i18n::tf(&t["shortsLiveText"], &[live.len().to_string()]),
        "social": vm::social_items(),
    });
    Ok(Some(render_string("pages.shorts", m, data)?))
}

// ---------- Hakkımda ----------

pub fn about(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let a = &st.about[l.code()];
    let faq = sss(l);
    let home = url::page(l, "about");
    let jsonld = vec![
        sss_ld(l, &faq),
        json!({ "@type": "ProfilePage", "url": abs(&home), "inLanguage": l.code(), "mainEntity": { "@id": person_id() }, "dateModified": iso(crate::site::now()) }),
        crumbs(l, &[(s(&t["aboutTitle"]), home.clone())]),
    ];
    let mut m = Meta::new(l, home).pages("about");
    m.page = Some("about");
    m.title = Some(s(&t["aboutTitle"]));
    m.head_title = Some(say(l, "Hakkımda: Can Türk, uygulama güvenliği mühendisi", "About Can Türk, application security engineer"));
    m.description = Some(s(&t["aboutText"]));
    m.og_type = "profile";
    m.jsonld = jsonld;
    m.buddy = Some(("wave".into(), say(l, "Selam! Biraz kendimden bahsedeyim.", "Hi! Let me tell you a bit about myself.")));
    let bold = regex::Regex::new(r"\*\*([^*]+)\*\*").unwrap();
    let story: Vec<String> = a["story"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| bold.replace_all(&s(p).replace('&', "&amp;").replace('<', "&lt;"), "<strong>$1</strong>").into_owned())
        .collect();
    let link = regex::Regex::new(r"(https://[^\s),]+[^\s),.])").unwrap();
    let faq: Vec<Value> = faq
        .iter()
        .map(|x| json!({ "q": x.q, "a": link.replace_all(&x.a, "<a href=\"$1\">$1</a>").into_owned() }))
        .collect();
    let data = json!({
        "A": a,
        "story": story,
        "faq": faq,
        "cv": if l.tr() { "/dosya/cv-tr.pdf" } else { "/dosya/cv-en.pdf" },
        "contact": url::page(l, "contact"),
    });
    Ok(Some(render_string("pages.about", m, data)?))
}

// ---------- İletişim ----------

pub fn contact(l: Lang) -> Page {
    let st = site();
    let t = st.t(l);
    let home = url::page(l, "contact");
    let jsonld = vec![
        json!({ "@type": "ContactPage", "url": abs(&home), "inLanguage": l.code(), "about": { "@id": person_id() } }),
        crumbs(l, &[(s(&t["contactTitle"]), home.clone())]),
    ];
    let mut m = Meta::new(l, home.clone()).pages("contact");
    m.page = Some("contact");
    m.title = Some(s(&t["contactTitle"]));
    m.description = Some(s(&t["contactText"]));
    m.jsonld = jsonld;
    m.buddy = Some(("headset".into(), say(l, "Genelde aynı gün dönüyorum.", "I usually reply the same day.")));
    // E-posta adresi sayfaya parçalı yazılır, tarayıcıda birleştirilir (basit bot koruması)
    let data = json!({ "home": home, "parts": ["iamcanturk", "gmail.com"], "social": vm::social_items() });
    Ok(Some(render_string("pages.contact", m, data)?))
}
