#!/usr/bin/env python3
"""Scan native Markdown into a navigable knowledge graph; no LLM or record copies."""
from __future__ import annotations

import argparse
import hashlib
import json
import re
from pathlib import Path
from urllib.parse import quote, unquote, urlsplit

from markdown_it import MarkdownIt
from ruamel.yaml import YAML
import networkx as nx

ROOT = Path(__file__).resolve().parents[1]
INDEX = "index.md"
PARSER = MarkdownIt("commonmark", {"html": True}).enable("table")
OKF_VERSION = "0.3"
BUNDLE_FRONTMATTER = b'---\nokf_version: "0.3"\ntitle: "Knowledge Positions documentation"\n---\n\n'
RESERVED = {"index.md", "log.md"}


def frontmatter(text):
    """Return original frontmatter, decoded body and parsed mapping; never rewrite existing keys."""
    if not text.startswith(("---\n", "---\r\n")):
        return "", text, None
    lines = text.splitlines(keepends=True)
    end = next((i for i, line in enumerate(lines[1:], 1)
                if line.rstrip("\r\n") == "---"), None)
    if end is None:
        raise ValueError("unclosed frontmatter")
    fm = YAML(typ="safe").load("".join(lines[1:end]))
    if not isinstance(fm, dict):
        raise ValueError("frontmatter is not a mapping")
    return "".join(lines[:end+1]), "".join(lines[end+1:]), fm


def observed_heading(body):
    tokens = PARSER.parse(body)
    for i, tok in enumerate(tokens[:-1]):
        if tok.type == "heading_open":
            return tokens[i+1].content.strip()
    return None


def eligible_for_okf(rel):
    """Preserve locked manuscript, archived/packaged skills and alpha source/output fixtures."""
    return (rel.name not in RESERVED and
            not any(p.startswith(".") for p in rel.parts) and
            not {"archive", "skills"}.intersection(rel.parts) and
            rel.as_posix() != "research/paper.md" and
            not rel.as_posix().startswith(("research/alpha/fixture/", "research/alpha/example/")))


def adopt_okf(root, *, write=False):
    """Prepend minimal observed-native type/title metadata only to active Markdown lacking frontmatter."""
    pending = []
    for path in sorted(root.rglob("*.md")):
        if path.is_symlink() or not eligible_for_okf(path.relative_to(root)):
            continue
        raw = path.read_bytes()
        body = raw.decode("utf-8")
        # Preserve any existing frontmatter, even malformed; report through scan().
        if body.startswith(("---\n", "---\r\n")):
            continue
        heading = observed_heading(body)
        # OKF permits a producer-chosen generic type. A title is copied only if the source has one.
        lines = ["---", "type: MarkdownDocument"]
        if heading:
            lines.append("title: " + json.dumps(heading, ensure_ascii=False))
        lines += ["---"]
        prefix = ("\n".join(lines) + "\n").encode("utf-8")
        pending.append((path, prefix + raw))
    if write:
        for path, content in pending:
            path.write_bytes(content)
    return [path.relative_to(root).as_posix() for path, _ in pending]


def heading_anchors(headings):
    """Observed GitHub-style heading targets, including repeated headings."""
    result = set()
    for heading in headings:
        slug = re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")
        target, count = slug, 0
        while target in result:
            count += 1
            target = f"{slug}-{count}"
        result.add(target)
    return result


def networkx_graph(docs, edges):
    graph = nx.DiGraph()
    graph.add_nodes_from(docs)
    graph.add_edges_from((s, t) for s, t, _ in edges)
    return graph

def scan(root):
    """Return source document locations and observed directed hyperlinks."""
    root = root.resolve()
    docs, edges, warnings = {}, set(), []
    for path in sorted(root.rglob("*.md")):
        rel = path.relative_to(root)
        if path.is_symlink() or any(p.startswith(".") for p in rel.parts) or rel.as_posix() == INDEX:
            continue
        name = rel.as_posix()
        raw = path.read_bytes()
        body = raw.decode("utf-8")
        fm = None
        try:
            _, body, fm = frontmatter(body)
        except Exception as exc:
            warnings.append(f"{name}: invalid existing YAML ({type(exc).__name__})")
            # Keep malformed historical frontmatter byte-identical; parse its Markdown body if bounded.
            if body.startswith(("---\n", "---\r\n")):
                lines = body.splitlines(keepends=True)
                end = next((i for i, line in enumerate(lines[1:], 1)
                            if line.rstrip("\r\n") == "---"), None)
                if end is not None:
                    body = "".join(lines[end+1:])
        tokens = PARSER.parse(body)
        headings, links = [], []
        for i, tok in enumerate(tokens):
            if tok.type == "heading_open" and i+1 < len(tokens):
                headings.append(tokens[i+1].content.strip())
            if tok.type == "inline":
                for child in tok.children or []:
                    if child.type == "link_open":
                        links.append(child.attrGet("href"))
        concept = bool(fm and isinstance(fm.get("type"), str) and fm["type"].strip() and path.name not in RESERVED)
        docs[name] = {"title": (fm or {}).get("title") or (headings[0] if headings else path.stem),
                      "okf_concept": concept,
                      "okf_type": (fm or {}).get("type") if concept else None,
                      "sha256": hashlib.sha256(raw).hexdigest(),
                      "headings": headings, "links": links}
    for source, doc in docs.items():
        for link in doc["links"]:
            if not link:
                continue
            uri = urlsplit(link)
            if uri.scheme or uri.netloc:
                continue
            target_path = unquote(uri.path)
            base = root if target_path.startswith("/") else (root / source).parent
            target = (base / target_path.lstrip("/")).resolve() if target_path else root / source
            try:
                name = target.relative_to(root).as_posix()
            except ValueError:
                continue
            if name in docs and uri.fragment and unquote(uri.fragment) not in heading_anchors(docs[name]["headings"]):
                # Explicit HTML IDs are legitimate alternate anchors; inspect native HTML.
                raw_target = (root / name).read_text(encoding="utf-8")
                if not re.search(r'\b(?:id|name)=[\'"]' + re.escape(unquote(uri.fragment)) + r'[\'"]', raw_target):
                    warnings.append(f"{source}: unverified local anchor {link}")
            if name in docs and name != source:
                edges.add((source, name, uri.fragment))
            elif name != INDEX and not target.exists():
                warnings.append(f"{source}: unresolved local link {link}")
    return docs, sorted(edges), warnings

