from og import *
import json, sys, datetime
def post(slug, body):
    today = datetime.date.today().isoformat()
    r = mcp("mutate", {"graph": "dev", "branch": "main", "query": 'query c($s: String, $b: String, $d: Date) { insert Comment { slug: $s, body: $b, createdAt: $d } insert CommentOnIssue { from: $s, to: "iss-r3-06-one-writer" } }', "params": {"s": slug, "b": body, "d": today}})
    print(json.dumps(r)[:400])
if __name__ == "__main__": post(sys.argv[1], sys.argv[2])
