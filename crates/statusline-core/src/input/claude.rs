use std::borrow::Cow;

use serde_json::{Map, Value};

use super::{BudgetEntry, Cache, Cost, Input, ModMarkers, RateWindow, Reader, Worktree};

pub(super) fn read(mut reader: Reader, root: &Map<String, Value>) -> Input {
    let root = Some(root);
    let workspace = reader.object(root, "workspace");
    let project_dir = reader.string(workspace, "workspace.project_dir");
    let cwd = reader.string(root, "cwd");
    let worktree_obj = reader.object(root, "worktree");
    let worktree_name = reader.string(worktree_obj, "worktree.name");
    let worktree = worktree_obj.filter(|w| !w.is_empty()).map(|_| Worktree {
        name: worktree_name,
    });
    let model_obj = reader.object(root, "model");
    let model = reader.string(model_obj, "model.display_name");
    let effort_obj = reader.object(root, "effort");
    let effort = reader.string(effort_obj, "effort.level");
    let thinking_obj = reader.object(root, "thinking");
    let thinking = reader.boolean(thinking_obj, "thinking.enabled");
    let fast_mode = reader.boolean(root, "fast_mode");
    let context = reader.object(root, "context_window");
    let context_used = reader.number(context, "context_window.used_percentage");
    let context_tokens = reader.number(context, "context_window.total_input_tokens");
    let rate_limits = reader.object(root, "rate_limits");
    let five = reader.object(rate_limits, "rate_limits.five_hour");
    let five_hour = RateWindow {
        used: reader.number(five, "rate_limits.five_hour.used_percentage"),
        resets_at: reader.number(five, "rate_limits.five_hour.resets_at"),
    };
    let seven = reader.object(rate_limits, "rate_limits.seven_day");
    let seven_day = RateWindow {
        used: reader.number(seven, "rate_limits.seven_day.used_percentage"),
        resets_at: reader.number(seven, "rate_limits.seven_day.resets_at"),
    };
    let budget = [("5h", 18_000.0, five_hour), ("7d", 604_800.0, seven_day)]
        .into_iter()
        .filter(|(_, _, rate)| rate.used.is_some() || rate.resets_at.is_some())
        .map(|(label, duration_seconds, rate)| BudgetEntry::Window {
            label: Cow::Borrowed(label),
            duration_seconds,
            rate,
        })
        .collect();
    let pc = reader.object(root, "prompt_cache");
    let cache = Cache {
        caching_observed: reader.boolean(pc, "prompt_cache.caching_observed"),
        hit_ratio: reader.number(pc, "prompt_cache.hit_ratio"),
        warm: reader.boolean(pc, "prompt_cache.warm"),
        ttl: reader.string(pc, "prompt_cache.ttl"),
        expires_at: reader.number(pc, "prompt_cache.expires_at"),
        recache_tokens: reader.number(pc, "prompt_cache.recache_tokens_if_cold"),
        misses: reader.integer(pc, "prompt_cache.misses"),
        causes: {
            let cause = reader.object(pc, "prompt_cache.last_miss_cause");
            reader.strings(cause, "prompt_cache.last_miss_cause.causes")
        },
    };
    let cost_obj = reader.object(root, "cost");
    let cost = reader
        .number(cost_obj, "cost.total_cost_usd")
        .map(Cost::ReportedUsd);
    let duration_ms = reader.number(cost_obj, "cost.total_duration_ms");
    let lines_added = reader.integer(cost_obj, "cost.total_lines_added");
    let lines_removed = reader.integer(cost_obj, "cost.total_lines_removed");
    let pr = reader.object(root, "pr");
    let pr_number = reader.integer(pr, "pr.number");
    let pr_review_state = reader.string(pr, "pr.review_state");
    Input {
        project_dir,
        cwd,
        worktree,
        model,
        effort,
        thinking,
        fast_mode,
        context_used,
        context_tokens,
        budget,
        cache,
        cost,
        duration_ms,
        lines_added,
        lines_removed,
        pr_number,
        pr_review_state,
        mod_markers: ModMarkers::ClaudeMods,
        terminal_columns: None,
        wrong: reader.wrong,
    }
}
