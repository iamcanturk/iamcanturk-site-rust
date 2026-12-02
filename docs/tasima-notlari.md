# Taşıma notları: iamcanturk.dev, Astro → Laravel Rust

Kaynak: `iamcanturk/iamcanturk-site` (Astro 7.3.5, statik, nginx). Hedef: bu repo.
Biçim: tarih · ne oldu · neden / çözüm. Sayılar sadece ölçülenler.

## 2 Aralık 2026

### Araştırma
- Laravel Rust duyurusu: https://laravel.com/blog/introducing-laravel-for-rust (Taylor Otwell, 1 Ara 2026, "first beta", "near feature parity").
- Framework kodu: https://github.com/laravel/rust-framework (MIT, varsayılan dal `0.x`). Uygulama iskeleti: https://github.com/laravel/rust.
- Crate: https://crates.io/crates/laravel-rust. Sürümler: 0.1.0 (29 Kas), 0.1.1 (30 Kas), 0.1.2, 0.1.3, 0.1.4 (1 Ara). Sahipler: taylorotwell, andrevalentin. MSRV 1.99.
- "18x" iddiası Laravel'in kendi ölçümü: https://laravel.com/rust ("Measured on Laravel Cloud", 1.774 vs 97 req/s, 16 MB vs 134 MB bellek).
- Framework'te olanlar (docs/): routing, middleware, minijinja view, `vite()` helper, head metadata, `public/` statik dosya, `SecurityHeaders`, test istemcisi.
- **Eksik:** statik site üretimi (SSG) yok. Geçici çözüm: sunucu modu (Can'ın kararı).
- **Eksik:** Markdown desteği yok. Dokümanlar dış crate öneriyor (views.md, "markdown" crate). Geçici çözüm: `pulldown-cmark`.
- **Eksik:** kod renklendirme yok. Geçici çözüm: `syntect` + Shiki'nin github-dark-dimmed teması.

### Kararlar (Can, 2 Ara)
- Laravel Rust sunucu olarak çalışacak. nginx önde TLS için kalır.
- Ön yüz CSS/JS Vite ile yeniden derlenecek (dosya adları değişir, raporda açıklanır).
- Repo: `iamcanturk/iamcanturk-site-rust`, açık (public).
- Kurulanlar: rustup (rustc 1.100.1), oha (cargo install), nginx (Homebrew).

### Kurulum
- `laravel new` yerine iskelet elle kuruldu: `laravel-rust = "=0.1.4"`, `default-features = false`, sadece `minijinja`. Veritabanı, Inertia, kuyruk özelliği kapalı. Derleniyor.
- İlk `cargo build` (debug, soğuk önbellek): 1 dk 10 sn.
- **Hata:** `APP_KEY` boşken her istek 400 ya da 500 döndü. Çözüm: `key:generate` ile `.env`'e anahtar. `.env` repoya girmez.

### Referans çıktı
- `dist/` 12 Kasım'da derlenmiş, 499 dosya. HEAD'den temiz derleme (`astro build --outDir`): 487 dosya, 3,4 sn.
- Fark: 12 OG görseli (`og/shorts/*`). Bunlar `shorts.json`'dan çıkarılmış 6 bölümün eski dosyaları, hiçbir sayfa bağlantı vermiyor. Referans olarak temiz derleme alındı.
- 27 Pixel Shorts bölümünün hepsi yayında. Saat kuralı yine de taşınır ve testle doğrulanır.
- Sözlükler (`src/i18n.ts`, `src/data/hakkimda.ts`) `scripts/astro-veri-aktar.mjs` ile JSON'a çevrildi. Fonksiyon metinleri `{0}` yer tutuculu oldu, İngilizce tekil/çoğul `{ one, other }`.

## 3 Aralık 2026

### Port
- Her Astro görünümü (`src/views/*.astro`) bir handler + minijinja görünümü oldu: `src/http/handlers/{pages,special,feeds}.rs`, `resources/views/pages/*.html`. `Base.astro` → `src/http/page.rs` (başlık, meta, hreflang, JSON-LD hesabı) + `layouts/base.html`.
- Astro'nun scope'lu `<style>` blokları düz CSS dosyası oldu (`resources/css/{odalar,links,notfound,short,social}.css`). Genel seçiciler (`h1`, `p`) bileşenin kök sınıfıyla öneklendi, özgüllük aynı kaldı (`.lost h1` = `h1[data-astro-cid]`).
- `<script>` blokları Vite girişi oldu (`resources/js/*.ts`), kod değişmedi.
- `seo-son.mjs`'in dört adımı (dış bağlantı, görsel boyutu, paylaşım JPG'si, site haritası) istek anında çalışıyor: `src/site/seo.rs`, `src/http/handlers/feeds.rs`.

