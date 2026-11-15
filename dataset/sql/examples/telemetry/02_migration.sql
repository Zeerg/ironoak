BEGIN;
ALTER TABLE devices ADD COLUMN threshold_high REAL;
CREATE TABLE alert_events (
    id INTEGER PRIMARY KEY,
    device_id TEXT NOT NULL,
    reading_at TEXT NOT NULL,
    code TEXT NOT NULL CHECK (code = 'high_threshold'),
    acknowledged INTEGER NOT NULL DEFAULT 0 CHECK (acknowledged IN (0, 1)),
    FOREIGN KEY (device_id, reading_at)
        REFERENCES readings(device_id, recorded_at) ON DELETE CASCADE
);
CREATE INDEX idx_readings_time ON readings(recorded_at);
CREATE INDEX idx_alerts_device_ack ON alert_events(device_id, acknowledged);
PRAGMA user_version = 2;
COMMIT;
