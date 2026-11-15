BEGIN;
INSERT INTO users (id, display_name) VALUES
    ('usr_maya', 'Maya Chen'),
    ('usr_theo', 'Theo Okafor');
INSERT INTO projects (id, name) VALUES ('prj_harbor', 'Harbor release');
INSERT INTO project_members (project_id, user_id) VALUES
    ('prj_harbor', 'usr_maya'), ('prj_harbor', 'usr_theo');

INSERT INTO tasks
    (id, project_id, title, status, assignee_id, created_at, updated_at, version, due_at)
VALUES
    (101, 'prj_harbor', 'Publish release notes', 'in_progress', 'usr_maya',
     '2026-11-01T09:00:00Z', '2026-11-01T10:00:00Z', 2, '2026-11-04T17:00:00Z'),
    (102, 'prj_harbor', 'Check keyboard navigation', 'todo', 'usr_theo',
     '2026-11-01T09:05:00Z', '2026-11-01T09:05:00Z', 1, '2026-11-05T17:00:00Z'),
    (103, 'prj_harbor', 'Archive launch checklist', 'done', NULL,
     '2026-11-01T09:10:00Z', '2026-11-01T09:30:00Z', 2, NULL);

-- These events match the first two JSON event records.
INSERT INTO task_events (id, task_id, actor_id, from_status, to_status, occurred_at) VALUES
    (41, 101, 'usr_maya', NULL, 'todo', '2026-11-01T09:00:00Z'),
    (42, 101, 'usr_maya', 'todo', 'in_progress', '2026-11-01T10:00:00Z');
COMMIT;