### Shorts yayın saati
- Astro'da `yayin` saati gelmeyen bölüm derlemede dışarıda kalıyordu; sunucu cron'u 10 dakikada bir siteyi yeniden derliyordu.
- Yeni sürümde her istek `laravel::now()` ile süzülür (`Site::live_shorts`). Bölüm sayfası, `.md` sürümü, video, kapak ve paylaşım görseli route'tan geçer. `public/`'te dursalar da saati gelmeden 404 döner (route'lar `public/`'ten önce çalışır).
- Test: `tests/site.rs` saati 20:59'a ve 21:00'e götürür (`app.travel_to`). Cron'a gerek kalmıyor.

### Hatalar ve çözümler
- **Kernel sondaki "/"yi siliyor.** `/yazilar/` route'u `/yazilar` ile eşleşir. Ama `public/yazilar/` klasörü (yazı görselleri) varsa silmiyor, istek fallback'e düşüyordu: `/yazilar/` ve `/shorts/` 404 verdi. Çözüm: fallback'te bu iki adres. nginx'teki "sayfa adresi / ile biter" 301'i global middleware'de: `Request::uri()` istemcinin gönderdiği adresi verir (axum `OriginalUri`).
- **Eski adres yönlendirmeleri route'lardan önce çalışmalı.** `/guvenlik/feed/` önce `/guvenlik/{slug}` route'una düştü, 404 verdi. nginx'te bu kurallar `server` düzeyinde, her şeyden önce. Çözüm: yönlendirmeler global middleware'de (`special::eski_adres`).
- **`web` grubu oturum çerezi ve CSRF ekler.** Site durumsuz. Route'lar grupsuz kaydedildi (`routing.routes`). İstemcinin yazdığı `dil` çerezi şifresiz; `web` grubunda `request.cookie` onu okuyamazdı. Ham `Cookie` başlığından okunuyor.
- **Framework'ün `SecurityHeaders`'ı sadece iki başlık ekliyor.** Kaldırıldı, yerine `guvenlik-basliklari.conf`'un yedi başlığı ve konum başına `Cache-Control` (`src/http/middleware.rs`).
- **Astro'nun `body` alanı kırpılmış.** `content-entry-type.js`: `parsed.content.trim()`. Kırpılmamış body CVE `.md`'lerinde fazladan boş satır, JSON-LD `wordCount`'ta +1 verdi.
- **Shorts sırası.** Astro koleksiyonu kimliğe göre sıralı verir, sonra tarihe göre kararlı sıralanır. Aynı gün iki bölümde sıra farklıydı. Çözüm: önce kimlik, sonra tarih.
- **Shiki düz metin bloğunda boş satırı `<span></span>` ile sarar,** renkli dillerde boş bırakır.

