"""Parse documents and check the links in the Harbor task scenario."""

import json
from pathlib import Path
import unittest
from urllib.parse import urlsplit


ROOT = Path(__file__).resolve().parent


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate key: {key}")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError(f"Non-finite number: {value}")


def walk(value):
    if isinstance(value, dict):
        yield value
        for child in value.values():
            yield from walk(child)
    elif isinstance(value, list):
        for child in value:
            yield from walk(child)


class DocumentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.documents = {
            str(path.relative_to(ROOT)): json.loads(
                path.read_text(encoding="utf-8"),
                object_pairs_hook=unique_object,
                parse_constant=reject_constant,
            )
            for path in sorted(ROOT.rglob("*.json"))
        }

    def test_document_count_and_local_contract_references(self):
        self.assertEqual(len(self.documents), 19)
        for name, document in self.documents.items():
            for node in walk(document):
                for key in ("$ref", "externalValue"):
                    if key not in node:
                        continue
                    reference = urlsplit(node[key])
                    self.assertFalse(reference.scheme, (name, node[key]))
                    self.assertFalse(reference.netloc, (name, node[key]))
                    target = (ROOT / name).parent / reference.path
                    if not reference.path:
                        target = ROOT / name
                    target = target.resolve()
                    self.assertTrue(target.is_relative_to(ROOT))
                    target_name = str(target.relative_to(ROOT))
                    self.assertIn(target_name, self.documents)
                    value = self.documents[target_name]
                    if reference.fragment:
                        self.assertTrue(reference.fragment.startswith("/"))
                        for part in reference.fragment[1:].split("/"):
                            value = value[part.replace("~1", "/").replace("~0", "~")]

    def test_pagination_and_named_resources(self):
        expected = self.documents["fixtures/pagination.expected.json"]
        project = self.documents["api/project.response.json"]
        users = {member["id"] for member in project["members"]}
        tasks = []
        cursor = None
        for page_case in expected["pages"]:
            self.assertEqual(page_case["input_cursor"], cursor)
            page = self.documents[page_case["document"]]
            self.assertEqual([task["id"] for task in page["items"]], page_case["ids"])
            self.assertEqual(page["page"]["limit"], expected["limit"])
            self.assertEqual(page["page"]["next_cursor"], page_case["next_cursor"])
            cursor = page["page"]["next_cursor"]
            self.assertEqual(page["page"]["has_more"], cursor is not None)
            if cursor is not None:
                self.assertEqual(cursor, page["items"][-1]["id"])
                self.assertIsNotNone(page["links"]["next"])
            else:
                self.assertIsNone(page["links"]["next"])
            tasks.extend(page["items"])
        ids = [task["id"] for task in tasks]
        self.assertEqual(ids, expected["all_ids"])
        self.assertEqual(ids, sorted(set(ids)))
        self.assertEqual(len(ids), expected["total"])
        self.assertEqual(tasks[0], self.documents["api/task.response.json"])
        schema = self.documents["schemas/task.schema.json"]
        seed = self.documents["fixtures/taskboard.seed.json"]
        self.assertEqual(seed["project"]["id"], project["id"])
        self.assertEqual({user["id"] for user in seed["users"]}, users)
        for task, row in zip(tasks, seed["tasks"], strict=True):
            self.assertEqual(set(task), set(schema["required"]))
            self.assertEqual(task["project_id"], project["id"])
            self.assertIn(task["status"], schema["properties"]["status"]["enum"])
            self.assertTrue(set(task["labels"]).issubset(project["labels"]))
            self.assertIn(task["assignee_id"], users | {None})
            for key, value in row.items():
                self.assertEqual(task[key], value)

    def test_event_replay_and_request(self):
        events = sorted(
            (value for name, value in self.documents.items() if name.startswith("events/")),
            key=lambda value: value["sequence"],
        )
        cases = self.documents["fixtures/status-transitions.json"]
        self.assertEqual([event["id"] for event in events], cases["event_ids"])
        self.assertEqual([event["sequence"] for event in events], [41, 42, 43])
        task = dict(events[0]["data"]["task"])
        request = self.documents["api/create-task.request.json"]
        self.assertEqual(set(request), set(self.documents["schemas/task-create.schema.json"]["required"]))
        for key, value in request.items():
            self.assertEqual(task[key], value)
        allowed = {(case["from"], case["to"]) for case in cases["cases"] if case["allowed"]}
        for event in events[1:]:
            data = event["data"]
            self.assertEqual(event["subject"], "tasks/" + task["id"])
            self.assertEqual(data["task_id"], task["id"])
            self.assertEqual(data["previous_status"], task["status"])
            self.assertIn((task["status"], data["status"]), allowed)
            self.assertEqual(data["version"], task["version"] + 1)
            self.assertGreater(event["time"], task["updated_at"])
            task.update(status=data["status"], version=data["version"], updated_at=event["time"])
            if event["sequence"] == 42:
                self.assertEqual(task, self.documents["api/task.response.json"])
        update = self.documents["api/update-task.request.json"]
        self.assertEqual(task["status"], update["status"])
        self.assertEqual(task["version"], update["expected_version"] + 1)

    def test_contract_versions_and_error_codes(self):
        contract = self.documents["api/openapi.json"]
        self.assertEqual(contract["openapi"], "3.1.0")
        for name in ("task", "task-create"):
            schema = self.documents[f"schemas/{name}.schema.json"]
            self.assertEqual(schema["$schema"], contract["jsonSchemaDialect"])
        for filename, status in (("validation-error", 422), ("conflict-error", 409)):
            problem = self.documents[f"api/{filename}.json"]
            self.assertEqual(problem["status"], status)
            self.assertEqual(problem["instance"], "/v1/tasks/task_101")
            self.assertIn(str(status), contract["paths"]["/tasks/{task_id}"]["patch"]["responses"])


if __name__ == "__main__":
    unittest.main()
