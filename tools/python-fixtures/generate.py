#!/usr/bin/env python3
"""Write the fixtures that hold the command to the Python script's look.

The script is `ai/claude/statusline.py` of ba0918/dotfiles at commit
0fc6bb71155ff9add93fecdcec88e7d5165a1926. It is not kept here; take it out of
a dotfiles checkout and pass its path:

    git -C <dotfiles> show 0fc6bb71155ff9add93fecdcec88e7d5165a1926:ai/claude/statusline.py > /tmp/statusline.py
    python3 tools/python-fixtures/generate.py /tmp/statusline.py tests/fixtures/python/cases.json

Each case runs the script's `render(data, Probe(...))` with a fixed width, time,
branch and file counts, with colour on or off, and records its lines. The
inputs stay inside what the command must reproduce: the exclusions of
"Sameness with the Python script" in docs/spec/status-line.md are checked here
and a case that breaks one stops the run.
"""

import importlib.util
import json
import os
import sys

NOW = 1_764_000_000.25

# The input table of docs/spec/status-line.md, for the type check below.
TYPES = {
    "workspace": dict,
    "workspace.project_dir": str,
    "cwd": str,
    "worktree": dict,
    "worktree.name": str,
    "model": dict,
    "model.display_name": str,
    "effort": dict,
    "effort.level": str,
    "thinking": dict,
    "thinking.enabled": bool,
    "fast_mode": bool,
    "context_window": dict,
    "context_window.used_percentage": "number",
    "context_window.total_input_tokens": "number",
    "rate_limits": dict,
    "rate_limits.five_hour": dict,
    "rate_limits.five_hour.used_percentage": "number",
    "rate_limits.five_hour.resets_at": "number",
    "rate_limits.seven_day": dict,
    "rate_limits.seven_day.used_percentage": "number",
    "rate_limits.seven_day.resets_at": "number",
    "prompt_cache": dict,
    "prompt_cache.caching_observed": bool,
    "prompt_cache.hit_ratio": "number",
    "prompt_cache.warm": bool,
    "prompt_cache.ttl": str,
    "prompt_cache.expires_at": "number",
    "prompt_cache.recache_tokens_if_cold": "number",
    "prompt_cache.misses": "integer",
    "prompt_cache.last_miss_cause": dict,
    "prompt_cache.last_miss_cause.causes": list,
    "cost": dict,
    "cost.total_cost_usd": "number",
    "cost.total_duration_ms": "number",
    "cost.total_lines_added": "integer",
    "cost.total_lines_removed": "integer",
}


def check_types(value, prefix=""):
    """Stop on a wrongly typed or null field, a pr, or miss causes.

    null is outside the fixtures too: the script crashes on some (`"cost": null`)
    and prints `None` for others, where the command treats null as absent.
    """
    for key, item in value.items():
        path = f"{prefix}{key}"
        if path == "pr":
            raise SystemExit("a fixture input has a pr")
        kind = TYPES.get(path)
        if kind is None:
            continue
        if item is None:
            raise SystemExit(f"{path} is null")
        if kind == "number":
            ok = isinstance(item, (int, float)) and not isinstance(item, bool)
        elif kind == "integer":
            ok = isinstance(item, int) and not isinstance(item, bool)
        else:
            ok = isinstance(item, kind)
        if not ok:
            raise SystemExit(f"{path} has the wrong type")
        if path == "prompt_cache.last_miss_cause.causes" and item:
            raise SystemExit("a fixture input has miss causes")
        if isinstance(item, dict):
            check_types(item, f"{path}.")


