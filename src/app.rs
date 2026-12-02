use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::SecurityHeaders;

use crate::http::middleware::site_headers;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            // Site durumsuz: oturum, çerez şifreleme ve CSRF yok (web grubu yerine grupsuz route'lar)
            routing.routes(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Önde nginx/Cloudflare var: gerçek IP X-Forwarded-For'dan okunur (tuzak kaydı için)
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            // Framework'ün iki başlığı yerine nginx'teki başlık seti
            middleware.remove::<SecurityHeaders>().append(site_headers);
        })
}

pub fn create() -> Application {
    configure().create()
}
