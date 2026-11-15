-- Apply this one-shot operation to the seeded snapshot.
BEGIN IMMEDIATE;
UPDATE tasks
SET status = 'done', version = version + 1, updated_at = '2026-11-02T15:30:00Z'
WHERE id = 101;

INSERT INTO task_events (id, task_id, actor_id, from_status, to_status, occurred_at)
VALUES (43, 101, 'usr_maya', 'in_progress', 'done', '2026-11-02T15:30:00Z');

-- A preview can roll back without undoing the completed task.
SAVEPOINT title_preview;
UPDATE tasks SET title = 'Draft keyboard review' WHERE id = 102;
ROLLBACK TO title_preview;
RELEASE title_preview;
COMMIT;
