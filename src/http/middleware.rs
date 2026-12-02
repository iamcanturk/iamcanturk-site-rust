//! nginx'teki `guvenlik-basliklari.conf` ve konum başına Cache-Control kuralları.

use laravel::http::{IntoResponse, Next, Request, Response, middleware};

const GUVENLIK: [(&str, &str); 7] = [
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
    ("permissions-policy", "camera=(), microphone=(), geolocation=(), payment=(), usb=()"),
    ("x-frame-options", "SAMEORIGIN"),
    ("cross-origin-opener-policy", "same-origin"),
    (
        "content-security-policy",
        "default-src 'self'; script-src 'self' 'unsafe-inline' https://www.instagram.com https://static.cloudflareinsights.com https://www.googletagmanager.com; style-src 'self' 'unsafe-inline'; font-src 'self'; img-src 'self' data: https:; media-src 'self'; frame-src https://www.instagram.com; connect-src 'self' https://cloudflareinsights.com https://*.google-analytics.com https://*.analytics.google.com https://www.googletagmanager.com; base-uri 'self'; form-action 'self'; frame-ancestors 'self'; upgrade-insecure-requests",
    ),
    ("strict-transport-security", "max-age=31536000"),
];

/// Adrese göre önbellek süresi (nginx `location` blokları)
pub fn cache_control(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    if path == "/" {
        "private, max-age=0, must-revalidate"
    } else if path.starts_with("/build/") {
        "public, max-age=31536000, immutable"
    } else if ["webp", "png", "jpg", "jpeg", "gif", "svg", "ico", "mp4", "mp3", "pdf", "woff", "woff2"].contains(&ext.as_str()) {
        "public, max-age=2592000"
    } else if ext == "md" || matches!(path, "/llms.txt" | "/llms-full.txt" | "/en/llms.txt" | "/en/llms-full.txt") {
        "public, max-age=3600"
    } else {
        "public, max-age=0, must-revalidate"
    }
}

/// Sayfa adresleri "/" ile biter (nginx: `rewrite ^(.*[^/])$ $1/ permanent`). Uzantılı adresler (dosyalar) hariç.
fn egik_eksik(path: &str, response: &Response) -> bool {
    // /404 nginx'te $uri.html ile açılır (404/index.html yok), yönlenmez
    !path.ends_with('/')
        && path != "/404"
        && !path.rsplit('/').next().unwrap_or("").contains('.')
        && response.status() == laravel::http::StatusCode::OK
        && response.headers().get("content-type").is_some_and(|v| v.as_bytes().starts_with(b"text/html"))
        && response.headers().get("x-powered-by").is_none()
}

/// nginx'in kendi hata sayfası biçimi (403 ve 405); sunucu imzası yerine site adı
pub fn durum_sayfasi(kod: u16, ad: &str) -> Response {
    let govde = format!(
        "<html>\r\n<head><title>{kod} {ad}</title></head>\r\n<body>\r\n<center><h1>{kod} {ad}</h1></center>\r\n<hr><center>iamcanturk.dev</center>\r\n</body>\r\n</html>\r\n"
    );
    (laravel::http::StatusCode::from_u16(kod).unwrap(), govde)
        .into_response()
        .with_header("content-type", "text/html; charset=utf-8")
}

/// Oluşturulan sayfaların bellek önbelleği. İçerik açılışta okunur; bir sayfa ancak yeni bölüm yayına
/// girince (yayındaki bölüm sayısı) ya da yıl dönünce (alt bilgi) değişir. Dönem değişince hepsi atılır.
mod onbellek {
    use super::*;
    use axum::body::{Body, Bytes};
    use laravel::http::{HeaderMap, StatusCode};
    use std::collections::HashMap;
    use std::sync::{LazyLock, RwLock};

    type Donem = (usize, String);
    struct Kayit(StatusCode, HeaderMap, Bytes);
    static ONBELLEK: LazyLock<RwLock<(Donem, HashMap<String, Kayit>)>> = LazyLock::new(Default::default);
    /// Önbelleğe yalnızca bilinen sayfalar girer (200, sorgusuz); yine de üst sınır
    const EN_COK: usize = 4096;

    pub fn donem() -> Donem {
        (crate::site::site().live_shorts().len(), crate::site::now().strftime("%Y").to_string())
    }

