// Bütün sayfalarda çalışan etkileşimler: menü, 8-bit sesler, XP çubuğu,
// yol arkadaşı maskot, bölüm girişleri ve "sudo" sürprizi.

export const reduce = typeof matchMedia !== "undefined" && matchMedia("(prefers-reduced-motion: reduce)").matches;
const $ = <T extends Element = HTMLElement>(s: string) => document.querySelector<T>(s);
export const store = {
  get(k: string) { try { return localStorage.getItem(k); } catch { return null; } },
  set(k: string, v: string) { try { localStorage.setItem(k, v); } catch { /* gizli sekme */ } },
};

// ---------- 8-bit sesler (varsayılan kapalı; sadece kullanıcı hareketiyle çalar) ----------
let soundOn = false;
const cache: Record<string, HTMLAudioElement> = {};
export function play(name: string, vol = 0.5) {
  if (!soundOn) return;
  const a = (cache[name] ??= new Audio(`/sfx/${name}.mp3`));
  try { const c = a.cloneNode() as HTMLAudioElement; c.volume = vol; c.play().catch(() => {}); } catch { /* yok say */ }
}

// Piksel geçiş, çıkış tarafı: ekran rastgele karelerle kapanır, sonra sayfa değişir (gelen sayfa pikselGiris ile açar)
export function pikselGit(href: string, sure = 300) {
  if (reduce) { location.href = href; return; }
  const c = document.createElement("canvas"), hucre = 32;
  c.width = Math.ceil(innerWidth / hucre); c.height = Math.ceil(innerHeight / hucre);
  c.className = "piksel-perde";
  document.body.append(c);
  const ctx = c.getContext("2d")!;
  const zemin = getComputedStyle(document.body).backgroundColor, acc = getComputedStyle(document.documentElement).getPropertyValue("--blue").trim();
  const n = c.width * c.height, sira = [...Array(n).keys()].sort(() => Math.random() - 0.5);
  const t0 = performance.now(); let i = 0;
  const kare = (t: number) => {
    const hedef = Math.min(n, Math.floor((n * (t - t0)) / sure));
    for (; i < hedef; i++) { ctx.fillStyle = Math.random() < 0.06 ? acc : zemin; ctx.fillRect(sira[i] % c.width, Math.floor(sira[i] / c.width), 1, 1); }
    if (i < n) requestAnimationFrame(kare);
    else { ctx.fillStyle = zemin; ctx.fillRect(0, 0, c.width, c.height); try { sessionStorage.setItem("piksel", "1"); } catch { /* yok say */ } location.href = href; }
  };
  requestAnimationFrame(kare);
  setTimeout(() => location.assign(href), sure + 1500); // kare üretilmiyorsa (arka plan sekmesi) yine de git
}

// Piksel geçişin giriş tarafı: önceki sayfa ekranı karelerle kapatıp buraya geldiyse kareler rastgele açılır
function pikselGiris() {
  const root = document.documentElement;
  let var_ = false;
  try { var_ = !!sessionStorage.getItem("piksel"); sessionStorage.removeItem("piksel"); } catch { /* yok say */ }
  if (!var_) { root.classList.remove("pg"); return; }
  const c = document.createElement("canvas"), hucre = 32;
  c.width = Math.ceil(innerWidth / hucre); c.height = Math.ceil(innerHeight / hucre);
  c.className = "piksel-perde";
  document.body.append(c);
  const ctx = c.getContext("2d")!;
  ctx.fillStyle = getComputedStyle(document.body).backgroundColor; ctx.fillRect(0, 0, c.width, c.height);
  root.classList.remove("pg");
  if (reduce) { c.remove(); return; }
  const n = c.width * c.height, sira = [...Array(n).keys()].sort(() => Math.random() - 0.5);
  const t0 = performance.now(); let i = 0;
  const kare = (t: number) => {
    const hedef = Math.min(n, Math.floor((n * (t - t0)) / 420));
    for (; i < hedef; i++) ctx.clearRect(sira[i] % c.width, Math.floor(sira[i] / c.width), 1, 1);
    if (i < n) requestAnimationFrame(kare); else c.remove();
  };
  requestAnimationFrame(kare);
}

