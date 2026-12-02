# iamcanturk.dev, Laravel Rust sürümü

[iamcanturk.dev](https://iamcanturk.dev)'in [Laravel Rust](https://github.com/laravel/rust-framework) (`laravel-rust` 0.1.4, beta) ile yazılmış hali.
3 Aralık 2026'dan beri canlı site bu repodan çalışıyor (nginx önde, TLS için). Taşıma notları, ölçümler ve yayın adımları `docs/`'ta.

- Taşıma notları ve ölçümler: [docs/tasima-notlari.md](docs/tasima-notlari.md)
- Eski ve yeni sitenin adres adres karşılaştırması: [docs/karsilastirma-raporu.md](docs/karsilastirma-raporu.md)

## Çalıştırma

```bash
cp .env.example .env   # APP_KEY boşsa: ./target/debug/iamcanturk-site key:generate
npm ci && npx vite build
cargo run -- serve --port 8811
```

## Yayın

```bash
SUNUCU=root@<ip> SSH_ANAHTAR=~/.ssh/<anahtar> deploy/yayinla.sh
```

Sunucu düzeni, nginx vhost'u ve geri dönüş: [docs/tasima-notlari.md](docs/tasima-notlari.md) ("Yayın" bölümü), `deploy/`.

## Test

```bash
cargo test
cargo clippy --all-targets
```

Karşılaştırma için eski sitenin `dist/` klasörü ve onu canlıdaki nginx kurallarıyla sunan yerel bir nginx gerekir:

```bash
node scripts/karsilastir.mjs --dist ../iamcanturk-site/dist --eski http://127.0.0.1:8812 --yeni http://127.0.0.1:8811 --rapor docs/karsilastirma-raporu.md
```

## Yapı

- `src/site/`: içerik yükleme (Markdown + YAML frontmatter, `shorts.json`), sözlükler, Markdown → HTML (pulldown-cmark + syntect), SEO son işlemleri
- `src/http/handlers/`: sayfalar, ana sayfa, 404, tuzaklar, RSS, llms.txt, site haritası
- `src/http/middleware.rs`: güvenlik başlıkları, önbellek süreleri, sondaki `/` kuralı, eski adres yönlendirmeleri
- `resources/views/`: minijinja görünümleri; `resources/css`, `resources/js`: Vite girişleri
- `content/`: yazılar, projeler, CVE'ler ve Pixel Shorts verisi

Bu repo açık. Yayın saati gelmemiş Pixel Shorts bölümleri `content/data/shorts.json`'a yayından önce yazılmamalı: site onları gizler ama repo gizlemez.
