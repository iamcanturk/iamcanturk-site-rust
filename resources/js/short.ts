import { play, store } from "./site";
// Instagram: tıklayınca gerçek gömmeyi kur; Instagram'ın eklediği iframe'e erişilebilir başlık ver
document.querySelectorAll<HTMLElement>("[data-ig]").forEach((kutu) => {
  kutu.querySelector("[data-ig-load]")?.addEventListener("click", () => {
    const ig = kutu.dataset.ig!;
    kutu.classList.add("yuklendi");
    kutu.innerHTML = `<blockquote class="instagram-media" data-instgrm-permalink="${ig}" data-instgrm-version="14" data-instgrm-captioned><a href="${ig}" rel="noopener" target="_blank">Instagram</a></blockquote>`;
    new MutationObserver((_, o) => { const f = kutu.querySelector("iframe"); if (f) { f.title = document.title; o.disconnect(); } }).observe(kutu, { childList: true, subtree: true });
    const w = window as unknown as { instgrm?: { Embeds: { process(): void } } };
    if (w.instgrm) w.instgrm.Embeds.process();
    else { const s = document.createElement("script"); s.async = true; s.src = "https://www.instagram.com/embed.js"; document.body.appendChild(s); }
  }, { once: true });
});
// Kontrol listesi: işaretlenenler bu tarayıcıda hatırlanır
document.querySelectorAll<HTMLElement>("[data-checks]").forEach((list) => {
  const key = "liste:" + list.dataset.checks;
  let saved: number[] = [];
  try { saved = JSON.parse(store.get(key) || "[]"); } catch { /* bozuk kayıt */ }
  list.querySelectorAll<HTMLInputElement>("input").forEach((box) => {
    const i = Number(box.dataset.i), li = box.closest("li")!;
    box.checked = saved.includes(i); li.classList.toggle("done", box.checked);
    box.addEventListener("change", () => {
      li.classList.toggle("done", box.checked);
      const now = [...list.querySelectorAll<HTMLInputElement>("input")].filter((b) => b.checked).map((b) => Number(b.dataset.i));
      store.set(key, JSON.stringify(now));
      play(box.checked ? "coin" : "cancel", .35);
    });
  });
});