def render(docs, edges):
    """One generated wiki-style directory; original files remain the entities."""
    incoming = {name: set() for name in docs}
    outgoing = {name: set() for name in docs}
    for source, target, _ in edges:
        incoming[target].add(source)
        outgoing[source].add(target)
    def link(name):
        title = docs[name]["title"].replace("[", r"\[").replace("]", r"\]").replace("|", r"\|")
        return f"[{title}]({quote(name, safe='/')})"
    lines = ["# Knowledge Positions — documentation knowledge graph", "",
             "This is the generated navigation view of the source documents, not a separate knowledge record store.",
             "Each document is its own entity; Markdown links are observed directed relationships. Folder membership is structural, not semantic.",
             "Open the existing [human guide](README.md) or [SDF assembly guide](SDF/README.md).",
             "The active documents have native OKF concept headers; historical and locked sources remain unchanged. This navigation view includes ordinary Markdown files as well as concepts. It is not a claim of whole-bundle or UKC conformance.",
             "", f"**{len(docs)} source documents · {len(set((s,t) for s,t,_ in edges))} directed document links · {sum(d['okf_concept'] for d in docs.values())} OKF concepts**",
             "", "## Browse by area", ""]
    node_ids = {name: f"node-{i:03d}" for i, name in enumerate(docs, 1)}
    groups = {}
    for name in docs:
        group = name.rsplit("/", 1)[0] if "/" in name else "Overview"
        groups.setdefault(group, []).append(name)
    for group in sorted(groups, key=lambda g: (g != "Overview", g.lower())):
        lines.extend([f"### {group}", ""])
        for name in groups[group]:
            lines.append(f"* {link(name)} — [{len(outgoing[name])} outgoing / {len(incoming[name])} incoming](#{node_ids[name]})")
        lines.append("")
    lines.extend(["## Relationship browser", "",
                  "These are native links, not inferred semantic relationships. A backlink is a reverse view of an observed link, not a new source assertion.", ""])
    for name in docs:
        lines.extend([f"### {node_ids[name]}", "", f"**{link(name)}**", "",
                      "- Links to: " + (", ".join(link(n) for n in sorted(outgoing[name])) or "—"),
                      "- Linked from: " + (", ".join(link(n) for n in sorted(incoming[name])) or "—"), ""])
    return "\n".join(lines).rstrip() + "\n"

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="update generated index.md; concept headers require --adopt-okf separately")
    parser.add_argument("--adopt-okf", action="store_true", help="prepend minimal native OKF concept headers to eligible active source files; dry run unless --write")
    parser.add_argument("--graph-json", type=Path, help="optional derived graph for another tool (not an authoritative store)")
    args = parser.parse_args()
    adoption = adopt_okf(ROOT, write=args.write) if args.adopt_okf else []
    docs, edges, warnings = scan(ROOT)
    graph = networkx_graph(docs, edges)
    concepts = [n for n, doc in docs.items() if doc["okf_concept"]]
    concept_graph = graph.subgraph(concepts)
    index = ROOT / INDEX
    # Preserve existing index frontmatter verbatim as required by OKF section 8.1.
    existing = index.read_bytes() if index.exists() else b""
    try:
        fm_raw, _, fm = frontmatter(existing.decode("utf-8"))
    except Exception as exc:
        parser.error(f"invalid existing root index frontmatter: {exc}")
    if fm_raw:
        header = fm_raw.encode("utf-8") + b"\n"
    else:
        header = BUNDLE_FRONTMATTER
    content = header + render(docs, edges).encode("utf-8")
    changed = not index.exists() or index.read_bytes() != content
    if args.write and changed:
        index.write_bytes(content)
    if args.graph_json:
        # Never write over an authoritative source.
        destination = args.graph_json.resolve()
        if destination == ROOT or ROOT in destination.parents:
            parser.error("--graph-json must be outside the source documentation area")
        destination.write_text(json.dumps({"documents": docs, "relationships": [
            {"source": s, "target": t, "fragment": f, "type": "observed-link"} for s,t,f in edges],
            "warnings": warnings}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"documents": len(docs), "directed_document_links": len(set((s,t) for s,t,_ in edges)),
                      "distinct_link_targets_including_fragments": len(edges),
                      "index_changed": changed, "okf_headers_pending_or_written": len(adoption),
                      "native_graph_weak_components": nx.number_weakly_connected_components(graph),
                      "native_graph_isolates": len(list(nx.isolates(graph))),
                      "reachable_from_readme": len(nx.descendants(graph, "README.md")) + 1 if "README.md" in graph else 0,
                      "reachable_from_sdf_guide": len(nx.descendants(graph, "SDF/README.md")) + 1 if "SDF/README.md" in graph else 0,
                      "okf_concepts": len(concepts), "okf_native_link_edges": concept_graph.number_of_edges(),
                      "existing_source_warnings": warnings}, indent=2))
    return int(bool(changed or adoption) and not args.write)

if __name__ == "__main__":
    raise SystemExit(main())
