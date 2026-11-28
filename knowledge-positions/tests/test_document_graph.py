import importlib.util
import tempfile
import unittest
from pathlib import Path

try:
    import markdown_it
    import ruamel.yaml
except ImportError:
    markdown_it = None

@unittest.skipIf(markdown_it is None, "documentation graph extras not installed")
class DocumentationGraphTest(unittest.TestCase):
    def test_native_links_and_source_preservation(self):
        script = Path(__file__).resolve().parents[1] / "tools" / "graph-docs.py"
        spec = importlib.util.spec_from_file_location("graph_docs", script)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.md").write_text("# A\n\n[B][ref]\n\n[ref]: sub/b.md#heading\n\n```md\n[Fake](c.md)\n```\n\n[External](https://example.org/c.md)\n")
            (root / "sub").mkdir()
            (root / "sub/b.md").write_text("# B\n\n[A](/a.md)\n")
            (root / "c.md").write_text("# C\n")
            (root / "index.md").write_text("# Derived\n")
            before = {p: p.read_bytes() for p in root.rglob("*.md")}
            docs, edges, warnings = mod.scan(root)
            self.assertEqual(set(docs), {"a.md", "sub/b.md", "c.md"})
            self.assertEqual(edges, [("a.md", "sub/b.md", "heading"), ("sub/b.md", "a.md", "")])
            self.assertEqual(warnings, ["a.md: unverified local anchor sub/b.md#heading"])
            self.assertTrue(mod.networkx_graph(docs, edges).is_directed())
            self.assertEqual(mod.networkx_graph(docs, edges).number_of_edges(), 2)
            self.assertEqual(mod.render(docs, edges), mod.render(*mod.scan(root)[:2]))
            self.assertEqual(before, {p: p.read_bytes() for p in root.rglob("*.md")})

    def test_okf_adoption_is_native_idempotent_and_preserves_evidence(self):
        script = Path(__file__).resolve().parents[1] / "tools" / "graph-docs.py"
        spec = importlib.util.spec_from_file_location("graph_docs", script)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "archive").mkdir()
            (root / "research").mkdir()
            originals = {
                "a.md": b"# Actual title\n\n[Other](b.md)\n",
                "b.md": b"Text only.\r\n",
                "existing.md": b"---\ntype: Original\nx-example: preserve\n---\nOriginal\n",
                "archive/old.md": b"# Preserve old bytes\n",
                "research/paper.md": b"# Preserve manuscript offsets\n",
                "index.md": b"# Existing index\n",
            }
            for name, raw in originals.items():
                (root / name).write_bytes(raw)
            self.assertEqual(mod.adopt_okf(root), ["a.md", "b.md"])
            self.assertEqual((root / "a.md").read_bytes(), originals["a.md"])
            self.assertEqual(mod.adopt_okf(root, write=True), ["a.md", "b.md"])
            self.assertEqual(mod.adopt_okf(root, write=True), [])
            for name, raw in originals.items():
                actual = (root / name).read_bytes()
                if name in ("a.md", "b.md"):
                    _, body, fm = mod.frontmatter(actual.decode("utf-8"))
                    self.assertEqual(body.encode("utf-8"), raw)
                    self.assertEqual(fm["type"], "MarkdownDocument")
                    self.assertEqual(fm.get("title"), "Actual title" if name == "a.md" else None)
                else:
                    self.assertEqual(actual, raw)
            docs, edges, warnings = mod.scan(root)
            self.assertEqual({n for n,d in docs.items() if d["okf_concept"]}, {"a.md", "b.md", "existing.md"})
            self.assertEqual(edges, [("a.md", "b.md", "")])
            self.assertFalse(warnings)
