"""Read configuration examples with Python 3.12 tomllib."""

import datetime
from pathlib import Path
import tomllib
import unittest


ROOT = Path(__file__).resolve().parent


class ConfigurationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.documents = {
            str(path.relative_to(ROOT)): tomllib.loads(path.read_text(encoding="utf-8"))
            for path in sorted(ROOT.rglob("*.toml"))
        }

    def test_document_count_and_workspace_links(self):
        self.assertEqual(len(self.documents), 14)
        workspace = self.documents["rust/Cargo.toml"]["workspace"]
        packages = {}
        for member in workspace["members"]:
            manifest = self.documents[f"rust/{member}/Cargo.toml"]
            package = manifest["package"]
            packages[package["name"]] = member
            for field in ("version", "edition", "rust-version", "license", "publish"):
                self.assertEqual(package[field], {"workspace": True})
                self.assertIn(field, workspace["package"])
        dependency = workspace["dependencies"]["task-domain"]
        self.assertEqual(dependency["path"], packages["task-domain"])
        app = self.documents["rust/apps/taskboard/Cargo.toml"]
        self.assertEqual(app["dependencies"]["task-domain"], {"workspace": True})

    def test_service_and_deployments(self):
        service = self.documents["service/taskboard.toml"]
        routes = self.documents["service/routes.toml"]
        self.assertEqual(service["project_id"], "prj_harbor")
        self.assertIn("mode=memory", service["database"]["uri"])
        keys = [(route["method"], route["path"]) for route in routes["routes"]]
        self.assertEqual(len(keys), len(set(keys)))
        self.assertIn(("PATCH", "/v1/tasks/{task_id}"), keys)
        for environment in ("development", "production"):
            deploy = self.documents[f"deploy/{environment}.toml"]
            self.assertEqual(deploy["service"], service["name"])
            self.assertEqual(deploy["listener"]["port"], service["server"]["port"])
            self.assertIn(("GET", deploy["healthcheck"]["path"]), keys)
            self.assertTrue(deploy["runtime"]["read_only_filesystem"])
        production = self.documents["deploy/production.toml"]
        self.assertEqual(production["runtime"]["file_mode"], 416)
        self.assertTrue(production["rollout"]["approval_required"])

    def test_dates_and_multiline_strings(self):
        calendar = self.documents["data/release-calendar.toml"]
        self.assertEqual(calendar["release_date"], datetime.date(2026, 11, 6))
        self.assertEqual(calendar["office_opens"], datetime.time(9, 0))
        self.assertIsNotNone(calendar["freeze_at"].tzinfo)
        self.assertEqual(calendar["review_at"].utcoffset(), datetime.timedelta(hours=-5))
        self.assertIsNone(calendar["local_rehearsal"].tzinfo)
        self.assertIn("task_102", calendar["message"]["body"])
        self.assertEqual(len(calendar["message"]["checklist"].splitlines()), 3)
        self.assertLess(calendar["freeze_at"], calendar["review_at"])

    def test_catalog_and_import_profile(self):
        catalog = self.documents["data/catalog.toml"]
        books = catalog["books"]
        self.assertEqual(catalog["currency"], "USD")
        self.assertEqual(len({book["isbn"] for book in books}), 3)
        self.assertEqual(sum(book["stock"] for book in books), 13)
        self.assertEqual(sum(book["price_cents"] * book["stock"] for book in books), 37600)
        for book in books:
            self.assertEqual(len(book["shipping"]["dimensions_mm"]), 3)
        profile = self.documents["data/import-profile.toml"]
        self.assertEqual(profile["conflicts"]["key"], ["isbn"])
        self.assertIn("order_items.unit_price_cents", profile["conflicts"]["preserve"])
        self.assertEqual([row[0] for row in profile["preview"]["rows"]], [book["isbn"] for book in books[:2]])

    def test_logging_handler_links(self):
        logging = self.documents["service/logging.toml"]
        for handler in logging["handlers"].values():
            self.assertIn(handler["formatter"], logging["formatters"])
        for logger in [logging["root"], *logging["loggers"].values()]:
            self.assertTrue(set(logger["handlers"]).issubset(logging["handlers"]))


if __name__ == "__main__":
    unittest.main()
