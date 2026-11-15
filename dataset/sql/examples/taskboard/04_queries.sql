-- Open tasks retain rows without an assignee.
SELECT t.id, p.name, t.title, COALESCE(u.display_name, 'Unassigned') AS assignee
FROM tasks AS t
JOIN projects AS p ON p.id = t.project_id
LEFT JOIN users AS u ON u.id = t.assignee_id
WHERE t.project_id = 'prj_harbor' AND t.status <> 'done'
ORDER BY t.id;

-- Count each task once. An unassigned task is not necessarily open.
SELECT project_id, COUNT(*) AS total,
       SUM(CASE WHEN status = 'done' THEN 1 ELSE 0 END) AS completed,
       SUM(CASE WHEN assignee_id IS NULL THEN 1 ELSE 0 END) AS unassigned
FROM tasks
GROUP BY project_id
ORDER BY project_id;

SELECT e.id, e.from_status, e.to_status, u.display_name
FROM task_events AS e
JOIN users AS u ON u.id = e.actor_id
WHERE e.task_id = 101
ORDER BY e.occurred_at, e.id;
