#!/usr/bin/env python3
"""The official CLI's command names for every operation of an OpenAPI spec.

A port of `planCommandNames` (`src/contracts/naming.ts` of
https://github.com/langfuse/langfuse-cli) and of the operation order of its
`src/contracts/compiler.ts`, for operations that are newer than the official
CLI's newest contract. It checks `tests/fixtures/commands.json` against the
spec and prints the fixture entries of the operations the fixture lacks:

    python3 scripts/official_names.py                # ../api/openapi.yml
    python3 scripts/official_names.py --write        # also add them to the fixture

Needs PyYAML. Exit code 1 when a fixture entry differs from the computed name.
The official compiler also applies per-version `commandOverrides`
(`src/contracts/overrides.json`, empty when this was written): check them when
a name looks wrong.
"""
import argparse
import json
import re
import sys
from pathlib import Path

import yaml

HTTP_METHODS = ["get", "post", "put", "patch", "delete", "options", "head", "trace"]
API_VERSION = re.compile(r"^v\d+$", re.I)

def kebab(s):
    s = s.strip()
    s = re.sub(r"([a-z0-9])([A-Z])", r"\1-\2", s)
    s = re.sub(r"[\s_.:/]+", "-", s)
    s = re.sub(r"[^a-zA-Z0-9-]", "-", s)
    s = re.sub(r"-+", "-", s)
    s = re.sub(r"^-|-$", "", s)
    return s.lower()

def singularize(s):
    if s.endswith("ies"): return s[:-3] + "y"
    if re.search(r"(ches|shes|xes|zes)$", s): return s[:-2]
    if s.endswith("s") and not s.endswith("ss"): return s[:-1]
    return s

def is_param(seg): return bool(seg) and seg.startswith("{") and seg.endswith("}")

def route_name(path):
    all_ = [p for p in path.split("/") if p]
    pi = len(all_) - 1 - all_[::-1].index("public") if "public" in all_ else -1
    segs = all_[pi + 1:] if pi != -1 else all_
    version = None
    if segs and API_VERSION.match(segs[0]): version = segs.pop(0).lower()
    while segs and is_param(segs[0]): segs.pop(0)
    if not segs: return {"resource": "api", "version": version, "tail": []}
    resource = kebab(segs.pop(0))
    if resource == "unstable" and segs and not is_param(segs[0]):
        resource = f"{resource}-{kebab(segs.pop(0))}"
    if resource == "otel" and segs and API_VERSION.match(segs[0]):
        v = segs.pop(0).lower()
        version = version or v
    return {"resource": resource, "version": version, "tail": segs}

def op_suffix(op_id=""):
    split_at = max(op_id.rfind("__"), op_id.rfind("_"), op_id.rfind("."))
    suffix = op_id if split_at == -1 else op_id[split_at + 1:]
    return re.sub(r"-v\d+$", "", kebab(suffix), flags=re.I)

def rest_action(method, route, suffix):
    tail = [s for s in route["tail"] if not API_VERSION.match(s)]
    static = [s for s in tail if not is_param(s)]
    subject = kebab(static[-1] if static else "")
    ss = singularize(subject)
    item = bool(tail) and is_param(tail[-1])
    if not static:
        if method == "GET":
            if item: return "get"
            if suffix in ("health", "metrics"): return "get"
            return "list"
        if method == "POST": return "create"
        if method in ("PUT", "PATCH"): return "update"
        if method == "DELETE": return "delete" if item else "delete-many"
        return kebab(method)
    if method == "GET":
        if item: return f"get-{ss}"
        suffix_subject = suffix.split("-")[-1]
        explicit_singleton = suffix.startswith("get-") and not suffix_subject.endswith("s")
        return f"{'get' if explicit_singleton else 'list'}-{subject}"
    if method == "POST":
        return f"{'add' if suffix.startswith('add-') else 'create'}-{ss}"
    if method in ("PUT", "PATCH"):
        return f"{'upsert' if suffix.startswith('upsert-') else 'update'}-{ss}"
    if method == "DELETE": return f"delete-{ss}"
    return f"{kebab(method)}-{ss}"

def infer_action(op, route):
    suffix = op_suffix(op["operationId"])
    if suffix in ("batch", "submit", "upsert"): return suffix
    if suffix == "delete-multiple": return "delete-many"
    if suffix.startswith("add-") or suffix.startswith("export-"): return suffix
    if suffix.startswith("get-") and op["method"] != "GET": return suffix
    if suffix.endswith("-status"): return suffix
    return rest_action(op["method"], route, suffix)

def version_rank(v): return int(v[1:]) if v else 0

def tag_resources(op):
    return [t for t in (kebab(t) for t in op["tags"]) if t and t not in ("default", "defaults", "api")]