### Karşılaştırma
- `scripts/karsilastir.mjs`: eski taraf yerelde nginx (canlı vhost'un statik site bloğu, TLS ve Cloudflare çıkarıldı) + Astro `dist/`. Yeni taraf Laravel Rust. 476 `dist/` dosyası + 91 elle yazılmış kenar durumu (yönlendirme, tuzak, dil yönlendirmesi, 404, 403, 405).
- İlk çalıştırma: 567 adresin 477'si aynı. Son çalıştırma: açıklanmamış fark 0. Rapor: `docs/karsilastirma-raporu.md`.
- **Eski sitede hata bulundu:** `src/lib/markdown.ts` `S.includes(s)` iki ayrı `getCollection` sonucunu nesne kimliğiyle karşılaştırıyor, sonuç hep `false`. Bütün bölümler yayında olduğu halde `shorts.md` ve `llms-full.txt` "Sıradaki bölüm: 20 Ekim 2026" yazıyor. Yeni sürüm yazmıyor. Eski repoda düzeltilmedi (main'e dokunulmadı).

### Kabul edilen farklar (raporda listeli)
- Kod renklendirme: syntect, Shiki ile aynı TextMate temasını kullanıyor ama grammar'lar farklı. Bash'te `-v` gibi bayraklar renksiz. 12 yazı sayfası.
- Paylaşım JPG'si: sharp yerine `image` crate'i. Boyut ve kalite ayarı aynı, dosya farklı (örnek: 101 KB → 142 KB).
- nginx hata sayfasındaki sunucu imzası (`nginx/1.31.10`) yerine `iamcanturk.dev`.
- `/yazilar/index.html` gibi dosya adlı adresler: nginx veriyordu, yeni sürümde 404.
- Front nginx'te kalacaklar: TLS, `www` yönlendirmesi, eski WordPress klasörleri (`/cvb`, `/eski`, …) proxy'si, `/wp-content/uploads/`, ACME.

### Test ve kalite
- `cargo test`: 13 birim + 6 uygulama testi geçiyor. `cargo clippy --all-targets`: uyarı yok.

### Ölçümler (3 Aralık 2026, gerçek, aynı makine)
Makine: Apple M1, 8 çekirdek, 16 GB, macOS 27.0.1. rustc/cargo 1.100.1. Eski taraf: Homebrew nginx 1.31.10 + canlı vhost'un statik bloğu + Astro `dist/` (HEAD `d8b1e9e`). Yeni taraf: release binary, `APP_ENV=production`.

**Derleme**
| | süre |
|---|---|
| `astro build` (3 kez) | 2,53 / 1,74 / 1,71 sn (Astro'nun kendi sayacı: 726 / 473 / 458 ms) |
| `cargo build --release`, temiz | 135,87 sn (user 836,73 sn) |
| `cargo build --release`, `src/site/mod.rs` değişince | 7,23 sn |
| `vite build` (3 kez) | 0,85 / 0,38 / 0,36 sn |

**Çıktı:** Astro `dist/` 26.480 KB, 487 dosya. Rust binary 29.255.312 bayt, `strip` sonrası 22.051.592 bayt (içerik ve `public/` binary'de değil, diskte).

**İstek/sn** (`scripts/olc.sh`, oha 1.17.0, 10 sn, 50 bağlantı; oha ve sunucular aynı makinede)

| adres | nginx | Rust, önbelleksiz | Rust, bellek önbelleği |
|---|---|---|---|
| `/` | 54.505 | 6.510 | 58.914* |
| `/yazilar/` | 41.238 | 4.855 | 41.220 |
| `/dockerima-bir-doktor-yazdim/` | 38.915 | 3.816 | 37.698 |
| `/shorts/6-haneli-kod/` | 28.379 | 4.448 | 36.984 |
| `/sitemap.xml` | 37.161 | **47** | 49.641 |
| `/llms.txt` | 38.124 | 3.902 | 50.448 |
| `/img/avatar.webp` | 40.675 | 16.391 | 15.351 |

p99: nginx 11–27 ms; önbellekli Rust 3–7 ms. Önbellekli ölçümde nginx sütunu yeniden ölçüldü (53.266 / 41.601 / 37.248 / 34.472 / 38.709 / 39.385 / 43.565), sapma ±%20 içinde. *`/` ayrı ölçüldü, `ingilizceye()` ayrımı eklendikten sonra.

**Bellek (RSS):** nginx master + 8 worker toplam 19.536 KB (yükten sonra). Rust: açılışta 18.928 KB; önbelleksiz yükten sonra 103.536 KB; önbellekli yükten sonra 60.912 KB.

### Önbellek kararı (Can: "nginx'in hazır sayfa getirmediği senaryoyu da düşün")
- İlk ölçümde Rust her isteği baştan oluşturuyordu: sayfalarda nginx'in onda biri, site haritasında saniyede 47 istek (her istekte bütün sayfaları render edip alternatifleri çıkarıyor).
- Çözüm: `src/http/middleware.rs` içinde yanıt önbelleği. Sadece GET, sorgusuz adres, 200, metin türü, tuzak ve çerez yok. Üst sınır 4096 kayıt (rastgele adreslerle bellek doldurulamaz: 404 ve sorgulu adresler girmez).
- Geçersiz kılma: "dönem" = (yayındaki bölüm sayısı, yıl). Bölüm saati gelince sayı değişir, önbellek boşalır. Saat kuralı testi (`tests/site.rs`) aynı adresleri 20:59 ve 21:00'de ister, geçiyor.
- `/` ülkeye ve çereze göre yönlendirir. Karar `special::ingilizceye()` fonksiyonuna alındı; yönlenmeyen istek herkese aynı TR ana sayfasını görür, önbelleğe girer.
- Karşılaştırma önbellek soğukken ve sıcakken iki kez çalıştı: ikisi de 567 adres, 35 açıklanan, 0 açıklanmamış.
- Statik dosyalar (görseller) önbelleğe girmez, framework diskten okur: 15–16 bin istek/sn. Bu site için yeterli.

### Diğer bulgular
- **Production'da Host denetimi:** `APP_ENV=production` iken Host başlığı `APP_URL`'deki host değilse her istek 400. Yerel ölçümde `APP_URL=http://127.0.0.1:8811` verildi. Sunucuda nginx `Host iamcanturk.dev` gönderir (`www1` adı da buraya düşer).
- **Lisans:** iskeletten gelen `LICENSE.md` (MIT, Laravel Holdings) silindi. Yazılar Can'ın; repo lisansı Can'ın kararı.
- **Açık repo:** sunucu IP'si ve SSH anahtar adı repoda yok (`deploy/yayinla.sh` `SUNUCU` ortam değişkeni ister). Origin IP açığa çıkarsa Cloudflare atlanabilir.
- **gitleaks:** `gitleaks git --staged --redact .` dört yazının ön bilgisindeki `key:` satırını (`shodan-vnc-2026` gibi slug) `generic-api-key` sandı. `.gitleaks.toml` sadece `content/` altında, sadece `key: <slug>` biçimini geçirir; geri kalan kurallar varsayılan.

### Yayın (3 Aralık 2026, Can'ın kararı: "siteyi yayına al", root anahtarıyla, doğrudan geçiş, "müşteri sitelerini bozma")
- Sunucu: x86_64, Ubuntu 26.04, 2 çekirdek, ~3,8 GB RAM, CloudPanel, nginx 1.30.6. Aynı nginx'te başka siteler de var.
- **Derleme sunucuda değil:** Mac'te Docker (`rust:1-bookworm`, `gcc-x86-64-linux-gnu`) ile çapraz derleme, 2 dk 50 sn. Sunucuda derlemek 2 çekirdeği dakikalarca doldurup diğer siteleri yavaşlatırdı.
- Yerleşim: `/home/iamcanturk/site-rust/{surumler/<sürüm>, current, shared/.env}`. `public/shorts` → `~/shorts-medya` (videolar yerelden rsync ile oraya gelmeye devam eder). `APP_KEY` sunucuda üretildi, ekrana basılmadı.
- `deploy/iamcanturk-site.service`: `iamcanturk` kullanıcısı, `127.0.0.1:8811`, `MemoryMax=256M`, `CPUQuota=100%` (bir çekirdek), `ProtectSystem=strict`, sadece kendi klasörüne yazar.
- Geçişten önce sunucuda 460 `dist/` adresi canlı nginx ile yeni servise ayrı ayrı istendi (Cloudflare yok, tuzaklar hariç: honeypot kaydı kirlenmesin). 13 fark: 10'u `charset` (nginx'in `charset utf-8`'i proxy yanıtına da eklediği için geçişte kapandı), 3'ü 301'lerin boş HTML gövdesi.
- **nginx:** sadece `iamcanturk.dev.conf` değişti. Yedek `/root/iamcanturk.dev.conf.astro-20261202-214851`. `nginx -t` geçti, `reload` (restart değil). Diğer vhost'lar reload'dan sonra tek tek istendi, hepsi önceki gibi (filiz 503: kendi bakım sayfası, 5 Ağustos'tan beri).
- Vhost'ta kalan: TLS, www, Cloudflare gerçek IP, eski klasörler (`/cvb` …), `/wp-content/uploads/`, ACME. Gerisi `location /` → `127.0.0.1:8811`. Host sabit `iamcanturk.dev` (uygulamanın Host denetimi), `X-Forwarded-For` = gerçek IP (istemcinin yolladığı zincir atılır).
- **Honeypot kaydı:** `honeypot-cek.sh` `honeypot.log`'u okuyor. nginx, `X-Powered-By: nice-try/1.0` taşıyan yanıtları (`map $upstream_http_x_powered_by`) aynı biçimle `honeypot.log`'a, gerisini `access.log`'a yazar.
- **Yedek yol:** uygulama cevap vermezse (502/504) nginx `@statik` ile son Astro derlemesini verir. `site-guncelle.sh` cron'u o derlemeyi güncel tutmaya devam ediyor. Servis yeniden başlarken de bu yol çalışır.
- **Geri dönüş:** `cp /root/iamcanturk.dev.conf.astro-20261202-214851 /etc/nginx/sites-enabled/iamcanturk.dev.conf && nginx -t && systemctl reload nginx`.
- CloudPanel arayüzünden vhost kaydedilirse bu dosyanın üstüne yazar: vhost değişikliği `deploy/nginx-iamcanturk.dev.conf`'tan yapılmalı.
- Sonraki yayınlar: `SUNUCU=root@<ip> SSH_ANAHTAR=<anahtar> deploy/yayinla.sh` (commit'siz değişiklikle çalışmaz; yeni sürüm cevap vermezse eski sürüme döner).
- **Honeypot kaydının doğrulanması:** geçişten sonraki ilk dakikalarda canlıya tuzak isteği gelmedi. Canlıya test isteği atmak Can'ın kaydına sahte satır ekleyeceği için aynı `map` + `access_log if=` + `@statik` kurgusu yerelde nginx 1.31.10 ile denendi: `/.env`, `GET`/`POST /wp-login.php` sadece `honeypot.log`'a (aynı biçim), `/yazilar/` ve görsel sadece `access.log`'a düştü; servis kapalıyken `@statik` cevap verdi.
