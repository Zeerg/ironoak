PRAGMA foreign_keys = ON;

CREATE TABLE sites (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    timezone TEXT NOT NULL DEFAULT 'UTC'
);
CREATE TABLE devices (
    id TEXT PRIMARY KEY NOT NULL,
    site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE RESTRICT,
    metric TEXT NOT NULL,
    unit TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    CHECK ((metric = 'temperature' AND unit = 'C') OR
           (metric = 'humidity' AND unit = '%'))
);
CREATE TABLE readings (
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    recorded_at TEXT NOT NULL,
    value REAL NOT NULL,
    quality TEXT NOT NULL CHECK (quality IN ('good', 'suspect')),
    PRIMARY KEY (device_id, recorded_at)
);
PRAGMA user_version = 1;
