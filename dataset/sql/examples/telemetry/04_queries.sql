-- A suspect reading must not replace the latest good reading.
WITH ranked AS (
    SELECT device_id, recorded_at, value,
           ROW_NUMBER() OVER (PARTITION BY device_id ORDER BY recorded_at DESC) AS position
    FROM readings
    WHERE quality = 'good'
)
SELECT d.id, s.name, r.value, d.unit, r.recorded_at
FROM ranked AS r
JOIN devices AS d ON d.id = r.device_id
JOIN sites AS s ON s.id = d.site_id
WHERE r.position = 1
ORDER BY d.id;

SELECT device_id, COUNT(*) AS samples, ROUND(AVG(value), 2) AS mean_value, MAX(value) AS peak_value
FROM readings
WHERE quality = 'good'
GROUP BY device_id
ORDER BY device_id;

SELECT r.device_id, r.recorded_at, r.value, d.threshold_high
FROM readings AS r
JOIN devices AS d ON d.id = r.device_id
WHERE r.quality = 'good' AND d.enabled = 1 AND r.value > d.threshold_high
ORDER BY r.recorded_at, r.device_id;
