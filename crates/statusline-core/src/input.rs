//! Session state, read field by field with its type checked.

mod agy;

use serde_json::{Map, Number, Value};

use crate::format;
pub(crate) use agy::{Quota, Remaining};

/// The program providing the session state on standard input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Provider {
    Claude,
    Agy,
}

impl Provider {
    /// Reads this provider's input; anything but a JSON object is [`NoData`].
    pub fn parse(self, bytes: &[u8]) -> Result<Input, NoData> {
        let root: Value = serde_json::from_slice(bytes).map_err(|_| NoData)?;
        let root = root.as_object().ok_or(NoData)?;
        let reader = Reader::default();
        Ok(match self {
            Self::Claude => reader.read_claude(root),
            Self::Agy => agy::read(reader, root),
        })
    }
}

/// The input was not a JSON object: empty, not JSON, or another kind of value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoData;

impl std::fmt::Display for NoData {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the input is not a JSON object")
    }
}

impl std::error::Error for NoData {}

/// A number printed as an integer, truncated toward zero.
#[derive(Debug, Clone, PartialEq)]
pub struct Integer {
    text: String,
    zero: bool,
}

impl Integer {
    fn from_number(n: &Number) -> Self {
        if let Some(i) = n.as_i64() {
            return Self {
                text: i.to_string(),
                zero: i == 0,
            };
        }
        if let Some(u) = n.as_u64() {
            return Self {
                text: u.to_string(),
                zero: u == 0,
            };
        }
        let f = n.as_f64().unwrap_or(0.0);
        Self {
            text: format::integer(f),
            zero: f == 0.0,
        }
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.zero
    }
}

/// `worktree`, present and not empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Worktree {
    pub(crate) name: Option<String>,
}

/// One rate-limit window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RateWindow {
    pub(crate) used: Option<f64>,
    pub(crate) resets_at: Option<f64>,
}

/// `prompt_cache`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cache {
    pub(crate) caching_observed: Option<bool>,
    pub(crate) hit_ratio: Option<f64>,
    pub(crate) warm: Option<bool>,
    pub(crate) ttl: Option<String>,
    pub(crate) expires_at: Option<f64>,
    pub(crate) recache_tokens: Option<f64>,
    pub(crate) misses: Option<Integer>,
    pub(crate) causes: Option<Vec<String>>,
}

/// Every field the status line reads; an absent or wrongly typed one is `None`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub(crate) project_dir: Option<String>,
    pub(crate) cwd: Option<String>,
    pub(crate) worktree: Option<Worktree>,
    pub(crate) model: Option<String>,
    pub(crate) effort: Option<String>,
    pub(crate) thinking: Option<bool>,
    pub(crate) fast_mode: Option<bool>,
    pub(crate) context_used: Option<f64>,
    pub(crate) context_tokens: Option<f64>,
    pub(crate) five_hour: RateWindow,
    pub(crate) seven_day: RateWindow,
    pub(crate) cache: Cache,
    pub(crate) cost_usd: Option<f64>,
    pub(crate) duration_ms: Option<f64>,
    pub(crate) lines_added: Option<Integer>,
    pub(crate) lines_removed: Option<Integer>,
    pub(crate) pr_number: Option<Integer>,
    pub(crate) pr_review_state: Option<String>,
    /// The paths of the fields that had the wrong type, in the order of the input table.
    pub(crate) wrong: Vec<String>,
    pub(crate) agy: Option<agy::Details>,
}

impl Input {
    /// `workspace.project_dir` when not empty, else `cwd` when not empty.
    pub fn project_root(&self) -> Option<&str> {
        [&self.project_dir, &self.cwd]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .find(|s| !s.is_empty())
    }

    /// The terminal width reported by the host, before the one-column margin.
    pub fn terminal_columns(&self) -> Option<i64> {
        self.agy.as_ref()?.terminal_columns
    }
}

/// Reads Claude Code input; anything but a JSON object is [`NoData`].
pub fn parse(bytes: &[u8]) -> Result<Input, NoData> {
    Provider::Claude.parse(bytes)
}

/// Reads fields in the order of the input table, so the wrong paths come out in it.
#[derive(Default)]
struct Reader {
    wrong: Vec<String>,
}