def load_script(path):
    spec = importlib.util.spec_from_file_location("statusline", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def set_colour(colour):
    os.environ.pop("STATUSLINE_NO_COLOR", None)
    if colour:
        os.environ.pop("NO_COLOR", None)
    else:
        os.environ["NO_COLOR"] = "1"


def run_case(script, case):
    check_types(case["input"])
    set_colour(case["colour"])
    probe = script.Probe(
        width=case["width"],
        now=case["now"],
        branch=case["branch"],
        file_counts=case["file_counts"],
    )
    if case["colour"]:
        # A line cut with colour on is a change: the script dropped its colours.
        for build in (script.build_line1, script.build_line2, script.build_line3):
            line = build(case["input"], probe)
            if script.display_width(line) > case["width"]:
                raise SystemExit(f"{case['name']}: a coloured line is wider than the width")
    return script.render(case["input"], probe)


def rate(used, resets_in=None):
    out = {"used_percentage": used}
    if resets_in is not None:
        out["resets_at"] = NOW + resets_in
    return out


TYPICAL = {
    "workspace": {"project_dir": "/home/user/dotfiles"},
    "cwd": "/home/user/dotfiles/ai",
    "model": {"display_name": "Opus 5 (1M context)"},
    "effort": {"level": "high"},
    "rate_limits": {
        "five_hour": rate(5, 3000),
        "seven_day": {"used_percentage": 58, "resets_at": NOW + 296352},
    },
    "context_window": {"used_percentage": 26, "total_input_tokens": 263700},
    "prompt_cache": {
        "caching_observed": True,
        "hit_ratio": 0.99,
        "warm": True,
        "ttl": "1h",
        "expires_at": NOW + 2820,
        "misses": 0,
    },
    "cost": {
        "total_cost_usd": 6.02,
        "total_duration_ms": 960000,
        "total_lines_added": 182,
        "total_lines_removed": 47,
    },
}

COUNTS = {"add": 1, "mod": 3, "del": 2, "new": 4}


def with_(base, **changes):
    out = json.loads(json.dumps(base))
    for key, value in changes.items():
        if value is ...:
            out.pop(key, None)
        else:
            out[key] = value
    return out


def cases():
    out = []

    def add(name, data, width=200, branch="main", counts=None, colours=(True, False), now=NOW):
        for colour in colours:
            out.append({
                "name": f"{name} ({'colour' if colour else 'plain'})",
                "colour": colour,
                "width": width,
                "now": now,
                "branch": branch,
                "file_counts": counts,
                "input": data,
            })

    add("typical", TYPICAL, counts=dict(COUNTS))
    add("empty object", {}, branch=None)
    add("no root and no branch", {"model": {"display_name": "Opus"}}, branch=None)
    add("only cwd", {"cwd": "/work/project"}, branch="feature/x")
    add("empty project_dir falls to cwd", {"workspace": {"project_dir": ""}, "cwd": "/work/other"})
    add("root directory has no name", {"workspace": {"project_dir": "/"}})
    add("trailing slash removed", {"workspace": {"project_dir": "/work/repo/"}})
    add("worktree with a name", {"cwd": "/w/r", "worktree": {"name": "wt-1"}})
    add("worktree without a name", {"cwd": "/w/r", "worktree": {"path": "/w/r/.wt"}})
    add("empty worktree", {"cwd": "/w/r", "worktree": {}})
    add("file counts each kind", {"cwd": "/w/r"}, counts={"add": 0, "mod": 5, "del": 0, "new": 1})
    add("file counts all zero", {"cwd": "/w/r"}, counts={"add": 0, "mod": 0, "del": 0, "new": 0})
    add("lines added only", {"cwd": "/w/r", "cost": {"total_lines_added": 3, "total_lines_removed": 0}})
    add("lines removed only", {"cwd": "/w/r", "cost": {"total_lines_removed": 9}})

    # Budget line head
    add("model without effort", {"model": {"display_name": "Sonnet 5"}})
    add("empty effort level", {"model": {"display_name": "Sonnet 5"}, "effort": {"level": ""}})
    add("thinking off and fast", {
        "model": {"display_name": "Opus 5"}, "effort": {"level": "max"},
        "thinking": {"enabled": False}, "fast_mode": True,
    })
    add("thinking on, fast off", {
        "model": {"display_name": "Opus 5"}, "thinking": {"enabled": True}, "fast_mode": False,
    })

    # Rate meters: ties, clamps and pace
    for used in (0, 0.4, 25, 57.5, 58.5, 59.9, 60, 75, 79.9, 80, 100, 150, -5):
        add(f"5h used {used} no reset", {"rate_limits": {"five_hour": rate(used)}})
    # elapsed 50 % of the five-hour window: remaining 9000 s
    for used in (44.9, 45, 50, 55, 55.1):
        add(f"pace used {used} elapsed 50", {"rate_limits": {"five_hour": rate(used, 9000)}})
    for remaining in (18000, 17999, 16500, 13500, 4500, 0, -100, 20000):
        add(f"5h elapsed from {remaining} s left", {"rate_limits": {"five_hour": rate(30, remaining)}})
    add("seven day only", {"rate_limits": {"seven_day": {"used_percentage": 58, "resets_at": NOW + 295000}}})
    add("both windows", {"rate_limits": {"five_hour": rate(12, 600), "seven_day": rate(40, 86400 * 3)}})

    # Time to reset
    for ahead in (0, -10, 0.5, 30, 59.9, 60, 3599, 3600, 3661, 86399, 86400, 295000):
        add(f"reset {ahead} s ahead", {"rate_limits": {"five_hour": rate(10, ahead)}})

    # Context meter and token counts
    for pct in (0, 1, 2, 12.5, 26, 49.9, 50, 79.9, 80, 99, 100, 120, -3):
        add(f"context {pct}", {"context_window": {"used_percentage": pct}})
    for tokens in (0, 1, 999, 1000, 999999, 263700, 1000000, 1234567, 99950):
        add(f"tokens {tokens}", {"context_window": {"used_percentage": 10, "total_input_tokens": tokens}})

    # Cache
    add("cache not observed", {"prompt_cache": {"caching_observed": False, "hit_ratio": 0}})
    for ratio in (0, 0.19, 0.2, 0.495, 0.5, 1, 1.5):
        add(f"hit ratio {ratio}", {"prompt_cache": {"caching_observed": True, "hit_ratio": ratio, "warm": False}})
    add("cold with recache", {"prompt_cache": {"caching_observed": True, "warm": False, "recache_tokens_if_cold": 120500}})
    add("cold with zero recache", {"prompt_cache": {"caching_observed": True, "warm": False, "recache_tokens_if_cold": 0}})
    add("warm without expiry", {"prompt_cache": {"caching_observed": True, "warm": True}})
    add("warm without ttl", {"prompt_cache": {"caching_observed": True, "warm": True, "expires_at": NOW + 299}})
    add("warm with empty ttl", {"prompt_cache": {"caching_observed": True, "warm": True, "expires_at": NOW + 299, "ttl": ""}})
    add("warm expired", {"prompt_cache": {"caching_observed": True, "warm": True, "expires_at": NOW - 5, "ttl": "5m"}})
    add("misses without causes", {"prompt_cache": {
        "caching_observed": True, "hit_ratio": 0.4, "warm": False, "misses": 2,
        "last_miss_cause": {"causes": []},
    }})

    # Cost and elapsed
    for usd in (0, 0.005, 0.0099, 0.01, 0.015, 6.02, 1234.5):
        add(f"cost {usd}", {"cost": {"total_cost_usd": usd}})
    for ms in (0, 999, 59999, 60000, 3599999, 3600000, 8400000, 172800000):
        add(f"duration {ms}", {"cost": {"total_duration_ms": ms}})

    # Detail shed by width, colour on: each width keeps every line within it
    for width in (120, 100, 90, 80, 76, 72, 70, 68, 66):
        add(f"typical at width {width}", TYPICAL, width=width, counts=dict(COUNTS), colours=(True,))
    # The widths where the load line and the budget line drop their detail
    load = with_(TYPICAL, rate_limits=..., workspace={"project_dir": "/w/r"})
    load["prompt_cache"]["misses"] = 3
    budget = with_(TYPICAL, context_window=..., prompt_cache=..., cost=..., workspace={"project_dir": "/w/r"})
    for width in (63, 72, 73):
        add(f"load line at width {width}", load, width=width)
    for width in (66, 75, 76):
        add(f"budget line at width {width}", budget, width=width)

    # Truncation with colour off
    wide_names = with_(TYPICAL, workspace={"project_dir": "/w/日本語のプロジェクト名です"})
    for width in (-1, 0, 1, 2, 3, 5, 10, 20, 30, 45, 60):
        add(f"typical cut at width {width}", TYPICAL, width=width, counts=dict(COUNTS), colours=(False,))
        add(f"wide names cut at width {width}", wide_names, width=width, branch="機能/ブランチ",
            counts=dict(COUNTS), colours=(False,))

    return out


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: generate.py <statusline.py> <cases.json>")
    script = load_script(sys.argv[1])
    out = []
    for case in cases():
        case["lines"] = run_case(script, case)
        out.append(case)
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"{len(out)} cases written to {sys.argv[2]}")


if __name__ == "__main__":
    main()
