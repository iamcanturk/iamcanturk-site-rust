-- iamcanturk.dev database backup
-- Created: {{ZAMAN}}
-- Downloaded by: {{IP}}  (hello 👋)
--
-- Bad news: there is no database here, this site is static.
-- Good news: there's a series that teaches security in 30 seconds: https://iamcanturk.dev/en/shorts/

CREATE TABLE IF NOT EXISTS disappointments (id INT, message VARCHAR(255));
INSERT INTO disappointments VALUES (1, 'nice try');
SELECT message FROM disappointments;
