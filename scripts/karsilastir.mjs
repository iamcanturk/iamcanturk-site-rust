// Eski site (Astro dist/ + nginx) ile yeni site (Laravel Rust) adres adres karşılaştırılır.
//
//   node scripts/karsilastir.mjs --dist ../dist --eski http://127.0.0.1:8812 --yeni http://127.0.0.1:8811 [--rapor docs/karsilastirma-raporu.md]
//
// Adres listesi: dist/ içindeki her dosya (_astro/ hariç; yerine Vite'ın /build/ çıktısı geldi) + elle yazılmış
// yönlendirme, tuzak ve kenar durumları. Her adreste durum kodu, Location, Content-Type, güvenlik ve önbellek
// başlıkları ve gövde kıyaslanır. HTML gövdeler parse5 ile normalleştirilir (aşağıda NORMAL), JSON-LD nesne olarak.
import { createHash } from "node:crypto";
import { readdirSync, statSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";
import { parse } from "parse5";

const arg = (k, d) => { const i = process.argv.indexOf(`--${k}`); return i > 0 ? process.argv[i + 1] : d; };
const DIST = arg("dist"), ESKI = arg("eski", "http://127.0.0.1:8812"), YENI = arg("yeni", "http://127.0.0.1:8811"), RAPOR = arg("rapor");
if (!DIST) { console.error("--dist gerekli"); process.exit(2); }

// ---------- Adresler ----------
const dosyalar = (d) => readdirSync(d).flatMap((f) => { const p = join(d, f); return statSync(p).isDirectory() ? dosyalar(p) : [p]; });
const adresler = dosyalar(DIST)
  .map((p) => "/" + relative(DIST, p).split("\\").join("/"))
  .filter((u) => !u.startsWith("/_astro/"))
  .map((u) => (u.endsWith("/index.html") ? u.slice(0, -"index.html".length) : u === "/index.html" ? "/" : u))
  .sort()
  .map((u) => ({ u }));

// Kenar durumları: [adres, yöntem, istek başlıkları]
const EK = [
  ["/yazilar"], ["/en/writing"], ["/hakkimda"], ["/shorts"], ["/en/shorts/6-haneli-kod"], ["/dockerima-bir-doktor-yazdim"],
  ["/en/home"], ["/en/home/"], ["/l"], ["/links/"], ["/bio"], ["/en/bio/"], ["/.md"], ["/en/home.md"], ["/wp-sitemap.xml"], ["/en/wp-sitemap-posts-post-1.xml"],
  ["/feed/"], ["/comments/feed"], ["/en/feed/"], ["/guvenlik/feed/"], ["/category/genel/"], ["/category/guvenlik/sayfa"], ["/category/diger/"],
  ["/en/category/security/"], ["/en/category/x/"], ["/tag/php/"], ["/proje-kategori/p-yazilim/"], ["/en/proje-kategori/p-software/"], ["/proje/"], ["/en/proje"],
  ["/deneyim/"], ["/en/egitim/x"], ["/cve/websocket-origin-dogrulamasi-eksikligi-cross-site-websocket-hijacking/"], ["/cve/x/"],
  ["/en/cve/resource-exhaustion-through-unlimited-connections-dos"], ["/en/cve/"], ["/author/can/"], ["/en/author/can"], ["/2024/05/x/"], ["/en/2023/x"],
  ["/yazilar/page/2/"], ["/en/writing/page/3"], ["/dockerima-bir-doktor-yazdim/ek-sayfa/"], ["/en/i-wrote-a-doctor-for-my-docker/ek"],
  ["/blog"], ["/blog/"], ["/blog/eski-yazi/"], ["/blog/eski-yazi/?lang=en"], ["/blog/erklig-backdoor-analysis-engine"], ["/blog/erklig-backdoor-analysis-engine/?lang=en"],
  // Tuzaklar (yanıt gövdesindeki IP ve zaman normalleştirilir)
  ["/wp-login.php"], ["/wp-login.php", "POST"], ["/en/wp-login.php"], ["/xmlrpc.php", "POST"], ["/.git/config"], ["/.git/HEAD"], ["/.env"], ["/.env.production"],
  ["/wp-json/wp/v2/users"], ["/wp-admin/"], ["/yonetim/"], ["/backup.zip"], ["/DB.SQL"], ["/phpmyadmin/"], ["/admin"], ["/server-status"], ["/x/shell.php"],
  ["/wp-login.php", "GET", { "cf-ipcountry": "DE" }], ["/.env", "GET", { "cf-ipcountry": "TR" }], ["/.htaccess"], ["/.svn/entries"], ["/.DS_Store"], ["/_tuzak/env.txt"],
  // Ana sayfa dil yönlendirmesi
  ["/", "GET", { "cf-ipcountry": "DE", "user-agent": "Mozilla/5.0" }], ["/?a=1", "GET", { "cf-ipcountry": "US", "user-agent": "Mozilla/5.0" }],
  ["/", "GET", { "cf-ipcountry": "DE", "user-agent": "Mozilla/5.0", cookie: "dil=tr" }], ["/", "GET", { "cf-ipcountry": "DE", "user-agent": "Googlebot/2.1" }],
  ["/", "GET", { "cf-ipcountry": "TR", "user-agent": "Mozilla/5.0" }], ["/", "GET", { "cf-ipcountry": "XX", "user-agent": "Mozilla/5.0" }], ["/", "GET", { "cf-ipcountry": "DE" }],
  // 404 ve doğrudan açılan dosya biçimleri
  ["/olmayan-sayfa/"], ["/en/olmayan/"], ["/img/olmayan.webp"], ["/olmayan.md"], ["/yazilar/index.html"], ["/404"], ["/en/404"], ["/linkler.html"],
  ["/yazilar/", "POST"], ["/shorts/6-haneli-kod.jpg"], ["/og/shorts/6-haneli-kod-tr.jpg"],
].map(([u, m = "GET", h = {}]) => ({ u, m, h, ek: true }));

// ---------- Normalleştirme ----------
// NORMAL: Astro'ya özgü ve bilerek değişen parçalar karşılaştırmadan çıkar:
// - data-astro-cid-* öznitelikleri (Astro'nun scope'lu CSS'i; yeni sürümde sınıf önekli düz CSS)
// - /_astro/ ve /build/ altındaki CSS/JS bağlantıları, <style> ve type="module" betikler (Vite yeniden derledi)
// - HTML yorumları, boşluk farkları (metin düğümleri kırpılır, ardışık boşluk tek boşluk)
// - JSON-LD nesne olarak karşılaştırılır; hakkımda sayfasındaki dateModified (derleme anı / istek anı) maskelenir
const ATLA_ATTR = (n) => n.startsWith("data-astro-cid-");
function dugumler(node, out, ld) {
  for (const c of node.childNodes ?? []) {
    if (c.nodeName === "#comment" || c.nodeName === "#documentType") continue;
    if (c.nodeName === "#text") { const t = c.value.replace(/\s+/g, " ").trim(); if (t) out.push("  " + t); continue; }
    const a = Object.fromEntries((c.attrs ?? []).filter((x) => !ATLA_ATTR(x.name)).map((x) => [x.name, x.value]));
    if (c.nodeName === "style") continue;
    if (c.nodeName === "script" && a.type === "module") continue;
    if (c.nodeName === "link" && /^\/(_astro|build)\//.test(a.href ?? "")) continue;
    if (c.nodeName === "script" && a.type === "application/ld+json") { ld.push(c.childNodes.map((x) => x.value).join("")); continue; }
    out.push(`<${c.nodeName}${Object.keys(a).sort().map((k) => ` ${k}="${a[k]}"`).join("")}>`);
    dugumler(c.content ?? c, out, ld);
    out.push(`</${c.nodeName}>`);
  }
}
function html(s) {
  const out = [], ld = [];
  dugumler(parse(s), out, ld);
  const json = ld.map((x) => { try { const j = JSON.parse(x); maskele(j); return JSON.stringify(j); } catch { return x; } });
  return [...out, ...json.map((j) => "LD " + j)];
}
function maskele(o) {
  if (Array.isArray(o)) return o.forEach(maskele);
  if (o && typeof o === "object") for (const k of Object.keys(o)) { if (k === "dateModified" && o["@type"] === "ProfilePage") o[k] = "<anlık>"; else maskele(o[k]); }
}
const metin = (s) => s.replace(/\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d[+-]\d\d:\d\d/g, "<ZAMAN>");

// ---------- İstek ----------
const BASLIK = ["cache-control", "content-security-policy", "x-content-type-options", "referrer-policy", "permissions-policy", "x-frame-options",
  "cross-origin-opener-policy", "strict-transport-security", "x-robots-tag", "x-powered-by", "vary"];
async function al(kok, { u, m = "GET", h = {} }) {
  const r = await fetch(kok + u, { method: m, headers: h, redirect: "manual" });
  const buf = Buffer.from(await r.arrayBuffer());
  const loc = r.headers.get("location");
  return {
    status: r.status,
    location: loc ? loc.replace(/^https?:\/\/[^/]+/, "") : null,
    type: (r.headers.get("content-type") ?? "").replace(/\s/g, "").toLowerCase(),
    headers: Object.fromEntries(BASLIK.map((k) => [k, r.headers.get(k)])),
    buf,
  };
}

function fark(a, b) {
  const n = Math.max(a.length, b.length);
  let i = 0;
  while (i < n && a[i] === b[i]) i++;
  if (i === n) return null;
  // Sondan da eşleştir: farkın sınırları
  let ja = a.length - 1, jb = b.length - 1;
  while (ja >= i && jb >= i && a[ja] === b[jb]) { ja--; jb--; }
  return { satir: i, eski: a.slice(i, Math.min(ja + 1, i + 4)), yeni: b.slice(i, Math.min(jb + 1, i + 4)), eskiN: ja - i + 1, yeniN: jb - i + 1 };
}

const sonuc = [];
for (const x of [...adresler, ...EK]) {
  const [e, y] = await Promise.all([al(ESKI, x), al(YENI, x)]);
  const farklar = [];
  if (e.status !== y.status) farklar.push(`durum ${e.status} → ${y.status}`);
  if (e.location !== y.location) farklar.push(`Location ${e.location} → ${y.location}`);
  // Yönlendirmede gövde ve başlık nginx'in kendi sayfası; kıyaslanmaz
  if (e.status < 300 || e.status >= 400) {
    const te = e.type.replace(/;charset=utf-8$/, ""), ty = y.type.replace(/;charset=utf-8$/, "");
    if (te !== ty) farklar.push(`Content-Type ${e.type} → ${y.type}`);
    for (const k of BASLIK) if (e.headers[k] !== y.headers[k]) farklar.push(`${k}: ${e.headers[k]} → ${y.headers[k]}`);
    if (te === "text/html") {
      const f = fark(html(e.buf.toString()), html(y.buf.toString()));
      if (f) farklar.push(`HTML satır ${f.satir} (${f.eskiN}/${f.yeniN} satır)\n      eski: ${f.eski.join(" ⏎ ").slice(0, 400)}\n      yeni: ${f.yeni.join(" ⏎ ").slice(0, 400)}`);
    } else if (/^(text\/|application\/(json|xml|rss))/.test(te)) {
      const f = fark(metin(e.buf.toString()).split("\n"), metin(y.buf.toString()).split("\n"));
      if (f) farklar.push(`metin satır ${f.satir + 1}\n      eski: ${f.eski.join(" ⏎ ").slice(0, 400)}\n      yeni: ${f.yeni.join(" ⏎ ").slice(0, 400)}`);
    } else {
      const h = (b) => createHash("sha256").update(b).digest("hex").slice(0, 12);
      if (h(e.buf) !== h(y.buf)) farklar.push(`dosya özeti ${h(e.buf)} → ${h(y.buf)} (${e.buf.length} → ${y.buf.length} bayt)`);
    }
  }
  sonuc.push({ ...x, durum: e.status, farklar });
}

// ---------- Bilinen farklar ----------
// Her kural bir farkı açıklar; açıklanmayan fark kalırsa betik 1 ile çıkar.
const ACIKLAMA = [
  ["Sunucu imzası: nginx'in hata sayfası sürümünü yazar, yeni sürüm site adını", (s, f) => /eski:\s+nginx\/[\d.]+\s+yeni:\s+iamcanturk\.dev$/.test(f)],
  ["Kod renklendirme: Shiki (VS Code TextMate grammar'ı) yerine syntect (Sublime grammar'ı). Tema aynı (github-dark-dimmed), bazı token'lar farklı bölünüyor; örneğin bash'te `-v` gibi bayraklar renksiz",
    (s, f) => f.startsWith("HTML satır") && /style="color:#/.test(f)],
  ["Paylaşım JPG'si: seo-son.mjs sharp ile, yeni sürüm image crate'i ile kodluyor (aynı boyut ve kalite ayarı, farklı kodlayıcı)", (s, f) => /^\/og\/.*\.jpg$/.test(s.u) && f.startsWith("dosya özeti")],
  ["Eski sitedeki hata: markdown.ts `S.includes(s)` iki ayrı getCollection sonucunu nesne kimliğiyle karşılaştırıyor, hep false. Bütün bölümler yayında olduğu halde \"Sıradaki bölüm: 20 Ekim 2026\" yazıyor. Yeni sürüm bu satırı yazmıyor",
    (s, f) => /^\/(en\/)?shorts\.md$|^\/llms-full\.txt$/.test(s.u) && /(Sıradaki bölüm|Next episode): /.test(f)],
  ["nginx `try_files $uri` dosyayı adıyla da veriyordu (/yazilar/index.html). Yeni sürümde sayfalar route; index.html adresi 404. Bağlantı verilen bir adres değil",
    (s, f) => s.u.endsWith("/index.html")],
];
for (const s of sonuc) {
  s.aciklanan = [];
  s.farklar = s.farklar.filter((f) => { const a = ACIKLAMA.find(([, kural]) => kural(s, f)); if (a) s.aciklanan.push(a[0]); return !a; });
}

// ---------- Rapor ----------
const farkli = sonuc.filter((s) => s.farklar.length);
const aciklanan = sonuc.filter((s) => s.aciklanan.length);
const ad = (s) => `${s.m && s.m !== "GET" ? s.m + " " : ""}${s.u}${s.h && Object.keys(s.h).length ? " " + JSON.stringify(s.h) : ""}`;
const satirlar = [
  `# Karşılaştırma raporu`,
  ``,
  `Eski: ${ESKI} (Astro dist/ + canlıdaki nginx kuralları) · Yeni: ${YENI} (Laravel Rust)`,
  ``,
  `- dist/ dosyası: ${adresler.length} adres`,
  `- Elle eklenen kenar durumu: ${EK.length} adres`,
  `- Birebir aynı: ${sonuc.length - farkli.length - aciklanan.filter((s) => !s.farklar.length).length}`,
  `- Farkı açıklanan: ${aciklanan.filter((s) => !s.farklar.length).length}`,
  `- **Açıklanmamış fark: ${farkli.length}**`,
  ``,
  ...(farkli.length ? [`## Açıklanmamış farklar`, ``, ...farkli.flatMap((s) => [`### ${ad(s)}`, ``, ...s.farklar.map((f) => `- ${f}`), ``])] : []),
  `## Açıklanan farklar`,
  ``,
  ...ACIKLAMA.flatMap(([neden]) => {
    const u = aciklanan.filter((s) => s.aciklanan.includes(neden));
    return u.length ? [`### ${neden}`, ``, ...u.map((s) => `- ${ad(s)}`), ``] : [];
  }),
];
const metinRapor = satirlar.join("\n");
if (RAPOR) writeFileSync(RAPOR, metinRapor + "\n");
console.log(`${sonuc.length} adres · açıklanan ${aciklanan.filter((s) => !s.farklar.length).length} · açıklanmamış ${farkli.length}`);
if (!RAPOR) console.log(metinRapor);
process.exitCode = farkli.length ? 1 : 0;
