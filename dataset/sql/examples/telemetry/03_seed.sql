BEGIN;
INSERT INTO sites (id, name) VALUES
    ('cold_room', 'Harbor cold room'), ('packing', 'Packing area');
INSERT INTO devices (id, site_id, metric, unit, threshold_high) VALUES
    ('temp_cold', 'cold_room', 'temperature', 'C', 8.0),
    ('humidity_cold', 'cold_room', 'humidity', '%', 70.0),
    ('temp_packing', 'packing', 'temperature', 'C', 28.0);
INSERT INTO readings (device_id, recorded_at, value, quality) VALUES
    ('temp_cold', '2026-11-01T09:00:00Z', 4.0, 'good'),
    ('temp_cold', '2026-11-01T09:05:00Z', 5.5, 'good'),
    ('temp_cold', '2026-11-01T09:10:00Z', 9.0, 'good'),
    ('humidity_cold', '2026-11-01T09:00:00Z', 45.0, 'good'),
    ('humidity_cold', '2026-11-01T09:05:00Z', 46.0, 'good'),
    ('humidity_cold', '2026-11-01T09:10:00Z', 70.0, 'suspect'),
    ('temp_packing', '2026-11-01T09:00:00Z', 20.0, 'good'),
    ('temp_packing', '2026-11-01T09:05:00Z', 21.0, 'good'),
    ('temp_packing', '2026-11-01T09:10:00Z', 22.0, 'good');
INSERT INTO alert_events (id, device_id, reading_at, code)
VALUES (1, 'temp_cold', '2026-11-01T09:10:00Z', 'high_threshold');
COMMIT;
