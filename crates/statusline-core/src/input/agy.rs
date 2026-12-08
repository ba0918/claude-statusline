use serde_json::{Map, Value};

use super::{Input, Reader};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Details {
    pub(crate) terminal_columns: Option<i64>,
    pub(crate) quotas: Vec<Quota>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Quota {
    pub(crate) label: String,
    pub(crate) remaining: Remaining,
    pub(crate) reset_in_seconds: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Remaining {
    Fraction(f64),
    Amount(f64),
}

pub(super) fn read(mut reader: Reader, root: &Map<String, Value>) -> Input {
    let root = Some(root);
    let workspace = reader.object(root, "workspace");
    let project_dir = reader.string(workspace, "workspace.project_dir");
    let cwd = reader.string(root, "cwd");
    let model_obj = reader.object(root, "model");
    let display_name = reader.string(model_obj, "model.display_name");
    let id = reader.string(model_obj, "model.id");
    let effort = reader.string(model_obj, "model.effort");
    let model = display_name.filter(|name| !name.is_empty()).or(id);
    let model = model.map(|name| without_effort_suffix(name, effort.as_deref()));
    let context = reader.object(root, "context_window");
    let context_used = reader.number(context, "context_window.used_percentage");
    let context_tokens = reader.number(context, "context_window.total_input_tokens");
    let terminal_columns = reader.field(root, "terminal_width", |v| v.as_i64().filter(|w| *w > 0));
    let quotas = read_quotas(&mut reader, root);
    let cost = reader.object(root, "cost");
    let cost_usd = reader.number(cost, "cost.total_usd");
    Input {
        project_dir,
        cwd,
        model,
        effort,
        context_used,
        context_tokens,
        cost_usd,
        wrong: reader.wrong,
        agy: Some(Details {
            terminal_columns,
            quotas,
        }),
        ..Input::default()
    }
}

fn without_effort_suffix(mut name: String, effort: Option<&str>) -> String {
    if let Some(effort) = effort.filter(|level| !level.is_empty())
        && let Some((base, suffix)) = name.strip_suffix(')').and_then(|s| s.rsplit_once(" ("))
        && suffix.eq_ignore_ascii_case(effort)
    {
        name.truncate(base.len());
    }
    name
}

fn read_quotas(reader: &mut Reader, root: Option<&Map<String, Value>>) -> Vec<Quota> {
    let Some(buckets) = reader.object(root, "quota") else {
        return Vec::new();
    };
    let mut buckets: Vec<_> = buckets.iter().collect();
    buckets.sort_unstable_by_key(|(id, _)| *id);
    let mut quotas = Vec::new();
    for (id, value) in buckets {
        if value.is_null() {
            continue;
        }
        let label = id.replace(char::is_control, "�");
        let Some(fields) = value.as_object() else {
            reader.wrong.push(format!("quota.{label}"));
            continue;
        };
        let mut bucket = Reader::default();
        if let Some(quota) = read_quota(&mut bucket, fields, &label) {
            quotas.push(quota);
        }
        reader.wrong.extend(
            bucket
                .wrong
                .into_iter()
                .map(|field| format!("quota.{label}.{field}")),
        );
    }
    quotas
}

fn read_quota(reader: &mut Reader, fields: &Map<String, Value>, label: &str) -> Option<Quota> {
    let fields = Some(fields);
    let fraction = reader.field(fields, "remaining_fraction", |v| {
        v.as_f64().filter(|f| (0.0..=1.0).contains(f))
    });
    let amount = reader.field(fields, "remaining_amount", |v| {
        v.as_f64().filter(|a| *a >= 0.0)
    });
    let reset_in_seconds = reader.number(fields, "reset_in_seconds");
    let disabled = reader.boolean(fields, "disabled");
    if disabled == Some(true) || label.is_empty() {
        return None;
    }
    let remaining = fraction
        .map(Remaining::Fraction)
        .or(amount.map(Remaining::Amount))?;
    Some(Quota {
        label: label.to_owned(),
        remaining,
        reset_in_seconds,
    })
}