    fn yanit(k: &Kayit) -> Response {
        let mut r = axum::http::Response::new(Body::from(k.2.clone()));
        *r.status_mut() = k.0;
        *r.headers_mut() = k.1.clone();
        Response::from_http(r)
    }

    pub fn al(d: &Donem, yol: &str) -> Option<Response> {
        let o = ONBELLEK.read().unwrap();
        (&o.0 == d).then(|| o.1.get(yol).map(yanit)).flatten()
    }

    /// Metin yanıtı (sayfa, XML, Markdown, CSS/JS) önbelleğe yazılır. Görseller ve tuzak yanıtları yazılmaz.
    pub async fn koy(d: Donem, yol: String, response: Response) -> Response {
        let tip = response.headers().get("content-type").map(|v| v.as_bytes()).unwrap_or_default();
        let metin = [&b"text/"[..], b"application/xml", b"application/rss", b"application/json", b"application/javascript"]
            .iter()
            .any(|p| tip.starts_with(p));
        if response.status() != StatusCode::OK
            || !metin
            || response.headers().contains_key("x-powered-by")
            || response.headers().contains_key("set-cookie")
        {
            return response;
        }
        let (parts, body) = response.into_http().into_parts();
        let Ok(bytes) = axum::body::to_bytes(body, 16 << 20).await else {
            return (StatusCode::INTERNAL_SERVER_ERROR, "").into_response();
        };
        let k = Kayit(parts.status, parts.headers, bytes);
        let r = yanit(&k);
        let mut o = ONBELLEK.write().unwrap();
        if o.0 != d {
            *o = (d, HashMap::new());
        }
        if o.1.len() < EN_COK {
            o.1.insert(yol, k);
        }
        r
    }
}

#[middleware]
pub async fn site_headers(request: Request, next: Next) -> Response {
    let path = request.uri().path().to_owned();
    let query = request.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    // nginx: rewrite ... permanent (sorgu dizesi korunur)
    if let Some(to) = crate::http::handlers::special::eski_adres(&path) {
        return laravel::http::Redirect::to(format!("{to}{query}")).permanent().into_response();
    }
    // Sorgulu adresler sınırsız olduğundan önbelleğe girmez. "/" yönlenmeyecekse herkese aynı TR ana sayfası.
    let onbellekli = (request.method() == laravel::http::Method::GET
        && query.is_empty()
        && (path != "/" || !crate::http::handlers::special::ingilizceye(&request)))
    .then(onbellek::donem);
    if let Some(r) = onbellekli.as_ref().and_then(|d| onbellek::al(d, &path)) {
        return r;
    }
    let mut response = next.run(request).await;
    // Gizli dosyalar (nginx: deny all) başlıksız 403; yanlış yöntem nginx gibi HTML'li 405
    if response.status() == laravel::http::StatusCode::FORBIDDEN {
        return response;
    }
    if response.status() == laravel::http::StatusCode::METHOD_NOT_ALLOWED {
        response = durum_sayfasi(405, "Not Allowed");
    }
    if egik_eksik(&path, &response) {
        return laravel::http::Redirect::to(format!("{path}/{query}")).permanent().into_response();
    }
    let durum = response.status();
    let h = response.headers_mut();
    // Tuzak yanıtları kendi başlıklarıyla gider (nginx'te /_tuzak/ konumu bu başlıkları eklemez)
    if h.get("x-powered-by").is_some_and(|v| v == "nice-try/1.0") {
        return response;
    }
    for (k, v) in GUVENLIK {
        h.insert(k, v.parse().unwrap());
    }
    // 404'te nginx /404.html'i sayfa kuralıyla verir
    let cc = if durum == laravel::http::StatusCode::NOT_FOUND { cache_control("/404.html") } else { cache_control(&path) };
    h.entry("cache-control").or_insert(cc.parse().unwrap());
    if path == "/" {
        h.insert("vary", "Cookie".parse().unwrap());
    }
    match onbellekli {
        Some(d) => onbellek::koy(d, path, response).await,
        None => response,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn onbellek() {
        use super::cache_control as c;
        assert_eq!(c("/"), "private, max-age=0, must-revalidate");
        assert_eq!(c("/build/assets/site-abc.css"), "public, max-age=31536000, immutable");
        assert_eq!(c("/img/a.WEBP"), "public, max-age=2592000");
        assert_eq!(c("/yazilar.md"), "public, max-age=3600");
        assert_eq!(c("/yazilar"), "public, max-age=0, must-revalidate");
    }
}
