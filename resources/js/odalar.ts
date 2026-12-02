import { play, reduce, pikselGit } from "./site";

const $ = <T extends HTMLElement = HTMLElement>(s: string) => document.querySelector<T>(s)!;
const bina = $("#bina"), maskot = $("#maskot"), img = $<HTMLImageElement>("#maskot-img"), kabin = $("#kabin"), gosterge = $("#gosterge"), balon = $("#balon");
const odalar = [...document.querySelectorAll<HTMLAnchorElement>("a.oda")];
const asansorlu = () => matchMedia("(min-width: 721px)").matches;
const bekle = (ms: number) => new Promise((r) => setTimeout(r, ms));

// ---------- Bursa saati (sayfa başındaki satır içi betik html[data-saat]'e yazar) ----------
const saat = () => Number(document.documentElement.dataset.saat ?? 12);
const nerede = (h: number) => (h < 7 ? "hakkimda" : h < 9 ? "iletisim" : h < 12 ? "projeler" : h < 13 ? "iletisim" : h < 18 ? "guvenlik" : h < 20 ? "shorts" : "yazilar");

// Tema değişince bina da gündüz/gece olur
new MutationObserver(() => document.documentElement.classList.toggle("gunduz", document.documentElement.dataset.theme === "light"))
  .observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });

// ---------- Yürüme kareleri ----------
const KARELER = [1, 2, 3, 4, 5, 6].map((i) => `/img/odalar/yuru-${i}.webp`);
KARELER.forEach((k) => (new Image().src = k));
let kareZaman: ReturnType<typeof setInterval> | undefined;
const poz = (p: string) => { clearInterval(kareZaman); img.src = `/img/odalar/m-${p}.webp`; };
const yurumeBasla = () => { clearInterval(kareZaman); let k = 0; img.src = KARELER[0]; kareZaman = setInterval(() => { k = (k + 1) % KARELER.length; img.src = KARELER[k]; }, 120); };

// ---------- Konumlar ----------
let cur = { x: 0, y: 0, kat: 1 };
const kutu = () => bina.getBoundingClientRect();
const odaKonum = (o: HTMLElement) => { const b = kutu(), r = o.getBoundingClientRect(); return { x: r.left - b.left + r.width * Number(o.dataset.dur ?? 0.5), y: r.bottom - b.top - r.height * 0.07, kat: Number(o.dataset.kat) }; };
const katZemin = (kat: number) => { const o = document.querySelector<HTMLElement>(`.oda[data-kat="${kat}"]`)!; return o.getBoundingClientRect().bottom - kutu().top; };
const kuyuX = () => { const k = $(".kuyu").getBoundingClientRect(); return k.left - kutu().left + k.width / 2; };
const tr = (x: number, y: number) => `translate(${x - maskot.offsetWidth / 2}px, ${y - maskot.offsetHeight}px)`;
const kabinTr = (kat: number) => `translateY(${katZemin(kat) - kabin.offsetHeight - 6}px)`;
const hiz = () => Math.max(420, bina.offsetWidth * 0.5); // px/sn: 1440 genişlikte ~720, bir oda ~0,6 sn

async function yuru(x: number, y: number, h = hiz()) {
  const dx = x - cur.x;
  if (Math.abs(dx) < 2) return;
  maskot.classList.toggle("sola", dx < 0);
  yurumeBasla();
  const to = tr(x, y);
  await maskot.animate([{ transform: maskot.style.transform }, { transform: to }], { duration: Math.max(140, (Math.abs(dx) / h) * 1000), easing: "linear", fill: "forwards" }).finished;
  maskot.style.transform = to; maskot.getAnimations().forEach((a) => a.cancel());
  cur.x = x; cur.y = y;
}
const ASANSOR = 720;
async function asansor(kat: number) {
  const y = katZemin(kat) - 10;
  const kTo = kabinTr(kat), mTo = tr(kuyuX(), y);
  setTimeout(() => (gosterge.textContent = String(kat)), ASANSOR - 120);
  const e = { duration: ASANSOR, easing: "cubic-bezier(.45,0,.55,1)", fill: "forwards" as const };
  await Promise.all([kabin.animate([{ transform: kabin.style.transform }, { transform: kTo }], e).finished, maskot.animate([{ transform: maskot.style.transform }, { transform: mTo }], e).finished]);
  kabin.style.transform = kTo; maskot.style.transform = mTo;
  kabin.getAnimations().forEach((a) => a.cancel()); maskot.getAnimations().forEach((a) => a.cancel());
  cur = { x: kuyuX(), y, kat };
  play("confirm", 0.3);
}

// ---------- Etkileşim ----------
let mesgul = false, selamZaman: ReturnType<typeof setTimeout> | undefined;
const soyle = (s: string, renk?: string, ipucu = false) => { clearTimeout(selamZaman); balon.textContent = s; balon.classList.toggle("ipucu", ipucu); balon.style.setProperty("--acc", renk ? `var(--${renk})` : "var(--blue)"); balon.classList.add("acik"); };
const sus = () => balon.classList.remove("acik");

