# Karşılaştırma raporu

Eski: http://127.0.0.1:8812 (Astro dist/ + canlıdaki nginx kuralları) · Yeni: http://127.0.0.1:8811 (Laravel Rust)

- dist/ dosyası: 476 adres
- Elle eklenen kenar durumu: 91 adres
- Birebir aynı: 532
- Farkı açıklanan: 35
- **Açıklanmamış fark: 0**

## Açıklanan farklar

### Sunucu imzası: nginx'in hata sayfası sürümünü yazar, yeni sürüm site adını

- /_tuzak/backup.sql
- /_tuzak/en/backup.sql
- /_tuzak/en/env.txt
- /_tuzak/en/git-config.txt
- /_tuzak/en/git-head.txt
- /_tuzak/en/wp-json.json
- /_tuzak/en/wp-login.html
- /_tuzak/en/xmlrpc.xml
- /_tuzak/en/yakalandin.html
- /_tuzak/env.txt
- /_tuzak/git-config.txt
- /_tuzak/git-head.txt
- /_tuzak/wp-json.json
- /_tuzak/wp-login.html
- /_tuzak/xmlrpc.xml
- /_tuzak/yakalandin.html
- /.htaccess
- /.svn/entries
- /.DS_Store
- /_tuzak/env.txt
- POST /yazilar/

### Kod renklendirme: Shiki (VS Code TextMate grammar'ı) yerine syntect (Sublime grammar'ı). Tema aynı (github-dark-dimmed), bazı token'lar farklı bölünüyor; örneğin bash'te `-v` gibi bayraklar renksiz

- /21-ekim-guvenlik-ozeti-php2shell-java-node-railway-ovh/
- /en/october-21-security-roundup-php2shell-java-node-railway-ovh/
- /en/php2shell-critical-php-rce/
- /en/shodan-turkey-exposed-vnc-control-screens/
- /php2shell-acil-php-guvenlik-yamasi/
- /shodan-turkiye-sifresiz-vnc-kontrol-ekranlari/

### Paylaşım JPG'si: seo-son.mjs sharp ile, yeni sürüm image crate'i ile kodluyor (aynı boyut ve kalite ayarı, farklı kodlayıcı)

- /og/yazilar-ai-caginda-tersine-gelisim-kapak.jpg
- /og/yazilar-bu-siteyi-nasil-yaptim-kapak-en.jpg
- /og/yazilar-bu-siteyi-nasil-yaptim-kapak-tr.jpg
- /og/yazilar-dockerima-bir-doktor-yazdim-health-card.jpg

### Eski sitedeki hata: markdown.ts `S.includes(s)` iki ayrı getCollection sonucunu nesne kimliğiyle karşılaştırıyor, hep false. Bütün bölümler yayında olduğu halde "Sıradaki bölüm: 20 Ekim 2026" yazıyor. Yeni sürüm bu satırı yazmıyor

- /en/shorts.md
- /llms-full.txt
- /shorts.md

### nginx `try_files $uri` dosyayı adıyla da veriyordu (/yazilar/index.html). Yeni sürümde sayfalar route; index.html adresi 404. Bağlantı verilen bir adres değil

- /yazilar/index.html

