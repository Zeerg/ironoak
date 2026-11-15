"""Check authored HTML structure without claiming HTML5 conformance."""

from html.parser import HTMLParser
from pathlib import Path
import re
import unittest
from urllib.parse import unquote, urlsplit


ROOT = Path(__file__).resolve().parent
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"}


class PageParser(HTMLParser):
    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.nodes = []
        self.stack = []
        self.errors = []
        self.doctypes = []
        self.feed(text)
        self.close()
        if self.stack:
            self.errors.append("Unclosed tags: " + ", ".join(node["tag"] for node in self.stack))

    def handle_decl(self, declaration):
        self.doctypes.append(declaration.lower())

    def handle_starttag(self, tag, attrs):
        names = [name for name, _ in attrs]
        if len(names) != len(set(names)):
            self.errors.append(f"Duplicate attribute on {tag}")
        node = {
            "index": len(self.nodes), "tag": tag, "attrs": dict(attrs), "text": "",
            "parent": self.stack[-1]["index"] if self.stack else None,
            "ancestors": tuple(parent["tag"] for parent in self.stack),
        }
        self.nodes.append(node)
        if tag not in VOID:
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)
        if tag not in VOID:
            self.handle_endtag(tag)

    def handle_endtag(self, tag):
        if not self.stack or self.stack[-1]["tag"] != tag:
            self.errors.append(f"Unexpected closing tag: {tag}")
            return
        self.stack.pop()

    def handle_data(self, data):
        if self.stack:
            self.stack[-1]["text"] += data

    def elements(self, tag):
        return [node for node in self.nodes if node["tag"] == tag]


class PageTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pages = {
            path.resolve(): PageParser(path.read_text(encoding="utf-8"))
            for path in sorted(ROOT.rglob("*.html"))
        }

    def test_complete_page_structure(self):
        self.assertEqual(len(self.pages), 9)
        for path, page in self.pages.items():
            with self.subTest(page=str(path.relative_to(ROOT))):
                self.assertEqual(page.errors, [])
                self.assertEqual(page.doctypes, ["doctype html"])
                self.assertEqual(len(page.elements("html")), 1)
                self.assertEqual(page.elements("html")[0]["attrs"]["lang"], "en")
                self.assertEqual(len(page.elements("head")), 1)
                self.assertEqual(len(page.elements("body")), 1)
                titles = [node for node in page.elements("title") if "head" in node["ancestors"]]
                self.assertEqual(len(titles), 1)
                self.assertTrue(titles[0]["text"].strip())
                self.assertEqual(len(page.elements("h1")), 1)
                self.assertEqual(len(page.elements("main")), 1)
                self.assertEqual(page.elements("main")[0]["attrs"]["id"], "main")
                self.assertEqual(len(page.elements("footer")), 1)
                self.assertTrue(any(node["attrs"].get("charset") == "utf-8" for node in page.elements("meta")))
                for nav in page.elements("nav"):
                    self.assertTrue(nav["attrs"].get("aria-label"))

    def test_ids_labels_tables_and_details(self):
        for path, page in self.pages.items():
            with self.subTest(page=str(path.relative_to(ROOT))):
                ids = [node["attrs"]["id"] for node in page.nodes if "id" in node["attrs"]]
                self.assertEqual(len(ids), len(set(ids)))
                labels = {node["attrs"].get("for") for node in page.elements("label")}
                for node in page.nodes:
                    attrs = node["attrs"]
                    for key in ("aria-labelledby", "aria-describedby"):
                        for identifier in attrs.get(key, "").split():
                            self.assertIn(identifier, ids)
                    if node["tag"] in {"input", "select", "textarea"} and attrs.get("type") != "hidden":
                        self.assertIn(attrs.get("id"), labels)
                        self.assertTrue(attrs.get("name"))
                    if node["tag"] == "label":
                        self.assertIn(attrs.get("for"), ids)
                    if node["tag"] == "button":
                        self.assertIn(attrs.get("type"), {"submit", "reset", "button"})
                    if node["tag"] == "th":
                        self.assertIn(attrs.get("scope"), {"row", "col", "rowgroup", "colgroup"})
                    if node["tag"] == "img":
                        self.assertIn("alt", attrs)
                for table in page.elements("table"):
                    captions = [node for node in page.elements("caption") if node["parent"] == table["index"]]
                    self.assertEqual(len(captions), 1)
                    self.assertTrue(captions[0]["text"].strip())
                for details in page.elements("details"):
                    children = [node for node in page.nodes if node["parent"] == details["index"]]
                    self.assertTrue(children)
                    self.assertEqual(children[0]["tag"], "summary")

    def test_local_links_and_resource_restrictions(self):
        for path, page in self.pages.items():
            with self.subTest(page=str(path.relative_to(ROOT))):
                for node in page.nodes:
                    self.assertNotIn(node["tag"], {"script", "iframe", "object", "embed", "base"})
                    self.assertFalse(any(name.startswith("on") for name in node["attrs"]))
                    for attribute in ("href", "src", "action", "poster"):
                        if attribute not in node["attrs"]:
                            continue
                        reference = urlsplit(node["attrs"][attribute])
                        self.assertFalse(reference.scheme)
                        self.assertFalse(reference.netloc)
                        target = (path.parent / unquote(reference.path)).resolve() if reference.path else path
                        self.assertTrue(target.is_relative_to(ROOT))
                        self.assertTrue(target.is_file(), target)
                        if reference.fragment:
                            self.assertIn(target, self.pages)
                            target_ids = {item["attrs"].get("id") for item in self.pages[target].nodes}
                            self.assertIn(unquote(reference.fragment), target_ids)
                stylesheets = [node for node in page.elements("link") if node["attrs"].get("rel") == "stylesheet"]
                self.assertEqual(len(stylesheets), 1)
        css = (ROOT / "assets/site.css").read_text(encoding="utf-8")
        self.assertIsNone(re.search(r"@import\b|url\s*\(", css, re.IGNORECASE))

    def test_scenario_features_are_present(self):
        board = self.pages[ROOT / "taskboard/board.html"]
        self.assertEqual(len(board.elements("template")), 1)
        self.assertEqual(len(board.elements("svg")), 1)
        self.assertEqual(board.elements("svg")[0]["attrs"]["role"], "img")
        self.assertTrue(board.elements("desc")[0]["text"].strip())
        form = self.pages[ROOT / "taskboard/new-task.html"]
        self.assertEqual(len(form.elements("form")), 1)
        self.assertTrue(form.elements("fieldset"))
        order = (ROOT / "bookstore/order.html").read_text(encoding="utf-8")
        self.assertIn("$88.00", order)


if __name__ == "__main__":
    unittest.main()
