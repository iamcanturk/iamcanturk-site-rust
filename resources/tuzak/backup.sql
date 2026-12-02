-- iamcanturk.dev veritabanı yedeği
-- Oluşturulma: {{ZAMAN}}
-- İndiren: {{IP}}  (merhaba 👋)
--
-- Kötü haber: burada veritabanı yok, site statik.
-- İyi haber: güvenliği 30 saniyede öğreten bir seri var: https://iamcanturk.dev/shorts/

CREATE TABLE IF NOT EXISTS hayal_kirikliklari (id INT, mesaj VARCHAR(255));
INSERT INTO hayal_kirikliklari VALUES (1, 'nice try');
SELECT mesaj FROM hayal_kirikliklari;
