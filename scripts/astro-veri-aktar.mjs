// Tek seferlik taşıma betiği: Astro sitesindeki TypeScript sözlüklerini JSON'a çevirir.
// Kullanım: node scripts/astro-veri-aktar.mjs ../iamcanturk-site
// Fonksiyon olan metinler "{0}", "{1}" yer tutuculu dizgiye dönüşür. 1 için farklı sonuç veren
// (İngilizce tekil/çoğul) fonksiyonlar { one, other } olur.
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const kok = resolve(process.argv[2] ?? "../iamcanturk-site");
const al = (p) => import(pathToFileURL(resolve(kok, p)).href);

function duz(v) {
  if (typeof v === "function") {
    const args = Array.from({ length: v.length }, (_, i) => `{${i}}`);
    const other = v(...args);
    if (v.length === 1) {
      const one = v(1);
      if (one !== other.replaceAll("{0}", "1")) return { one: one.replaceAll("1", "{0}"), other };
    }
    return other;
  }
  if (Array.isArray(v)) return v.map(duz);
  if (v && typeof v === "object") return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, duz(x)]));
  return v;
}

const { UI } = await al("src/i18n.ts");
const { ABOUT } = await al("src/data/hakkimda.ts");
writeFileSync("content/data/ui.json", JSON.stringify(duz(UI), null, 2) + "\n");
writeFileSync("content/data/hakkimda.json", JSON.stringify(ABOUT, null, 2) + "\n");
console.log("content/data/ui.json ve hakkimda.json yazıldı");
