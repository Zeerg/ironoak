BEGIN;
ALTER TABLE tasks ADD COLUMN version INTEGER NOT NULL DEFAULT 1 CHECK (version >= 1);
ALTER TABLE tasks ADD COLUMN due_at TEXT;

CREATE INDEX idx_tasks_project_status ON tasks(project_id, status);
CREATE INDEX idx_task_events_task_time ON task_events(task_id, occurred_at);
PRAGMA user_version = 2;
COMMIT;
