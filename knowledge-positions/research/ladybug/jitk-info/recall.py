"""Deterministic lookup over the source-linked engineering Q&A."""
import json, sys
from pathlib import Path
def recall(query):
    terms=query.casefold().split()
    rows=[json.loads(s) for s in Path(__file__).with_name('questions.jsonl').read_text().splitlines() if s]
    return sorted((r for r in rows if all(t in json.dumps(r).casefold() for t in terms)),key=lambda r:r['id'])
if __name__=='__main__':
    for row in recall(' '.join(sys.argv[1:])):
        print(json.dumps(row,ensure_ascii=False))