impl Reader {
    fn read_claude(mut self, root: &Map<String, Value>) -> Input {
        let root = Some(root);
        let workspace = self.object(root, "workspace");
        let project_dir = self.string(workspace, "workspace.project_dir");
        let cwd = self.string(root, "cwd");
        let worktree_obj = self.object(root, "worktree");
        let worktree_name = self.string(worktree_obj, "worktree.name");
        let worktree = worktree_obj.filter(|w| !w.is_empty()).map(|_| Worktree {
            name: worktree_name,
        });
        let model_obj = self.object(root, "model");
        let model = self.string(model_obj, "model.display_name");
        let effort_obj = self.object(root, "effort");
        let effort = self.string(effort_obj, "effort.level");
        let thinking_obj = self.object(root, "thinking");
        let thinking = self.boolean(thinking_obj, "thinking.enabled");
        let fast_mode = self.boolean(root, "fast_mode");
        let context = self.object(root, "context_window");
        let context_used = self.number(context, "context_window.used_percentage");
        let context_tokens = self.number(context, "context_window.total_input_tokens");
        let rate_limits = self.object(root, "rate_limits");
        let five = self.object(rate_limits, "rate_limits.five_hour");
        let five_hour = RateWindow {
            used: self.number(five, "rate_limits.five_hour.used_percentage"),
            resets_at: self.number(five, "rate_limits.five_hour.resets_at"),
        };
        let seven = self.object(rate_limits, "rate_limits.seven_day");
        let seven_day = RateWindow {
            used: self.number(seven, "rate_limits.seven_day.used_percentage"),
            resets_at: self.number(seven, "rate_limits.seven_day.resets_at"),
        };
        let pc = self.object(root, "prompt_cache");
        let cache = Cache {
            caching_observed: self.boolean(pc, "prompt_cache.caching_observed"),
            hit_ratio: self.number(pc, "prompt_cache.hit_ratio"),
            warm: self.boolean(pc, "prompt_cache.warm"),
            ttl: self.string(pc, "prompt_cache.ttl"),
            expires_at: self.number(pc, "prompt_cache.expires_at"),
            recache_tokens: self.number(pc, "prompt_cache.recache_tokens_if_cold"),
            misses: self.integer(pc, "prompt_cache.misses"),
            causes: {
                let cause = self.object(pc, "prompt_cache.last_miss_cause");
                self.strings(cause, "prompt_cache.last_miss_cause.causes")
            },
        };
        let cost = self.object(root, "cost");
        let cost_usd = self.number(cost, "cost.total_cost_usd");
        let duration_ms = self.number(cost, "cost.total_duration_ms");
        let lines_added = self.integer(cost, "cost.total_lines_added");
        let lines_removed = self.integer(cost, "cost.total_lines_removed");
        let pr = self.object(root, "pr");
        let pr_number = self.integer(pr, "pr.number");
        let pr_review_state = self.string(pr, "pr.review_state");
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
            five_hour,
            seven_day,
            cache,
            cost_usd,
            duration_ms,
            lines_added,
            lines_removed,
            pr_number,
            pr_review_state,
            wrong: self.wrong,
            agy: None,
        }
    }

    /// The value at `path` under `parent` when present, not null, and of the kind
    /// `accept` takes; a value of another kind is reported.
    fn field<'a, T>(
        &mut self,
        parent: Option<&'a Map<String, Value>>,
        path: &'static str,
        accept: impl FnOnce(&'a Value) -> Option<T>,
    ) -> Option<T> {
        let key = path.rsplit('.').next().unwrap_or(path);
        let value = parent?.get(key).filter(|v| !v.is_null())?;
        let taken = accept(value);
        if taken.is_none() {
            self.wrong.push(path.to_owned());
        }
        taken
    }

    fn object<'a>(
        &mut self,
        parent: Option<&'a Map<String, Value>>,
        path: &'static str,
    ) -> Option<&'a Map<String, Value>> {
        self.field(parent, path, Value::as_object)
    }

    fn string(
        &mut self,
        parent: Option<&Map<String, Value>>,
        path: &'static str,
    ) -> Option<String> {
        self.field(parent, path, |v| v.as_str().map(str::to_owned))
    }

    fn number(&mut self, parent: Option<&Map<String, Value>>, path: &'static str) -> Option<f64> {
        self.field(parent, path, |v| v.as_number().and_then(Number::as_f64))
    }

    fn integer(
        &mut self,
        parent: Option<&Map<String, Value>>,
        path: &'static str,
    ) -> Option<Integer> {
        self.field(parent, path, |v| v.as_number().map(Integer::from_number))
    }

    fn boolean(&mut self, parent: Option<&Map<String, Value>>, path: &'static str) -> Option<bool> {
        self.field(parent, path, Value::as_bool)
    }

    fn strings(
        &mut self,
        parent: Option<&Map<String, Value>>,
        path: &'static str,
    ) -> Option<Vec<String>> {
        self.field(parent, path, |v| {
            v.as_array()?
                .iter()
                .map(|e| e.as_str().map(str::to_owned))
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(s: &str) -> Input {
        parse(s.as_bytes()).expect("the input is a JSON object")
    }

    #[test]
    fn input_that_is_not_a_json_object_is_no_data() {
        assert_eq!(parse(b"garbage"), Err(NoData));
        assert_eq!(parse(b""), Err(NoData));
        assert_eq!(parse(b"[1]"), Err(NoData));
        assert_eq!(parse(b"\xff\xfe"), Err(NoData));
    }

    #[test]
    fn null_is_absent_and_not_reported() {
        let input = parse_str(r#"{"cost": null}"#);
        assert_eq!(input.cost_usd, None);
        assert!(input.wrong.is_empty());
    }

    #[test]
    fn a_field_of_the_wrong_type_is_absent_and_reported() {
        let input = parse_str(r#"{"cost": {"total_cost_usd": "6"}}"#);
        assert_eq!(input.cost_usd, None);
        assert_eq!(input.wrong, ["cost.total_cost_usd"]);
    }

    #[test]
    fn an_object_of_the_wrong_type_reports_the_object() {
        let input = parse_str(r#"{"cost": "x"}"#);
        assert_eq!(input.wrong, ["cost"]);
    }

    #[test]
    fn a_boolean_is_not_a_number() {
        let input = parse_str(r#"{"prompt_cache": {"hit_ratio": true}}"#);
        assert_eq!(input.wrong, ["prompt_cache.hit_ratio"]);
    }

    #[test]
    fn an_array_with_a_wrong_element_is_wrong_as_a_whole() {
        let input =
            parse_str(r#"{"prompt_cache": {"last_miss_cause": {"causes": ["tools_changed", 3]}}}"#);
        assert_eq!(input.cache.causes, None);
        assert_eq!(input.wrong, ["prompt_cache.last_miss_cause.causes"]);
    }

    #[test]
    fn reported_paths_follow_the_input_table() {
        let input =
            parse_str(r#"{"pr": {"number": "42"}, "cwd": 3, "cost": {"total_cost_usd": 1}}"#);
        assert_eq!(input.wrong, ["cwd", "pr.number"]);
    }

    #[test]
    fn values_are_read_by_path() {
        let input = parse_str(
            r#"{"workspace": {"project_dir": "/w/r"}, "model": {"display_name": "Opus"},
                "rate_limits": {"seven_day": {"used_percentage": 58, "resets_at": 100}},
                "prompt_cache": {"misses": 2.0}, "pr": {"number": 7, "review_state": "draft"}}"#,
        );
        assert_eq!(input.project_dir.as_deref(), Some("/w/r"));
        assert_eq!(input.model.as_deref(), Some("Opus"));
        assert_eq!(input.seven_day.used, Some(58.0));
        assert_eq!(input.seven_day.resets_at, Some(100.0));
        assert_eq!(input.cache.misses.as_ref().map(Integer::text), Some("2"));
        assert_eq!(input.pr_number.as_ref().map(Integer::text), Some("7"));
        assert_eq!(input.pr_review_state.as_deref(), Some("draft"));
    }

    #[test]
    fn an_empty_worktree_object_is_absent() {
        assert!(parse_str(r#"{"worktree": {}}"#).worktree.is_none());
        let named = parse_str(r#"{"worktree": {"path": "/x"}}"#);
        assert_eq!(named.worktree, Some(Worktree { name: None }));
    }

    #[test]
    fn project_root_prefers_a_non_empty_project_dir_then_cwd() {
        let both = parse_str(r#"{"workspace": {"project_dir": "/p"}, "cwd": "/c"}"#);
        assert_eq!(both.project_root(), Some("/p"));
        let empty = parse_str(r#"{"workspace": {"project_dir": ""}, "cwd": "/c"}"#);
        assert_eq!(empty.project_root(), Some("/c"));
        assert_eq!(parse_str(r#"{"cwd": ""}"#).project_root(), None);
    }

    #[test]
    fn integers_know_whether_they_are_zero() {
        let input = parse_str(r#"{"cost": {"total_lines_added": 0, "total_lines_removed": 0.0}}"#);
        assert!(input.lines_added.as_ref().is_some_and(Integer::is_zero));
        assert!(input.lines_removed.as_ref().is_some_and(Integer::is_zero));
    }
}
