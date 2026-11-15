import hashlib
import tempfile
import unittest
from pathlib import Path

import corpus


class CorpusTests(unittest.TestCase):
    def test_extracts_multiple_cases_and_exact_bytes(self):
        raw = (b"==================\nFirst case\n==================\n"
               b"a\x00b\r\n\n-------\n(tree)\n\n"
               b"==================\nSecond\n==================\n"
               b"\n-------\n(ERROR)\n")
        cases = corpus.parse_corpus(raw, "test/corpus/a.txt")
        self.assertEqual([c["name"] for c in cases], ["First case", "Second"])
        self.assertEqual(cases[0]["source"], b"a\x00b\r\n\n")
        self.assertEqual(cases[0]["expected_tree"], b"(tree)\n\n")
        self.assertEqual(cases[1]["source"], b"\n")
        self.assertEqual(cases[1]["result"], "not-run")

    def test_invalid_and_truncated_blocks_fail(self):
        for raw in (b"================\n", b"====\nname\nno close\n",
                    b"====\nname\n====\nsource\n", b"====\nname\n====\n---\n"):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                corpus.parse_corpus(raw, "x.txt")

    def test_empty_file_and_duplicate_identity_detection(self):
        with self.assertRaises(ValueError):
            corpus.parse_corpus(b"\n# comment\n", "empty.txt")
        case = corpus.parse_corpus(b"====\na\n====\nx\n---\n(tree)\n", "x.txt")[0]
        self.assertEqual(case["id"], "x.txt:1:a")
        self.assertEqual(case["source_sha256"], hashlib.sha256(b"x\n").hexdigest())

    def test_duplicate_names_and_truncated_tree_fail(self):
        duplicate = b"====\na\n====\nx\n---\n(tree)\n====\na\n====\ny\n---\n(tree)\n"
        self.assertEqual(len(corpus.parse_corpus(duplicate, "x.txt")), 2)
        with self.assertRaisesRegex(ValueError, "duplicate case identity"):
            corpus.check_unique_ids([{"id": "same"}, {"id": "same"}])
        with self.assertRaisesRegex(ValueError, "truncated expected tree"):
            corpus.parse_corpus(b"====\na\n====\nx\n---\n(tree\n", "x.txt")

    def test_colon_directives_are_retained_as_flags(self):
        raw = b"====\nerror case\n:error\n====\nx\n---\n(ERROR)\n"
        self.assertEqual(corpus.parse_corpus(raw, "x.txt")[0]["flags"], ["error"])

    def test_safe_paths_reject_traversal_absolute_and_symlinks(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "link").symlink_to(root, target_is_directory=True)
            for path in ("../escape", "/absolute", "a\\b", "link/out"):
                with self.subTest(path=path), self.assertRaises(ValueError):
                    corpus.safe_path(root, path)

    def test_pins_are_official_and_unique(self):
        pins = corpus.config()
        self.assertEqual(len(pins), 12)
        self.assertEqual(len({p["language"] for p in pins}), len(pins))
        self.assertTrue(all(p["repository"].startswith("https://github.com/tree-sitter/") for p in pins))

    def test_variant_routes_are_visible(self):
        self.assertEqual(corpus.route("typescript", ["language(tsx)"]), ("tsx", "ts.tsx"))
        self.assertEqual(corpus.route("typescript", ["language(typescript)"]),
                         ("typescript", "ts.typescript"))
        self.assertEqual(corpus.route("typescript", []), ("default", "ts"))
        self.assertEqual(corpus.route("php", ["language(php_only)"]),
                         ("php_only", "php.php_only"))
        self.assertEqual(corpus.route("php", []), ("default", "php"))

    def test_language_variant_suffixes_keep_original_source_bytes(self):
        cases = [
            ("php", "language(php_only)", b"<?php echo 1;\n", "php.php_only"),
            ("typescript", "language(typescript)", b"const x: number = 1;\n", "ts.typescript"),
            ("typescript", "language(tsx)", b"const x = <div />;\n", "ts.tsx"),
        ]
        for language, flag, source, suffix in cases:
            with self.subTest(language=language, flag=flag):
                case = corpus.parse_corpus(
                    b"====\ncase [" + flag.encode() + b"]\n====\n" + source
                    + b"---\n(tree)\n", "test/corpus/example.txt")[0]
                case["language"] = language
                path = corpus.input_path(language, case)
                self.assertTrue(path.endswith("." + suffix))
                self.assertEqual(case["source"], source)
                self.assertEqual(case["source_sha256"], hashlib.sha256(source).hexdigest())

    def test_language_variant_flags_cannot_conflict(self):
        with self.assertRaisesRegex(ValueError, "conflicting language variants"):
            corpus.route("typescript", ["language(tsx)", "language(typescript)"])

    def test_unknown_language_variant_flags_are_rejected(self):
        for language, flag in (("php", "language(mixed)"),
                               ("typescript", "language(flow)"),
                               ("typescript", "language(tsx"),
                               ("python", "language(unknown)")):
            with self.subTest(language=language, flag=flag):
                with self.assertRaisesRegex(ValueError, "unsupported language variants"):
                    corpus.route(language, [flag])

    def test_non_language_flags_are_preserved(self):
        raw = b"====\njsx case [language(tsx)]\n:extra\n====\nx\n---\n(tree)\n"
        case = corpus.parse_corpus(raw, "x.txt")[0]
        self.assertEqual(case["flags"], ["extra", "language(tsx)"])
        self.assertEqual(corpus.route("typescript", case["flags"]), ("tsx", "ts.tsx"))

    def test_manifest_entries_are_relative_to_language_input_root(self):
        entry = "abc123.sh"
        self.assertEqual(corpus.manifest_entry("bash", "artifacts/parity-corpus-inputs/bash/" + entry), entry)
        with self.assertRaises(ValueError):
            corpus.manifest_entry("bash", "artifacts/parity-corpus-inputs/python/" + entry)

    def test_discovers_nested_and_extensionless_corpus_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            expected = root / "test" / "corpus" / "nested" / "without-extension"
            expected.parent.mkdir(parents=True)
            expected.write_bytes(b"corpus")
            (root / "test" / "corpus" / "case.txt").write_bytes(b"corpus")
            (root / "test" / "fixtures" / "unrelated.txt").parent.mkdir(parents=True)
            (root / "test" / "fixtures" / "unrelated.txt").write_bytes(b"not corpus")
            self.assertEqual(corpus.corpus_files(root), [root / "test" / "corpus" / "case.txt", expected])


if __name__ == "__main__":
    unittest.main()
