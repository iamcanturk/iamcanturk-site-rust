// Bug avı: boşta gezinen birkaç bug + "başlat" ile 30 saniyelik tur.
// Türler: yeşil (kolay), kırmızı (hızlı), kalkanlı (iki vuruş), altın (+3 sn), mor dosya (özellik, vurma!).
// Hızlı art arda vuruşlar kombo çarpanı verir; ıskalamak komboyu sıfırlar. Rekor tarayıcıda saklanır.
import "../css/hunt.css";
import { play, reduce, store } from "./site";

export type HuntText = {
  start: string; again: string; share: string; close: string; score: string; best: string; time: string; combo: string;
  go: string; first: string; ten: string; feature: string; miss: string; gold: string; over: string; newBest: string;
  rankLabel: string; ranks: string[]; shareText: (s: number, r: string) => string;
};
type Type = "bug" | "fast" | "armor" | "gold" | "feature";
type Bug = { el: HTMLButtonElement; type: Type; x: number; y: number; vx: number; vy: number; t: number; hp: number; s: number; dead: boolean };

const TYPES: Record<Type, { pts: number; spd: [number, number]; hp: number; s: number }> = {
  bug: { pts: 10, spd: [45, 90], hp: 1, s: 44 },
  fast: { pts: 25, spd: [150, 215], hp: 1, s: 40 },
  armor: { pts: 30, spd: [35, 60], hp: 2, s: 52 },
  gold: { pts: 50, spd: [115, 150], hp: 1, s: 46 },
  feature: { pts: -30, spd: [28, 50], hp: 1, s: 46 },
};
const RANKS = [0, 120, 260, 450, 700];
const ROUND = 30;

type Opts = {
  field: HTMLElement;            // bug'ların gezdiği alan (position: relative)
  text: HuntText;
  ambient?: number;              // boşta gezinen bug sayısı
  top?: number;                  // alanın üst kısmında bu oran kadar boşluk bırak
  bottom?: number;               // alt boşluk (px)
  say?: (msg: string) => void;
  onIdleSquash?: (n: number) => void;
  onStart?: () => void;
  onEnd?: (score: number, rank: number) => void;
  shareUrl: string;
};