def plan(inputs):
    planned = []
    for i, op in enumerate(inputs):
        route = route_name(op["path"])
        base = infer_action(op, route)
        if op.get("deprecated"):
            resource = f"{route['resource']}-{route['version']}" if route["version"] else f"legacy-{route['resource']}"
        else:
            resource = route["resource"]
        planned.append(dict(op=op, route=route, base=base, resource=resource, action=base, aliases=[], index=i))
    groups = {}
    for p in planned:
        if p["op"].get("deprecated"): continue
        groups.setdefault((p["route"]["resource"], p["base"]), []).append(p)
    for g in groups.values():
        g.sort(key=lambda p: (-version_rank(p["route"]["version"]), p["index"]))
        for loser in g[1:]:
            if loser["route"]["version"]:
                loser["resource"] = f"{loser['route']['resource']}-{loser['route']['version']}"
    used = set()
    for p in planned:
        key = (p["resource"], p["action"])
        if key in used:
            suffix = op_suffix(p["op"]["operationId"]) or kebab(p["op"]["method"])
            cand = f"{p['action']}-{p['index'] + 1}" if suffix == p["action"] else suffix
            n = 2
            while (p["resource"], cand) in used:
                cand = f"{suffix}-{n}"; n += 1
            p["action"] = cand
            key = (p["resource"], p["action"])
        used.add(key)
    claimed = set()
    for p in planned:
        cands = []
        if p["resource"] != p["route"]["resource"]:
            cands.append((p["route"]["resource"], p["base"]))
        if p["route"]["version"]:
            cands.append((f"{p['route']['resource']}-{p['route']['version']}", p["base"]))
        for r in tag_resources(p["op"]):
            cands.append((r, p["base"]))
        for a in cands:
            if a == (p["resource"], p["action"]) or a in used or a in claimed: continue
            claimed.add(a); p["aliases"].append(a)
    return planned

# Approximation of ICU root-locale String.prototype.localeCompare: punctuation
# (non-ignorable, ICU order) < digits < letters, letters compared case-insensitively
# first, lowercase before uppercase as the tie-break.
PUNCT = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$"
def primary(ch):
    if ch in PUNCT: return (1, PUNCT.index(ch))
    if ch.isdigit(): return (2, ord(ch))
    if ch.isalpha(): return (3, ord(ch.lower()))
    return (0, ord(ch))
def locale_key(s):
    return ([primary(c) for c in s], [0 if c.islower() else 1 for c in s])

def operations(spec_path):
    doc = yaml.safe_load(open(spec_path))
    ops = []
    for path, item in doc["paths"].items():
        for m in HTTP_METHODS:
            if m not in item: continue
            o = item[m]
            ops.append(dict(operationId=str(o.get("operationId") or f"{m.upper()}:{path}"),
                            method=m.upper(), path=path, deprecated=o.get("deprecated") is True,
                            tags=[str(t) for t in o.get("tags") or []]))
    ops.sort(key=lambda o: (locale_key(o["path"]), locale_key(o["method"])))
    return ops


def main():
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--spec", type=Path, default=root.parent / "api" / "openapi.yml")
    parser.add_argument("--fixture", type=Path, default=root / "tests" / "fixtures" / "commands.json")
    parser.add_argument("--write", action="store_true", help="add the missing entries to the fixture")
    args = parser.parse_args()

    computed = []
    for p in plan(operations(args.spec)):
        entry = {"operationId": p["op"]["operationId"], "key": f"{p['op']['method']} {p['op']['path']}",
                 "resource": p["resource"], "action": p["action"]}
        if p["aliases"]:
            entry["aliases"] = [{"resource": r, "action": a} for r, a in p["aliases"]]
        computed.append(entry)

    fixture = json.loads(args.fixture.read_text())
    known = {e["operationId"]: e for e in fixture}
    norm = lambda e: (e["key"], e["resource"], e["action"],
                      sorted((a["resource"], a["action"]) for a in e.get("aliases") or []))
    status = 0
    for entry in computed:
        old = known.get(entry["operationId"])
        if old is not None and norm(old) != norm(entry):
            print(f"differs: {entry['operationId']}: fixture {norm(old)}, computed {norm(entry)}", file=sys.stderr)
            status = 1
    missing = [e for e in computed if e["operationId"] not in known]
    gone = sorted(set(known) - {e["operationId"] for e in computed})
    for operation_id in gone:
        print(f"not in the spec: {operation_id}", file=sys.stderr)
    print(json.dumps(missing, indent=2))
    print(f"{len(computed)} operations in the spec, {len(fixture)} in the fixture, {len(missing)} missing",
          file=sys.stderr)
    if args.write and missing and status == 0:
        fixture = sorted(fixture + missing, key=lambda e: e["operationId"])
        args.fixture.write_text(json.dumps(fixture, indent=2, ensure_ascii=False) + "\n")
        print(f"added {len(missing)} entries to {args.fixture}", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main())
