-- Repeat this import without duplicate readings.
BEGIN IMMEDIATE;
INSERT INTO readings (device_id, recorded_at, value, quality) VALUES
    ('temp_cold', '2026-11-01T09:15:00Z', 7.0, 'good'),
    ('humidity_cold', '2026-11-01T09:15:00Z', 47.0, 'good')
ON CONFLICT (device_id, recorded_at) DO UPDATE
SET value = excluded.value, quality = excluded.quality;

-- An operator checked the door seal after the high reading.
UPDATE alert_events SET acknowledged = 1 WHERE id = 1;
COMMIT;