export function createHunt(o: Opts) {
  const { field, text: T } = o;
  field.classList.add("hunt-field");
  const layer = document.createElement("div"); layer.className = "hunt-layer"; field.append(layer);
  const hud = document.createElement("div"); hud.className = "hunt-hud"; hud.setAttribute("aria-live", "off");
  hud.innerHTML = `<div class="time"><b>30</b><small>${T.time}</small></div><div class="score"><b>0</b><small>${T.score}</small></div><div class="combo"><b>x1</b><small>${T.combo}</small></div>`;
  field.append(hud);
  const over = document.createElement("div"); over.className = "hunt-over"; over.setAttribute("role", "dialog"); over.setAttribute("aria-modal", "false");
  field.append(over);
  const $ = (s: string) => hud.querySelector(s) as HTMLElement;

  let mode: "idle" | "play" | "over" = "idle";
  let bugs: Bug[] = [], idleCount = 0, score = 0, combo = 0, lastHit = 0, timeLeft = ROUND, elapsed = 0, spawnIn = 0;
  let best = Number(store.get("bugrekor") || 0);
  let last = performance.now(), paused = false;
  const slow = reduce ? 0.55 : 1;

  const area = () => ({ w: field.clientWidth, h: field.clientHeight });
  const bounds = (b: Bug) => { const { w, h } = area(); return { minX: 0, maxX: w - b.s, minY: h * (o.top ?? 0.2), maxY: h - b.s - (o.bottom ?? 30) }; };
  const rnd = (a: number, b: number) => a + Math.random() * (b - a);

  function aim(b: Bug, toward?: { x: number; y: number }) {
    const [a, z] = TYPES[b.type].spd;
    const sp = rnd(a, z) * slow * (mode === "play" ? 1 + elapsed / ROUND * 0.5 : 1);
    let ang = Math.random() * Math.PI * 2;
    if (toward) ang = Math.atan2(toward.y - b.y, toward.x - b.x) + rnd(-0.6, 0.6);
    b.vx = Math.cos(ang) * sp; b.vy = Math.sin(ang) * sp; b.t = rnd(0.7, 2.2);
  }
  function place(b: Bug) {
    const deg = Math.round(Math.atan2(b.vy, b.vx) / (Math.PI / 4)) * 45 + 90;
    b.el.style.transform = `translate(${Math.round(b.x / 2) * 2}px, ${Math.round(b.y / 2) * 2}px)`;
    (b.el.firstElementChild as SVGElement).style.rotate = b.type === "feature" ? "0deg" : `${deg}deg`;
  }
  function pickType(): Type {
    if (mode !== "play") return "bug";
    const w: [Type, number][] = [["bug", 50], ["fast", elapsed > 4 ? 22 : 0], ["armor", elapsed > 7 ? 16 : 0], ["gold", elapsed > 3 ? 6 : 0], ["feature", elapsed > 3 ? 12 : 0]];
    let r = Math.random() * w.reduce((s, [, n]) => s + n, 0);
    for (const [t, n] of w) if ((r -= n) < 0) return t;
    return "bug";
  }
  function spawn(type = pickType()) {
    const { w, h } = area();
    const def = TYPES[type];
    const el = document.createElement("button");
    el.type = "button"; el.className = "hbug"; el.dataset.type = type;
    el.style.setProperty("--s", def.s + "px");
    el.setAttribute("aria-label", type === "feature" ? "feature" : "bug");
    el.innerHTML = `<svg viewBox="0 0 9 8" aria-hidden="true"><use href="#bug-${type}"/></svg>`;
    const left = Math.random() < 0.5;
    const b: Bug = { el, type, x: left ? -def.s : w, y: rnd(h * (o.top ?? 0.2), h - def.s - (o.bottom ?? 30)), vx: 0, vy: 0, t: 0, hp: def.hp, s: def.s, dead: false };
    aim(b, { x: rnd(w * 0.25, w * 0.75), y: rnd(h * 0.35, h * 0.8) });
    el.addEventListener("pointerdown", (e) => { e.preventDefault(); e.stopPropagation(); hit(b); });
    el.addEventListener("keydown", (e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); hit(b); } });
    layer.append(el); bugs.push(b); place(b);
  }

  // ---------- Efektler ----------
  const center = (b: Bug) => ({ x: b.x + b.s / 2, y: b.y + b.s / 2 });
  function pop(x: number, y: number, txt: string, cls = "") {
    const p = document.createElement("div"); p.className = "hunt-pop " + cls; p.textContent = txt;
    p.style.left = Math.round(x - 12) + "px"; p.style.top = Math.round(y - 34) + "px"; field.append(p);
    setTimeout(() => p.remove(), 780);
  }
  function sparks(x: number, y: number, colors: string[], n = 8) {
    if (reduce) return;
    for (let k = 0; k < n; k++) {
      const s = document.createElement("div"); s.className = "hunt-spark"; s.style.background = colors[k % colors.length];
      const a = (k / n) * Math.PI * 2, d = rnd(24, 44);
      s.style.left = x + "px"; s.style.top = y + "px"; field.append(s);
      s.animate([{ transform: "translate(0,0)" }, { transform: `translate(${Math.round(Math.cos(a) * d / 4) * 4}px, ${Math.round(Math.sin(a) * d / 4) * 4}px)`, opacity: 0 }], { duration: 420, easing: "steps(6)" }).onfinish = () => s.remove();
    }
  }
  function splat(x: number, y: number, color: string) {
    const s = document.createElement("div"); s.className = "hunt-splat";
    s.style.left = x - 15 + "px"; s.style.top = y - 4 + "px"; s.style.background = `radial-gradient(ellipse at center, ${color} 0 45%, transparent 46%)`;
    layer.before(s); setTimeout(() => s.remove(), 1700);
  }
  function shake() { if (reduce) return; field.classList.remove("shake"); void field.offsetWidth; field.classList.add("shake"); }
  const buzz = (ms: number) => { try { navigator.vibrate?.(ms); } catch { /* yok */ } };
  const COLORS: Record<Type, string[]> = { bug: ["#3ddc84", "#a4b5ff", "#f2f4ff"], fast: ["#ff5c6c", "#ffb0b8", "#f2f4ff"], armor: ["#a4b5ff", "#4f6bff", "#f2f4ff"], gold: ["#ffc94a", "#ffe39a", "#f2f4ff"], feature: ["#9466ff", "#cbb5ff"] };
  const SPLAT: Record<Type, string> = { bug: "rgba(61,220,132,.5)", fast: "rgba(255,92,108,.5)", armor: "rgba(111,134,255,.5)", gold: "rgba(255,201,74,.55)", feature: "rgba(148,102,255,.5)" };

  function remove(b: Bug, ms = 320) {
    b.dead = true; b.el.classList.add("dead");
    setTimeout(() => { b.el.remove(); bugs = bugs.filter((x) => x !== b); }, ms);
  }

  // ---------- Vuruş ----------
  function hit(b: Bug) {
    if (b.dead || mode === "over") return;
    const c = center(b), now = performance.now();
    if (b.type === "feature") {
      remove(b);
      if (mode === "play") { score = Math.max(0, score + TYPES.feature.pts); combo = 0; updateHud(); }
      pop(c.x, c.y, mode === "play" ? "−30" : "✗", "bad big"); shake(); buzz(40); play("error", .4);
      o.say?.(T.feature);
      return;
    }
    b.hp--;
    if (b.hp > 0) {
      b.el.classList.add("cracked"); sparks(c.x, c.y, COLORS.armor, 4); play("pop", .35); buzz(8);
      aim(b); b.vx *= 1.6; b.vy *= 1.6;
      return;
    }
    remove(b);
    splat(c.x, c.y + b.s / 4, SPLAT[b.type]); sparks(c.x, c.y, COLORS[b.type]); buzz(12);
    if (mode === "play") {
      combo = now - lastHit < 1100 ? combo + 1 : 1; lastHit = now;
      const mult = Math.min(5, 1 + Math.floor((combo - 1) / 3));
      const pts = TYPES[b.type].pts * mult;
      score += pts;
      if (b.type === "gold") { timeLeft += 3; o.say?.(T.gold); play("levelup", .35); pop(c.x, c.y, `+${pts} +3s`, "gold big"); }
      else { pop(c.x, c.y, mult > 1 ? `+${pts} x${mult}` : `+${pts}`, mult > 2 ? "big" : ""); play("coin", .4); }
      updateHud();
    } else {
      idleCount++; o.onIdleSquash?.(idleCount); play("coin", .4); pop(c.x, c.y, "+1");
      if (idleCount === 1) o.say?.(T.first);
      if (idleCount === 10) o.say?.(T.ten);
      setTimeout(() => mode === "idle" && bugs.length < (o.ambient ?? 4) && spawn("bug"), rnd(900, 2000));
    }
  }
  field.addEventListener("pointerdown", (e) => {
    if (mode !== "play" || (e.target as Element).closest("button, a")) return;
    combo = 0; updateHud();
    const r = field.getBoundingClientRect();
    pop(e.clientX - r.left, e.clientY - r.top + 10, T.miss, "miss"); play("cancel", .2);
  });

  // ---------- Gösterge ----------
  function updateHud() {
    const tEl = $(".time");
    tEl.querySelector("b")!.textContent = String(Math.ceil(timeLeft)).padStart(2, "0");
    tEl.classList.toggle("low", timeLeft <= 5);
    $(".score b").textContent = String(score);
    const mult = combo ? Math.min(5, 1 + Math.floor((combo - 1) / 3)) : 1;
    $(".combo b").textContent = "x" + mult;
    $(".combo").classList.toggle("hot", mult > 1);
  }

  // ---------- Tur ----------
  function start() {
    for (const b of bugs) b.el.remove();
    bugs = []; score = 0; combo = 0; elapsed = 0; timeLeft = ROUND; spawnIn = 0.2;
    mode = "play"; field.classList.remove("over"); field.classList.add("playing");
    updateHud(); o.onStart?.(); o.say?.(T.go); play("select", .4);
    for (let k = 0; k < 3; k++) spawn("bug");
  }
  function end() {
    mode = "over"; field.classList.remove("playing"); field.classList.add("over");
    for (const b of bugs) remove(b, 200);
    const rank = RANKS.reduce((r, min, i) => (score >= min ? i : r), 0);
    const isBest = score > best;
    if (isBest) { best = score; store.set("bugrekor", String(best)); }
    over.innerHTML = `<div class="panel"><div class="bar"><i></i><i></i><i></i><span>bug-avi.log</span></div><div class="in">
      <h3>${T.over}</h3><div class="sc">${score}</div>
      <div class="hbest${isBest ? " new" : ""}">${isBest && score > 0 ? T.newBest : `${T.best}: ${best}`}</div>
      <div class="rank"><small>${T.rankLabel}</small>${T.ranks[rank]}</div>
      <div class="btns"><button class="btn gold" type="button" data-a="again">${T.again}</button><button class="btn ghost" type="button" data-a="share">${T.share}</button><button class="btn ghost" type="button" data-a="close">${T.close}</button></div>
    </div></div>`;
    (over.querySelector('[data-a="again"]') as HTMLElement).focus({ preventScroll: true });
    play(isBest ? "levelup" : "confirm", .45);
    o.onEnd?.(score, rank);
  }
  over.addEventListener("click", async (e) => {
    const a = (e.target as HTMLElement).closest<HTMLElement>("[data-a]")?.dataset.a;
    if (a === "again") start();
    if (a === "close") { mode = "idle"; field.classList.remove("over"); for (let k = 0; k < (o.ambient ?? 4); k++) setTimeout(() => spawn("bug"), k * 500); }
    if (a === "share") {
      const rank = RANKS.reduce((r, min, i) => (score >= min ? i : r), 0);
      const msg = T.shareText(score, T.ranks[rank]);
      if (navigator.share) { try { await navigator.share({ text: msg, url: o.shareUrl }); } catch { /* iptal */ } }
      else open(`https://x.com/intent/post?text=${encodeURIComponent(msg)}&url=${encodeURIComponent(o.shareUrl)}`, "_blank", "noopener");
    }
  });
  addEventListener("keydown", (e) => { if (e.key === "Escape" && mode === "over") over.querySelector<HTMLElement>('[data-a="close"]')?.click(); });

  // ---------- Döngü ----------
  document.addEventListener("visibilitychange", () => { paused = document.hidden; last = performance.now(); });
  function tick(now: number) {
    const dt = Math.min(0.05, (now - last) / 1000); last = now;
    if (!paused) {
      if (mode === "play") {
        elapsed += dt; timeLeft -= dt;
        spawnIn -= dt;
        const p = Math.min(1, elapsed / ROUND), maxAlive = Math.round(5 + p * 7);
        if (spawnIn <= 0 && bugs.filter((b) => !b.dead).length < maxAlive) { spawn(); spawnIn = 0.85 - p * 0.5; }
        if (Math.ceil(timeLeft) !== Math.ceil(timeLeft + dt)) updateHud();
        if (timeLeft <= 0) { timeLeft = 0; updateHud(); end(); }
      }
      for (const b of bugs) {
        if (b.dead) continue;
        b.t -= dt; if (b.t <= 0) aim(b);
        b.x += b.vx * dt; b.y += b.vy * dt;
        const { minX, maxX, minY, maxY } = bounds(b);
        if (b.x < minX && b.vx < 0) { b.vx = Math.abs(b.vx); } else if (b.x > maxX && b.vx > 0) { b.vx = -Math.abs(b.vx); }
        if (b.y < minY && b.vy < 0) { b.vy = Math.abs(b.vy); } else if (b.y > maxY && b.vy > 0) { b.vy = -Math.abs(b.vy); }
        place(b);
      }
    }
    requestAnimationFrame(tick);
  }
  for (let k = 0; k < (o.ambient ?? 4); k++) setTimeout(() => mode === "idle" && spawn("bug"), k * 700);
  requestAnimationFrame(tick);

  return { start, get mode() { return mode; } };
}
