#!/usr/bin/env bash
# Aynı makinede eski (nginx + Astro dist/) ve yeni (Laravel Rust, release) sunucuyu oha ile ölçer.
#   scripts/olc.sh http://127.0.0.1:8812 http://127.0.0.1:8811 [süre] [bağlantı]
# PY ile başka bir Python verilebilir. Her adres için: istek/sn, ortalama ve p99 gecikme, başarı oranı. Bellek ölçümü ayrı (ps -o rss).
set -euo pipefail
ESKI=${1:?eski adres}; YENI=${2:?yeni adres}; SURE=${3:-10s}; C=${4:-50}
ADRESLER=(/ /yazilar/ /dockerima-bir-doktor-yazdim/ /shorts/6-haneli-kod/ /sitemap.xml /llms.txt /img/avatar.webp)
printf '%-32s %-5s %10s %10s %10s %8s\n' adres taraf "istek/sn" "ort ms" "p99 ms" "başarı"
for a in "${ADRESLER[@]}"; do
  for taraf in eski yeni; do
    kok=$ESKI; [ "$taraf" = yeni ] && kok=$YENI
    oha -z "$SURE" -c "$C" --no-tui --output-format json "$kok$a" | "${PY:-python3}" -c '
import json,sys; d=json.load(sys.stdin); s=d["summary"]; p=d["latencyPercentiles"]
print("%10.0f %10.2f %10.2f %7.1f%%" % (s["requestsPerSec"], s["average"]*1000, p["p99"]*1000, s["successRate"]*100))' | sed "s|^|$(printf '%-32s %-5s ' "$a" "$taraf")|"
  done
done