export function initSite() {
  pikselGiris();
  // Site içi bağlantılar piksel geçişle açılır (yeni sekme, indirme, dosya ve sayfa içi atlama hariç)
  document.addEventListener("click", (e) => {
    if (e.defaultPrevented || e.button > 0 || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    const a = (e.target as Element).closest<HTMLAnchorElement>("a[href]");
    if (!a || a.target || a.hasAttribute("download") || a.dataset.gecis === "yok") return;
    const u = new URL(a.href, location.href);
    if (u.origin !== location.origin || /\.(md|txt|xml|pdf|jpe?g|png|webp|gif|mp4|zip)$/i.test(u.pathname)) return;
    if (u.pathname === location.pathname && u.search === location.search) return; // aynı sayfa / #bağlantı
    e.preventDefault();
    pikselGit(u.href);
  });
  // Geri tuşuyla dönülürse (bfcache) kalan perdeyi kaldır
  addEventListener("pageshow", (e) => { if (e.persisted) document.querySelectorAll(".piksel-perde").forEach((c) => c.remove()); });
  import("./favicon").then((m) => m.animateFavicon()).catch(() => {});
  soundOn = store.get("ses") === "1";
  const soundBtn = $("#sound");
  const syncSound = () => { if (!soundBtn) return; soundBtn.setAttribute("aria-pressed", String(soundOn)); soundBtn.textContent = (soundOn ? soundBtn.dataset.on : soundBtn.dataset.off) || ""; };
  syncSound();
  soundBtn?.addEventListener("click", () => { soundOn = !soundOn; store.set("ses", soundOn ? "1" : "0"); syncSound(); play("confirm"); });

  // Tema: açık / koyu (seçim tarayıcıda saklanır)
  const themeBtn = $("#theme"), root = document.documentElement;
  const syncTheme = () => {
    const light = root.dataset.theme === "light";
    const label = (light ? themeBtn?.dataset.dark : themeBtn?.dataset.light) || "";
    themeBtn?.setAttribute("aria-label", label); themeBtn?.setAttribute("title", label);
    document.getElementById("theme-color")?.setAttribute("content", light ? "#f4efe2" : "#0b0d18");
  };
  syncTheme();
  themeBtn?.addEventListener("click", () => {
    const next = root.dataset.theme === "light" ? "dark" : "light";
    const apply = () => { root.dataset.theme = next; store.set("tema", next); syncTheme(); };
    const d = document as Document & { startViewTransition?: (cb: () => void) => unknown };
    if (d.startViewTransition && !reduce) d.startViewTransition(apply); else apply();
    play("select", .35);
  });

  // Ses açıkken tıklamalarda kısa efekt: bağlantıda "blip", düğmede "select".
  // Kendi sesi olan öğeler (ses/tema/menü düğmesi, oyun, maskot, kontrol listesi) hariç.
  const KENDI_SESI = "#sound, #theme, #menu, #hunt-start, #lost-start, .hbug, #mascot, .hunt-over, .checks, #buddy-img, #buddy-close, [data-copy]";
  document.addEventListener("pointerdown", (e) => {
    if (!soundOn || e.button > 0) return;
    const el = (e.target as Element).closest("a, button, [role=button], summary");
    if (!el || el.closest(KENDI_SESI)) return;
    play(el.tagName === "A" ? "blip" : "select", 0.3);
  }, { passive: true });

  // Dil seçimi hatırlanır: Türkiye dışından gelen ziyaretçi ana sayfada İngilizceye yönlenir (nginx),
  // dili kendisi değiştiren bu çerezle bir daha yönlenmez.
  document.addEventListener("click", (e) => {
    const a = (e.target as Element).closest<HTMLAnchorElement>("a[hreflang]");
    if (a?.hreflang) document.cookie = `dil=${a.hreflang}; path=/; max-age=31536000; SameSite=Lax; Secure`;
  });

  // Mobil menü
  const menu = $("#menu"), links = $("#links");
  const closeMenu = () => { links?.classList.remove("open"); menu?.setAttribute("aria-expanded", "false"); menu?.setAttribute("aria-label", menu?.dataset.open || ""); };
  menu?.addEventListener("click", () => {
    const open = !links?.classList.contains("open");
    links?.classList.toggle("open", open);
    menu.setAttribute("aria-expanded", String(open));
    menu.setAttribute("aria-label", (open ? menu.dataset.close : menu.dataset.open) || "");
    play("select", .35);
  });
  links?.addEventListener("click", (e) => { if ((e.target as Element).closest("a")) closeMenu(); });
  addEventListener("keydown", (e) => { if (e.key === "Escape") closeMenu(); });
  document.addEventListener("click", (e) => { const el = e.target as Element; if (links?.classList.contains("open") && !el.closest("#links, #menu")) closeMenu(); });

  // XP çubuğu: kaydırma ilerlemesi, sonunda "LEVEL UP"
  const xp = $("#xp"), xpLabel = $("#xp-label");
  let leveled = false;
  const onScroll = () => {
    const max = document.documentElement.scrollHeight - innerHeight;
    const p = max > 0 ? scrollY / max : 0;
    if (xp) xp.style.width = (Math.round(p * 40) / 40) * 100 + "%";
    if (max > 400 && p > 0.985 && !leveled) {
      leveled = true; xpLabel?.classList.add("show"); play("levelup", .45);
      setTimeout(() => xpLabel?.classList.remove("show"), 2200);
    }
  };
  addEventListener("scroll", onScroll, { passive: true }); onScroll();

  // CVSS çubukları (10 parça)
  document.querySelectorAll<HTMLElement>(".cvss").forEach((c) => {
    const n = Math.round(Number(c.dataset.score));
    for (let i = 0; i < 10; i++) { const b = document.createElement("i"); if (i < n) { b.className = "on"; b.style.animationDelay = i * 60 + "ms"; } c.append(b); }
  });

  // Yol arkadaşı: sayfanın varsayılan pozu, data-buddy taşıyan bölümlerde poz değiştirir
  const buddy = $("#buddy"), buddyImg = $<HTMLImageElement>("#buddy-img"), buddySay = $("#buddy-say");
  let buddyOff = store.get("yoldas") === "kapali";
  let currentPose = buddy?.dataset.pose || "";
  const sayBox = buddy?.querySelector(".say");
  let quietTimer: ReturnType<typeof setTimeout> | undefined;
  const speak = () => { sayBox?.classList.remove("quiet"); clearTimeout(quietTimer); quietTimer = setTimeout(() => sayBox?.classList.add("quiet"), 3800); };
  $("#buddy-close")?.addEventListener("click", () => { buddyOff = true; store.set("yoldas", "kapali"); buddy?.classList.add("hidden"); play("cancel", .3); });
  buddyImg?.addEventListener("click", () => { speak(); play("blip", .3); });
  const showBuddy = () => { if (buddy && !buddyOff) { buddy.classList.remove("hidden"); speak(); } };
  if (buddy && !document.querySelector(".hero")) setTimeout(showBuddy, 1200); // iç sayfalarda kısa bir gecikmeyle

  const io = new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (!e.isIntersecting) continue;
      const sec = e.target as HTMLElement;
      sec.querySelector(".sec-head")?.classList.add("in");
      sec.querySelectorAll(".cvss").forEach((c) => c.classList.add("fill"));
      if (buddy && !buddyOff && sec.dataset.buddy) {
        buddy.classList.remove("hidden");
        if (currentPose !== sec.dataset.buddy && buddyImg && buddySay) {
          currentPose = sec.dataset.buddy;
          buddyImg.src = `/img/${currentPose}.webp`;
          if (!reduce) { buddyImg.classList.remove("swap"); void buddyImg.offsetWidth; buddyImg.classList.add("swap"); }
          buddySay.textContent = sec.dataset.say || "";
          speak();
        }
      }
    }
  }, { threshold: 0.3 });
  document.querySelectorAll("section.block, .page-head").forEach((s) => io.observe(s));
  const hero = document.querySelector(".hero");
  if (hero && buddy) new IntersectionObserver(([e]) => { if (e.isIntersecting) buddy.classList.add("hidden"); }, { threshold: 0.3 }).observe(hero);

  // Kopyala düğmeleri: data-copy="metin"
  document.querySelectorAll<HTMLButtonElement>("[data-copy]").forEach((btn) => btn.addEventListener("click", () => {
    const text = btn.dataset.copy || "";
    const label = btn.textContent;
    const done = () => { btn.textContent = btn.dataset.done || "✓"; play("confirm", .4); setTimeout(() => (btn.textContent = label), 1600); };
    const fallback = () => {
      const target = btn.dataset.target ? document.getElementById(btn.dataset.target) : null;
      if (target) { const r = document.createRange(); r.selectNodeContents(target); const s = getSelection(); s?.removeAllRanges(); s?.addRange(r); }
      btn.textContent = btn.dataset.sel || "✓";
    };
    try { navigator.clipboard.writeText(text).then(done, fallback); } catch { fallback(); }
  }));

  // Sürpriz: klavyede "sudo"
  let buf = "";
  addEventListener("keydown", (e) => {
    if (e.key.length !== 1 || (e.target as Element).closest("input, textarea")) return;
    buf = (buf + e.key.toLowerCase()).slice(-4);
    if (buf === "sudo") { const x = $("#intruder"); x?.classList.add("show"); play("error", .45); setTimeout(() => x?.classList.remove("show"), 2600); }
  });
}
