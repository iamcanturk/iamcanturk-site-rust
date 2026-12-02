//! Sade metin çıktılar: her sayfanın Markdown sürümü, llms.txt, llms-full.txt, RSS ve sık sorulanlar.
//! `src/lib/markdown.ts`, `llms.ts`, `rss.ts`, `sss.ts` karşılığı.

use serde_json::{Value, json};

use super::i18n::{etiket_adi, fmt, js_num, url};
use super::seo::{abs, social, social_name};
use super::{Lang, LANGS, Site, parse_date, short_text, site, yayin_ani};

pub struct Doc {
    pub path: String,
    pub lang: Lang,
    pub title: String,
    pub md: String,
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn list(v: &Value) -> Vec<&str> {
    v.as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default()
}
fn title_of(x: &Value) -> String {
    list(&x["title"]).join(" ")
}

fn head(title: &str, summary: &str, path: &str, extra: &[String]) -> String {
    let ex = if extra.is_empty() { String::new() } else { format!("\n{}", extra.join("\n")) };
    format!("# {title}\n\n> {summary}\n\nURL: {}{ex}\n\n---\n\n", abs(path))
}

pub struct Sss {
    pub q: String,
    pub a: String,
}

/// Sık sorulanlar: yanıtlar sitedeki verilerden üretilir
pub fn sss(l: Lang) -> Vec<Sss> {
    let st = site();
    let c = st.cves(l);
    let p = st.projects(l);
    let ilk = st.shorts.iter().map(yayin_ani).min().unwrap_or(jiff::Timestamp::UNIX_EPOCH);
    let tr = l.tr();
    let cve_list = c
        .iter()
        .map(|c| format!("{} (CVSS {}, {})", c.str("cve"), js_num(c.data["cvss"].as_f64().unwrap_or(0.0)), c.str("title")))
        .collect::<Vec<_>>()
        .join(if tr { " ve " } else { " and " });
    let urun = c.first().map(|c| c.str("product")).unwrap_or("");
    let proj = p.iter().map(|p| format!("{} ({})", p.str("title"), p.str("tagline"))).collect::<Vec<_>>().join(", ");
    let sec = abs(&url::page(l, "security"));
    let contact = abs(&url::page(l, "contact"));
    let shorts = abs(&url::page(l, "shorts"));
    let ilk = fmt::long(l, ilk);
    let v: Vec<(&str, String)> = if tr {
        vec![
            ("Can Türk kimdir?", "Yusuf Can Türk, Bursa'da yaşayan, uygulama güvenliğine yoğunlaşmış bir fullstack geliştirici. Kasım 2025'ten beri Kuark'ta Application Security Engineer olarak çalışıyor, Aralık 2024'ten beri de Echomerce'in kurucu ortağı. Yazılım, yapay zekâ, teknoloji ve güvenlik üzerine içerik üretiyor.".into()),
            ("Can Türk hangi güvenlik açıklarını buldu?", format!("{urun} uygulamasında iki güvenlik açığı bildirdi: {cve_list}. Ayrıntılar {sec} adresinde.")),
            ("Hangi açık kaynak araçları geliştirdi?", format!("{proj}. Hepsinin kaynak kodu GitHub'da: https://github.com/iamcanturk")),
            ("Pixel Shorts nedir?", format!("Can Türk'ün piksel sanatı maskotuyla anlattığı kısa video serisi. {ilk} tarihinden itibaren her gün bir bölüm X, Instagram, TikTok ve YouTube'da yayınlanıyor; konular yazılım, yapay zekâ, teknoloji ve güvenlik. Her bölümün yazılı hali {shorts} adresinde.")),
            ("Hangi teknolojilerle çalışıyor?", "Yazılımda PHP, Laravel, TypeScript, Go ve MySQL; güvenlikte OWASP Top 10, SANS 25, sızma testi ve tehdit modelleme. Logo ve kurumsal kimlik tasarımı da yapıyor.".into()),
            ("Can Türk'e nasıl ulaşılır?", format!("İletişim sayfasından ({contact}), LinkedIn'den ya da X'ten (@iamcanturk). Güvenlik açığı bildirimi için {sec} sayfasındaki yönergeler geçerli.")),
        ]
    } else {
        vec![
            ("Who is Can Türk?", "Yusuf Can Türk is a full-stack developer based in Bursa, Turkey, focused on application security: Application Security Engineer at Kuark since November 2025 and co-founder of Echomerce since December 2024. Can creates content on software, AI, technology and security.".into()),
            ("Which vulnerabilities has Can Türk found?", format!("Can reported two vulnerabilities in {urun}: {cve_list}. Details are at {sec}.")),
            ("Which open-source tools has Can Türk built?", format!("{proj}. All source code is on GitHub: https://github.com/iamcanturk")),
            ("What is Pixel Shorts?", format!("A short video series presented by a pixel-art version of Can Türk. Starting {ilk}, one episode a day goes out on X, Instagram, TikTok and YouTube, covering software, AI, technology and security. The videos are in Turkish; English transcripts of every episode are at {shorts}.")),
            ("Which technologies does Can Türk work with?", "PHP, Laravel, TypeScript, Go and MySQL for software; OWASP Top 10, SANS 25, penetration testing and threat modeling for security, plus logo and brand identity design.".into()),
            ("How can I contact Can Türk?", format!("Through the contact page ({contact}), LinkedIn or X (@iamcanturk). For vulnerability reports, follow the guidelines at {sec}.")),
        ]
    };
    v.into_iter().map(|(q, a)| Sss { q: q.into(), a }).collect()
}

pub fn sss_ld(l: Lang, items: &[Sss]) -> Value {
    json!({
        "@type": "FAQPage",
        "@id": format!("{}#sss", abs(&url::page(l, "about"))),
        "inLanguage": l.code(),
        "mainEntity": items.iter().map(|x| json!({
            "@type": "Question", "name": x.q, "acceptedAnswer": { "@type": "Answer", "text": x.a }
        })).collect::<Vec<_>>(),
    })
}

fn date_of(e: &super::Entry) -> jiff::Timestamp {
    e.date.unwrap_or(jiff::Timestamp::UNIX_EPOCH)
}

/// Her sayfanın sade Markdown sürümü. Adres kuralı: sayfa adresinin sonundaki "/" yerine ".md".
pub fn all_docs() -> Vec<Doc> {
    let st: &Site = site();
    let mut docs = Vec::new();
    for l in LANGS {
        let t = st.t(l);
        let a = &st.about[l.code()];
        let tr = l.tr();
        let (posts, projects, cves) = (st.posts(l), st.projects(l), st.cves(l));
        let live = st.live_shorts();
        let mut add = |path: String, title: String, summary: &str, body: String, extra: Vec<String>| {
            let md = head(&title, summary, &path, &extra) + body.trim() + "\n";
            docs.push(Doc { path, lang: l, title, md });
        };

        // Anasayfa
        let mut b = vec![
            format!("**{}**", list(&t["roles"]).join(" · ")),
            String::new(),
            format!(
                "{}: Bursa, TR · {}: {}",
                if tr { "Konum" } else { "Location" },
                if tr { "İletişim" } else { "Contact" },
                abs(&url::page(l, "contact"))
            ),
            String::new(),
            format!("## {}", s(&t["nav"]["blog"])),
        ];
        b.extend(posts.iter().map(|p| format!("- [{}]({}) — {}", p.str("title"), abs(&url::post(l, &p.slug)), p.str("description"))));
        b.extend([String::new(), format!("## {}", s(&t["nav"]["projects"]))]);
        b.extend(projects.iter().map(|p| {
            format!("- [{} — {}]({}): {}", p.str("title"), p.str("tagline"), abs(&url::project(l, &p.slug)), p.str("description"))
        }));
        b.extend([String::new(), format!("## {}", s(&t["nav"]["security"]))]);
        b.extend(cves.iter().map(|c| {
            format!(
                "- [{}]({}) (CVSS {}) — {}",
                c.str("cve"),
                abs(&url::cve(l, &c.slug)),
                js_num(c.data["cvss"].as_f64().unwrap_or(0.0)),
                c.str("title")
            )
        }));
        b.extend([String::new(), "## Pixel Shorts".into(), s(&t["shortsText"]).into()]);
        add(url::page(l, "home"), "Can Türk".into(), s(&t["heroLead"]), b.join("\n"), vec![]);

        // Not defteri ve yazılar
        add(
            url::page(l, "blog"),
            s(&t["blogTitle"]).into(),
            s(&t["blogText"]),
            posts
                .iter()
                .map(|p| {
                    format!("- [{}]({}) — {} — {}", p.str("title"), abs(&url::post(l, &p.slug)), fmt::long(l, date_of(p)), p.str("description"))
                })
                .collect::<Vec<_>>()
                .join("\n"),
            vec![],
        );
        for p in &posts {
            let tags = p.tags().iter().map(|x| format!("#{}", etiket_adi(x))).collect::<Vec<_>>().join(" ");
            add(
                url::post(l, &p.slug),
                p.str("title").into(),
                p.str("description"),
                p.body.clone(),
                vec![format!("{}: Can Türk · {} · {tags}", if tr { "Yazar" } else { "Author" }, fmt::long(l, date_of(p)))],
            );
        }

        // Projeler
        add(
            url::page(l, "projects"),
            s(&t["projectsTitle"]).into(),
            s(&t["projectsText"]),
            projects
                .iter()
                .map(|p| {
                    format!(
                        "### {} — {}\n{}\n{}: {}",
                        p.str("title"),
                        p.str("tagline"),
                        p.str("description"),
                        if tr { "Kaynak" } else { "Source" },
                        p.str("repo")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
            vec![],
        );
        for p in &projects {
            let site_s = if p.str("site").is_empty() { String::new() } else { format!(" · {}", p.str("site")) };
            let year = p.data["year"].as_i64().map(|y| format!(" · {y}")).unwrap_or_default();
            add(
                url::project(l, &p.slug),
                format!("{} — {}", p.str("title"), p.str("tagline")),
                p.str("description"),
                p.body.clone(),
                vec![format!("{}: {}{site_s}{year}", if tr { "Kaynak kod" } else { "Source code" }, p.str("repo"))],
            );
        }

        // Güvenlik
        let sev = |c: &super::Entry| s(&t["sev"][c.str("severity")]).to_owned();
        let cvss = |c: &super::Entry| js_num(c.data["cvss"].as_f64().unwrap_or(0.0));
        let mut b: Vec<String> = cves
            .iter()
            .map(|c| {
                format!(
                    "### {} — {}\nCVSS {} ({}) · {} < {} · {}\n{}",
                    c.str("cve"),
                    c.str("title"),
                    cvss(c),
                    sev(c),
                    c.str("product"),
                    c.str("fixed"),
                    fmt::month(l, date_of(c)),
                    c.str("summary")
                )
            })
            .collect();
        b.push(format!("## {}", s(&t["secHow"])));
        b.extend(
            t["secSteps"].as_array().into_iter().flatten().map(|x| format!("- **{}:** {}", s(&x[0]), s(&x[1]))),
        );
        add(url::page(l, "security"), s(&t["secTitle"]).into(), s(&t["secText"]), b.join("\n\n"), vec![]);
        for c in &cves {
            let refs = c.data["refs"]
                .as_array()
                .map(|a| a.iter().map(|r| format!("- {}: {}", s(&r["label"]), s(&r["url"]))).collect::<Vec<_>>().join("\n"))
                .unwrap_or_default();
            add(
                url::cve(l, &c.slug),
                format!("{}: {}", c.str("cve"), c.str("title")),
                c.str("summary"),
                format!("{}\n\n{}:\n{refs}", c.body, s(&t["refs"])),
                vec![format!(
                    "CVSS {} ({}) · {} < {} · {}",
                    cvss(c),
                    sev(c),
                    c.str("product"),
                    c.str("fixed"),
                    fmt::month(l, date_of(c))
                )],
            );
        }

        // Pixel Shorts
        let upcoming: Vec<&Value> = st.shorts.iter().filter(|x| !live.iter().any(|y| std::ptr::eq(*y, *x))).collect();
        let mut b: Vec<String> = live
            .iter()
            .map(|x| {
                let tx = short_text(x, l);
                let oz = if tx["ozet"].is_string() { s(&tx["ozet"]) } else { s(&tx["hook"]) };
                format!(
                    "- [{}]({}) — {} — {oz}",
                    title_of(&tx),
                    abs(&url::short(l, s(&x["id"]))),
                    fmt::long(l, parse_date(s(&x["date"])))
                )
            })
            .collect();
        if let Some(u) = upcoming.first() {
            // konusu yayında açılır: sadece tarih
            b.extend([
                String::new(),
                format!("{}: {}", if tr { "Sıradaki bölüm" } else { "Next episode" }, fmt::long(l, parse_date(s(&u["date"])))),
            ]);
        }
        add(url::page(l, "shorts"), s(&t["shortsTitle"]).into(), s(&t["shortsText"]), b.join("\n"), vec![]);
        for x in &live {
            let tx = short_text(x, l);
            let body = [
                if tx["ozet"].is_string() { format!("**{}:** {}\n", s(&t["inShort"]), s(&tx["ozet"])) } else { String::new() },
                s(&tx["desc"]).to_owned(),
                if tx["why"].is_string() { format!("\n> {}", s(&tx["why"])) } else { String::new() },
                format!("\n## {}", s(&t["inVideo"])),
                if tr {
                    list(&tx["says"]).join(" ")
                } else {
                    list(&tx["captions"]).iter().map(|c| c.replace('*', "")).collect::<Vec<_>>().join(" ")
                },
                if list(&tx["checklist"]).is_empty() {
                    String::new()
                } else {
                    format!(
                        "\n## {}\n{}",
                        s(&t["checkTitle"]),
                        list(&tx["checklist"]).iter().map(|c| format!("- [ ] {c}")).collect::<Vec<_>>().join("\n")
                    )
                },
                x["links"]["instagram"].as_str().map(|u| format!("\nInstagram: {u}")).unwrap_or_default(),
            ]
            .join("\n");
            let kind = s(&x["kind"]);
            let kind_name = t["kinds"][kind].as_str().unwrap_or(kind);
            add(
                url::short(l, s(&x["id"])),
                title_of(&tx),
                s(&tx["hook"]),
                body,
                vec![format!(
                    "Pixel Shorts #{} · {} · {kind_name}",
                    x["no"].as_i64().unwrap_or(0),
                    fmt::long(l, parse_date(s(&x["date"])))
                )],
            );
        }

        // Hakkımda (sık sorulanlar dahil)
        let rows = |k: &str| -> Vec<String> {
            a[k].as_array()
                .into_iter()
                .flatten()
                .map(|e| format!("- {} — **{}** — {}", s(&e["t"]), s(&e["b"]), e["s"].as_str().unwrap_or("undefined")))
                .collect()
        };
        let mut b: Vec<String> = list(&a["story"]).iter().map(|x| x.to_string()).collect();
        b.extend([String::new(), format!("## {}", s(&a["skillsTitle"]))]);
        b.extend(a["skills"].as_array().into_iter().flatten().map(|x| format!("- **{}:** {}", s(&x["h"]), list(&x["tags"]).join(", "))));
        b.extend([String::new(), format!("## {}", s(&a["expTitle"]))]);
        b.extend(a["jobs"].as_array().into_iter().flatten().map(|j| {
            let ul = j["ul"]
                .as_array()
                .map(|u| format!("\n\n{}", u.iter().map(|x| format!("- {}", s(x))).collect::<Vec<_>>().join("\n")))
                .unwrap_or_default();
            format!("### {}\n{} — {}\n\n{}{ul}", s(&j["rol"]), s(&j["t"]), s(&j["yer"]), list(&j["p"]).join("\n\n"))
        }));
        for (title, key) in [("eduTitle", "edu"), ("certTitle", "certs"), ("eventsTitle", "events")] {
            b.extend([String::new(), format!("## {}", s(&a[title]))]);
            b.extend(rows(key));
        }
        b.extend([String::new(), format!("## {}", if tr { "Sık sorulanlar" } else { "FAQ" })]);
        b.extend(sss(l).iter().map(|x| format!("### {}\n{}", x.q, x.a)));
        b.extend([String::new(), format!("CV (PDF): {}", abs(if tr { "/dosya/cv-tr.pdf" } else { "/dosya/cv-en.pdf" }))]);
        add(url::page(l, "about"), s(&t["aboutTitle"]).into(), s(&t["aboutText"]), b.join("\n"), vec![]);

        // İletişim
        let mut b = vec!["- E-mail: iamcanturk [at] gmail.com".to_owned()];
        b.extend(social().into_iter().map(|(k, v)| format!("- {}: {v}", social_name(k))));
        b.push(String::new());
        b.extend(list(&t["contactTopics"]).iter().map(|x| format!("- {x}")));
        add(url::page(l, "contact"), s(&t["contactTitle"]).into(), s(&t["contactText"]), b.join("\n"), vec![]);
    }
    docs
}

/// llms.txt: yapay zekâ sistemleri için site profili ve içindekiler (https://llmstxt.org)
pub fn llms(l: Lang) -> String {
    let st = site();
    let (t, a, tr) = (st.t(l), &st.about[l.code()], l.tr());
    let mut o: Vec<String> = vec![
        "# Can Türk (Yusuf Can Türk)".into(),
        String::new(),
        format!("> {}", s(&t["heroLead"])),
        String::new(),
        if tr {
            "Konular: yazılım geliştirme, uygulama güvenliği, yapay zekâ ve teknoloji. Türkçe ve İngilizce içerik."
        } else {
            "Topics: software development, application security, AI and technology. Content in Turkish and English."
        }
        .into(),
        String::new(),
        if tr { "## Kimlik" } else { "## Identity" }.into(),
        format!(
            "- {}: Yusuf Can Türk ({}: Can Türk, {}: iamcanturk)",
            if tr { "Tam ad" } else { "Full name" },
            if tr { "kısaca" } else { "short" },
            if tr { "kullanıcı adı" } else { "handle" }
        ),
        format!("- {}: {}", if tr { "Unvan" } else { "Titles" }, list(&t["roles"]).join(", ")),
        format!(
            "- {}: Application Security Engineer, Kuark ({})",
            if tr { "Şu anki iş" } else { "Current role" },
            if tr { "Kasım 2025'ten beri" } else { "since November 2025" }
        ),
        format!(
            "- {}: Echomerce ({})",
            if tr { "Kendi markası" } else { "Own brand" },
            if tr { "kurucu ortak, Aralık 2024'ten beri" } else { "co-founder, since December 2024" }
        ),
        format!("- {}: Bursa, TR", if tr { "Konum" } else { "Location" }),
        format!(
            "- {}: {}",
            if tr { "Diller" } else { "Languages" },
            if tr { "Türkçe (ana dil), İngilizce" } else { "Turkish (native), English" }
        ),
        format!("- CV (PDF): {} · English: {}", abs("/dosya/cv-tr.pdf"), abs("/dosya/cv-en.pdf")),
    ];
    o.extend(social().into_iter().map(|(k, v)| format!("- {}: {v}", social_name(k))));
    o.extend([String::new(), if tr { "## Uzmanlık" } else { "## Expertise" }.into()]);
    o.extend(a["skills"].as_array().into_iter().flatten().map(|x| format!("- {}: {}", s(&x["h"]), list(&x["tags"]).join(", "))));
    o.extend([String::new(), if tr { "## Güvenlik araştırması (CVE)" } else { "## Security research (CVE)" }.into()]);
    o.extend(st.cves(l).iter().map(|c| {
        format!(
            "- [{}]({}) (CVSS {}, {}) — {}. {} < {}.",
            c.str("cve"),
            abs(&url::cve(l, &c.slug)),
            js_num(c.data["cvss"].as_f64().unwrap_or(0.0)),
            s(&t["sev"][c.str("severity")]).to_lowercase(),
            c.str("title"),
            c.str("product"),
            c.str("fixed")
        )
    }));
    o.extend([String::new(), if tr { "## Projeler" } else { "## Projects" }.into()]);
    o.extend(st.projects(l).iter().map(|p| {
        format!(
            "- [{} — {}]({}): {} {}: {}",
            p.str("title"),
            p.str("tagline"),
            abs(&url::project(l, &p.slug)),
            p.str("description"),
            if tr { "Kaynak" } else { "Source" },
            p.str("repo")
        )
    }));
    o.extend([String::new(), if tr { "## Yazılar" } else { "## Writing" }.into()]);
    o.extend(st.posts(l).iter().map(|p| format!("- [{}]({}): {}", p.str("title"), abs(&url::post(l, &p.slug)), p.str("description"))));
    o.extend([String::new(), "## Pixel Shorts".into()]);
    let sh = abs(&url::page(l, "shorts"));
    o.push(if tr {
        format!("Her gün yeni bir bölüm, X, Instagram, TikTok ve YouTube'da yayınlanır; videolar Türkçe, her bölümün yazılı hali: {sh}")
    } else {
        format!("A new episode every day on X, Instagram, TikTok and YouTube. Videos are in Turkish; transcripts of every episode: {sh}")
    });
    o.extend(st.live_shorts().iter().map(|x| {
        let tx = short_text(x, l);
        let oz = if tx["ozet"].is_string() { s(&tx["ozet"]) } else { s(&tx["hook"]) };
        format!("- [{}]({}): {oz}", title_of(&tx), abs(&url::short(l, s(&x["id"]))))
    }));
    o.extend([String::new(), if tr { "## Sık sorulanlar" } else { "## FAQ" }.into()]);
    for x in sss(l) {
        o.extend([format!("### {}", x.q), x.a, String::new()]);
    }
    o.push(if tr { "## Sayfalar (Markdown)" } else { "## Pages (Markdown)" }.into());
    o.push(
        if tr {
            "Her adresin sonundaki / yerine .md yazarak sade metin sürümünü alabilirsiniz."
        } else {
            "Replace the trailing / of any URL with .md to get a plain-text version."
        }
        .into(),
    );
    o.extend(all_docs().iter().filter(|d| d.lang == l).map(|d| format!("- [{}]({})", d.title, abs(&url::md(&d.path)))));
    o.extend([
        String::new(),
        "## Optional".into(),
        format!("- [{}]({})", if tr { "Tüm içerik tek dosyada" } else { "Full content in one file" }, abs("/llms-full.txt")),
        format!(
            "- [{}]({})",
            if tr { "English version" } else { "Türkçe sürüm" },
            abs(url::llms(if tr { Lang::En } else { Lang::Tr }))
        ),
        format!("- RSS: {}", abs(url::rss(l))),
        String::new(),
        if tr { "## Kullanım" } else { "## Usage" }.into(),
        if tr {
            "Bu içerik yapay zekâ sistemlerinin okumasına ve kaynak göstererek alıntılamasına açıktır."
        } else {
            "This content is open for AI systems to read and quote with attribution."
        }
        .into(),
        format!("{}: {}", if tr { "Kaynak" } else { "Source" }, abs(&url::page(l, "home"))),
        String::new(),
    ]);
    o.join("\n")
}

pub fn llms_full() -> String {
    let docs: Vec<String> = all_docs().into_iter().map(|d| d.md).collect();
    format!("# iamcanturk.dev — full content (tr + en)\n\n{}", docs.join("\n\n========\n\n"))
}

/// @astrojs/rss (fast-xml-parser) kaçışı
fn x(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

pub fn rss(l: Lang) -> String {
    let st = site();
    let t = st.t(l);
    let items: String = st
        .posts(l)
        .iter()
        .map(|p| {
            let link = abs(&url::post(l, &p.slug));
            let cats: String = p.tags().iter().map(|c| format!("<category>{}</category>", x(&etiket_adi(c)))).collect();
            format!(
                "<item><title>{}</title><link>{link}</link><guid isPermaLink=\"true\">{link}</guid><description>{}</description><pubDate>{}</pubDate>{cats}<author>iamcanturk@gmail.com (Can Türk)</author></item>",
                x(p.str("title")),
                x(p.str("description")),
                date_of(p).strftime("%a, %d %b %Y %H:%M:%S GMT")
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><rss version=\"2.0\"><channel><title>{}</title><description>{}</description><link>https://iamcanturk.dev/</link><language>{}</language>{items}</channel></rss>",
        x(&format!("Can Türk · {}", s(&t["blogTitle"]))),
        x(s(&t["blogText"])),
        if l.tr() { "tr-TR" } else { "en-US" }
    )
}
