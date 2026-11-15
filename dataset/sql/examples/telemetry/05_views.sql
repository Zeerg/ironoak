CREATE VIEW latest_good_readings AS
SELECT r.device_id, r.recorded_at, r.value
FROM readings AS r
WHERE r.quality = 'good'
  AND NOT EXISTS (
      SELECT 1 FROM readings AS newer
      WHERE newer.device_id = r.device_id AND newer.quality = 'good'
        AND newer.recorded_at > r.recorded_at
  );

CREATE VIEW device_statistics AS
SELECT d.id AS device_id, d.unit, COUNT(r.device_id) AS good_samples,
       ROUND(AVG(r.value), 2) AS mean_value, MAX(r.value) AS peak_value
FROM devices AS d
LEFT JOIN readings AS r ON r.device_id = d.id AND r.quality = 'good'
GROUP BY d.id, d.unit;

CREATE VIEW open_alerts AS
SELECT a.id, d.id AS device_id, s.name AS site_name,
       r.recorded_at, r.value, d.unit, d.threshold_high
FROM alert_events AS a
JOIN readings AS r ON r.device_id = a.device_id AND r.recorded_at = a.reading_at
JOIN devices AS d ON d.id = r.device_id
JOIN sites AS s ON s.id = d.site_id
WHERE a.acknowledged = 0;
