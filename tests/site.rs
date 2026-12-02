//! Taşımanın kuralları: yayın saati, yönlendirmeler, tuzaklar ve başlıklar.
use laravel::testing::prelude::*;

/// İlk bölüm 20 Ekim 2026 21:00 (TSİ) yayında; 6-haneli-kod 23 Ekim 21:00'de.
fn ts(s: &str) -> jiff::Timestamp {
    s.parse().unwrap()
}

#[laravel::test]
async fn yayin_saati_gelmeyen_bolum_hicbir_yerde_gorunmez(app: Application) {
    // 23 Ekim 20:59 TSİ: bölüm bir dakika sonra açılacak
    app.travel_to(ts("2026-10-23T17:59:00Z"));
    for u in ["/shorts/6-haneli-kod/", "/en/shorts/6-haneli-kod/", "/shorts/6-haneli-kod.md", "/en/shorts/6-haneli-kod.md", "/og/shorts/6-haneli-kod-tr.jpg"] {
        app.get(u).await.assert_not_found();
    }
    for u in ["/shorts/", "/en/shorts/", "/sitemap.xml", "/llms.txt", "/llms-full.txt", "/", "/linkler/"] {
        app.get(u).await.assert_ok().assert_dont_see("6-haneli-kod");
    }

    // 21:00 TSİ: her yerde
    app.travel_to(ts("2026-10-23T18:00:00Z"));
    app.get("/shorts/6-haneli-kod/").await.assert_ok();
    app.get("/og/shorts/6-haneli-kod-tr.jpg").await.assert_ok();
    for u in ["/shorts/", "/sitemap.xml", "/llms.txt"] {
        app.get(u).await.assert_ok().assert_see("6-haneli-kod");
    }
}

#[laravel::test]
async fn sayfalar_sonda_egik_cizgiyle(app: Application) {
    app.get("/yazilar").await.assert_moved_permanently().assert_redirect_to("/yazilar/");
    app.get("/shorts?x=1").await.assert_moved_permanently().assert_redirect_to("/shorts/?x=1");
    app.get("/yazilar/").await.assert_ok();
    app.get("/rss.xml").await.assert_ok().assert_header("content-type", "text/xml; charset=utf-8");
}

#[laravel::test]
async fn eski_adresler(app: Application) {
    app.get("/tag/php/").await.assert_moved_permanently().assert_redirect_to("/etiket/php/");
    app.get("/guvenlik/feed/").await.assert_moved_permanently().assert_redirect_to("/guvenlik/");
    app.get("/blog/x/?lang=en").await.assert_moved_permanently().assert_redirect_to("/en/writing/");
}

#[laravel::test]
async fn tuzaklar_yasaklamaz_dalga_gecer(app: Application) {
    app.get("/.env")
        .await
        .assert_ok()
        .assert_header("x-powered-by", "nice-try/1.0")
        .assert_header("cache-control", "no-store")
        .assert_header_missing("content-security-policy");
    app.post("/wp-login.php").await.assert_ok().assert_header_contains("content-type", "text/html");
    app.get("/wp-login.php").header("cf-ipcountry", "DE").await.assert_ok().assert_see("Username or Email Address");
    app.get("/.htaccess").await.assert_forbidden();
}

#[laravel::test]
async fn ana_sayfa_dil_yonlendirmesi(app: Application) {
    let tarayici = "Mozilla/5.0";
    app.get("/").header("cf-ipcountry", "DE").header("user-agent", tarayici).await.assert_found().assert_redirect_to("/en/");
    app.get("/").header("cf-ipcountry", "TR").header("user-agent", tarayici).await.assert_ok();
    app.get("/").header("cf-ipcountry", "DE").header("user-agent", "Googlebot").await.assert_ok();
    app.get("/").header("cf-ipcountry", "DE").header("user-agent", tarayici).header("cookie", "dil=tr").await.assert_ok();
}

#[laravel::test]
async fn guvenlik_basliklari(app: Application) {
    app.get("/hakkimda/")
        .await
        .assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("strict-transport-security", "max-age=31536000")
        .assert_header_contains("content-security-policy", "frame-ancestors 'self'")
        .assert_header("cache-control", "public, max-age=0, must-revalidate");
    app.get("/").await.assert_header("vary", "Cookie").assert_header("cache-control", "private, max-age=0, must-revalidate");
    app.get("/olmayan/").await.assert_not_found().assert_see("404");
}
