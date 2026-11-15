CREATE VIEW open_tasks AS
SELECT t.id, t.project_id, t.title, t.status,
       COALESCE(u.display_name, 'Unassigned') AS assignee
FROM tasks AS t
LEFT JOIN users AS u ON u.id = t.assignee_id
WHERE t.status <> 'done';

CREATE VIEW project_summary AS
SELECT p.id AS project_id, p.name, COUNT(t.id) AS total,
       COALESCE(SUM(CASE WHEN t.status = 'done' THEN 1 ELSE 0 END), 0) AS completed
FROM projects AS p
LEFT JOIN tasks AS t ON t.project_id = p.id
GROUP BY p.id, p.name;
