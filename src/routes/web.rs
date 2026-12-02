//! Bütün adresler Astro'nun ürettiği `dist/` ile aynı. Türkçe kökte, İngilizce /en/ altında.

use laravel::prelude::*;

use crate::http::handlers::{feeds, pages, special};
use crate::site::Lang::{self, En, Tr};

pub fn routes(route: &mut Router) {
    // Sabit sayfalar
    route.get("/", special::root);
    route.get("/en", async || special::home(En));
    route.get("/yazilar", async || html(Tr, pages::blog(Tr)));
    route.get("/en/writing", async || html(En, pages::blog(En)));
    route.get("/projeler", async || html(Tr, pages::projects(Tr)));
    route.get("/en/projects", async || html(En, pages::projects(En)));
    route.get("/guvenlik", async || html(Tr, pages::security(Tr)));
    route.get("/en/security", async || html(En, pages::security(En)));
    route.get("/shorts", async || html(Tr, pages::shorts(Tr)));
    route.get("/en/shorts", async || html(En, pages::shorts(En)));
    route.get("/hakkimda", async || html(Tr, pages::about(Tr)));
    route.get("/en/about", async || html(En, pages::about(En)));
    route.get("/iletisim", async || html(Tr, pages::contact(Tr)));
    route.get("/en/contact", async || html(En, pages::contact(En)));
    route.get("/linkler", async || html(Tr, special::links(Tr)));
    route.get("/en/links", async || html(En, special::links(En)));
    // Astro'nun 404 sayfaları doğrudan da açılıyordu (/404.html, /en/404/)
    route.get("/404.html", async || special::not_found(Tr).with_status(StatusCode::OK));
    route.get("/404", async || special::not_found(Tr).with_status(StatusCode::OK)); // nginx: try_files $uri.html
    route.get("/en/404", async || special::not_found(En).with_status(StatusCode::OK));

    // İçerik sayfaları (aynı adresin .md sürümü de buraya düşer)
    route.get("/etiket/{tag}", async |Params(t): Params<String>| detay(Tr, "/etiket/", &t, pages::tag));
    route.get("/en/tag/{tag}", async |Params(t): Params<String>| detay(En, "/en/tag/", &t, pages::tag));
    route.get("/proje/{slug}", async |Params(s): Params<String>| detay(Tr, "/proje/", &s, pages::project));
    route.get("/en/proje/{slug}", async |Params(s): Params<String>| detay(En, "/en/proje/", &s, pages::project));
    route.get("/guvenlik/{slug}", async |Params(s): Params<String>| detay(Tr, "/guvenlik/", &s, pages::cve));
    route.get("/en/security/{slug}", async |Params(s): Params<String>| detay(En, "/en/security/", &s, pages::cve));
    route.get("/en/shorts/{slug}", async |Params(s): Params<String>| detay(En, "/en/shorts/", &s, special::short));
    // Bölüm sayfası, videosu ve kapağı aynı yerde: saati gelmeyen bölümün hiçbiri açılmaz.
    // Route'lar public/ dosyalarından önce çalışır, bu yüzden dosyalar public/'te kalabilir.
    route.get("/shorts/{file}", special::short_or_media);
    route.get("/og/shorts/{file}", special::short_og);

    // Sade metin ve makine okuru çıktılar
    route.get("/rss.xml", async || feeds::rss(Tr));
    route.get("/en/rss.xml", async || feeds::rss(En));
    route.get("/llms.txt", async || feeds::llms(Tr));
    route.get("/en/llms.txt", async || feeds::llms(En));
    route.get("/llms-full.txt", feeds::llms_full);
    route.get("/sitemap.xml", feeds::sitemap);
    route.get("/sitemap-0.xml", feeds::sitemap);
    route.get("/sitemap-index.xml", feeds::sitemap_index);

    // public/'te dosya yoksa: kökteki yazılar (/dockerima-bir-doktor-yazdim/, eski WordPress adresleri),
    // her sayfanın .md sürümü, eski adres yönlendirmeleri, tuzaklar ve 404
    route.fallback(special::fallback);
}

/// `{slug}` ya da `{slug}.md`
fn detay(l: Lang, prefix: &str, slug: &str, f: fn(Lang, &str) -> pages::Page) -> laravel::Result<Response> {
    if slug.ends_with(".md") { Ok(special::md(&format!("{prefix}{slug}"))) } else { html(l, f(l, slug)) }
}

/// Sayfa varsa 200, yoksa dile göre 404 sayfası
pub fn html(l: Lang, page: pages::Page) -> laravel::Result<Response> {
    Ok(match page? {
        Some(h) => laravel::view::Html::raw(h).into_response(),
        None => special::not_found(l),
    })
}