// Gidiş en fazla ~3,2 sn sürer: kısa yolda normal tempo, uzun yolda yürüyüş hızlanır
const UST_SINIR = 3200, BEKLE = { bin: 150, in: 100, var: 450 };
async function git(o: HTMLAnchorElement) {
  if (mesgul) { pikselGit(o.href, 340); return; } // ikinci tık: beklemeden git
  mesgul = true;
  setTimeout(() => location.assign(o.href), 10000); // emniyet: animasyon takılırsa yine de git
  play("select", 0.3);
  odalar.forEach((x) => x.classList.toggle("hedef", x === o));
  const h = odaKonum(o), katDegisir = h.kat !== cur.kat, kx = kuyuX();
  const yol = katDegisir ? Math.abs(kx - cur.x) + Math.abs(h.x - kx) : Math.abs(h.x - cur.x);
  const butce = UST_SINIR - BEKLE.var - (katDegisir ? ASANSOR + BEKLE.bin + BEKLE.in : 0);
  const hz = Math.max(hiz(), yol / (butce / 1000));
  soyle(bina.dataset.hemen!, o.dataset.accent, true);
  if (katDegisir) { await yuru(kx, cur.y, hz); poz("front"); await bekle(BEKLE.bin); await asansor(h.kat); await bekle(BEKLE.in); }
  await yuru(h.x, h.y, hz);
  maskot.classList.remove("sola");
  poz(o.dataset.poz!);
  soyle(o.dataset.soz!, o.dataset.accent);
  await bekle(BEKLE.var);
  pikselGit(o.href, 340);
}
odalar.forEach((o) => {
  o.addEventListener("click", (e) => {
    if (e.metaKey || e.ctrlKey || e.shiftKey || e.button > 0) return;
    e.preventDefault();
    if (!asansorlu() || reduce) { play("select", 0.3); pikselGit(o.href, 340); return; }
    git(o);
  });
  o.addEventListener("pointerenter", () => {
    if (mesgul || acilisSuruyor || !asansorlu()) return;
    const h = odaKonum(o);
    maskot.classList.toggle("sola", h.kat === cur.kat ? h.x < cur.x : kuyuX() < cur.x);
    soyle(o.dataset.soz!, o.dataset.accent);
  });
  o.addEventListener("pointerleave", () => { if (!mesgul) sus(); });
});

// SOC'taki bug'lar: tıklayınca ezilir (odaya gitmez)
let ezilen = 0;
document.querySelectorAll<HTMLElement>(".bbug").forEach((b) => b.addEventListener("click", (e) => {
  e.preventDefault(); e.stopPropagation();
  b.classList.add("ezik"); play("pop", 0.4); ezilen++;
  if (asansorlu() && !mesgul) soyle(ezilen === 1 ? (bina.dataset.lang === "tr" ? "Bir bug eksildi!" : "One bug down!") : `${ezilen} bug!`, "red");
  setTimeout(() => b.classList.remove("ezik"), 4000);
}));

// ---------- Başlangıç ----------
// Oturumdaki ilk ziyarette (sekme kapanınca sıfırlanır, gece saatlerinde): ışıklar sırayla yanar, maskot asansörden inip odasına yürür, sonra selam verir.
let selamVerildi = false, acilisSuruyor = false;
function yerlestir() {
  const o = document.getElementById(`oda-${nerede(saat())}`) as HTMLAnchorElement;
  odalar.forEach((x) => x.classList.toggle("isik", x === o));
  if (!asansorlu()) return o;
  cur = odaKonum(o);
  maskot.style.transform = tr(cur.x, cur.y);
  kabin.style.transform = kabinTr(cur.kat); gosterge.textContent = String(cur.kat);
  poz(o.dataset.poz!);
  return o;
}
const selamla = (o: HTMLAnchorElement) => {
  if (selamVerildi || mesgul) return;
  selamVerildi = true;
  soyle(bina.dataset.selam!, o.dataset.accent);
  selamZaman = setTimeout(sus, 7000);
};
async function acilis() {
  const o = yerlestir();
  let gordu = false;
  try { gordu = !!sessionStorage.getItem("odalar-acilis"); sessionStorage.setItem("odalar-acilis", "1"); } catch { gordu = true; }
  const ilk = !gordu && !reduce && !document.documentElement.classList.contains("gunduz");
  if (!ilk) { setTimeout(() => selamla(o), 600); return; }
  acilisSuruyor = true;
  bina.classList.add("acilis");
  // Işıklar: yukarıdan aşağı, soldan sağa
  odalar.forEach((x, i) => setTimeout(() => x.classList.add("yandi"), 250 + i * 120));
  if (asansorlu()) {
    // Maskot kabinde başlar, ışıklar bitince odasına yürür
    const h = odaKonum(o);
    cur = { x: kuyuX(), y: katZemin(h.kat) - 10, kat: h.kat };
    maskot.style.transform = tr(cur.x, cur.y); maskot.classList.add("sola"); poz("front");
    await bekle(250 + odalar.length * 120 + 200);
    play("confirm", 0.25);
    await bekle(150);
    await yuru(h.x, h.y);
    maskot.classList.remove("sola"); poz(o.dataset.poz!);
  } else {
    await bekle(250 + odalar.length * 120 + 200);
  }
  bina.classList.remove("acilis"); odalar.forEach((x) => x.classList.remove("yandi"));
  acilisSuruyor = false;
  selamla(o);
}
if (document.readyState === "complete") acilis(); else addEventListener("load", acilis);
let rz: ReturnType<typeof setTimeout>;
addEventListener("resize", () => { clearTimeout(rz); rz = setTimeout(() => { if (!mesgul && !acilisSuruyor) yerlestir(); }, 150); });
addEventListener("pageshow", (e) => { if (e.persisted) { mesgul = false; odalar.forEach((x) => x.classList.remove("hedef")); yerlestir(); } });
