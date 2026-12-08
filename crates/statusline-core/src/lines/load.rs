//! The load line: the context window, the prompt cache, the cost and the time spent.

use super::{Detail, Probe, first_that_fits, join};
use crate::format::{cost, duration, percentage, time_to, token_count};
use crate::input::{Cache, Cost, Input, ModMarkers};
use crate::meter::context_meter;
use crate::style::{Code, Gauge, Style, level};

/// The load line, or `None` when it has no segment, as before the first response.
pub(crate) fn load(input: &Input, probe: &Probe, style: Style) -> Option<String> {
    let full = segments(input, probe.now, style, Detail::Full);
    if full.is_empty() {
        return None;
    }
    let short = segments(input, probe.now, style, Detail::Short);
    Some(first_that_fits(
        probe.width,
        vec![join(style, &full), join(style, &short)],
    ))
}

fn segments(input: &Input, now: f64, style: Style, detail: Detail) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(used) = input.context_used {
        let mut seg = "📜".to_owned();
        let meter = context_meter(style, used);
        if !meter.is_empty() {
            seg.push(' ');
            seg.push_str(&meter);
        }
        seg.push(' ');
        seg.push_str(&style.paint(level(used, Gauge::Context).code(), &percentage(used)));
        if let (Detail::Full, Some(tokens)) = (detail, input.context_tokens.filter(|t| *t != 0.0)) {
            seg.push(' ');
            seg.push_str(&style.text(Code::Dim, &token_count(tokens)));
        }
        out.push(seg);
    }
    if let Some(seg) = cache(&input.cache, input.mod_markers, now, style, detail) {
        out.push(seg);
    }
    if let Some(amount) = input.cost {
        let price = match amount {
            Cost::ReportedUsd(usd) => cost(usd),
            Cost::EstimatedUsd(usd) => {
                let mut price = cost(usd);
                price.insert(0, '≈');
                price
            }
        };
        out.push(format!("💰 {}", style.text(Code::Yellow, &price)));
    }
    if let Some(ms) = input.duration_ms {
        out.push(format!("⏳ {}", style.text(Code::Magenta, &duration(ms))));
    }
    out
}

fn cache(
    cache: &Cache,
    markers: ModMarkers,
    now: f64,
    style: Style,
    detail: Detail,
) -> Option<String> {
    if cache.caching_observed != Some(true) {
        return None;
    }
    let mut parts = Vec::new();
    if let Some(ratio) = cache.hit_ratio {
        let pct = ratio * 100.0;
        let code = if pct >= 50.0 {
            Code::Green
        } else if pct >= 20.0 {
            Code::Yellow
        } else {
            Code::Dim
        };
        parts.push(format!("💾 {}", style.text(code, &percentage(pct))));
    }
    if cache.warm == Some(true) {
        if let Some(expires_at) = cache.expires_at {
            let (open, close) = markers.cache_expiry(expires_at);
            let mut seg = format!(
                "{} {}{open}{}{close}{}",
                style.text(Code::Dim, "warm"),
                style.code(Code::Green),
                time_to(expires_at, now),
                style.code(Code::Reset),
            );
            if let (Detail::Full, Some(ttl)) =
                (detail, cache.ttl.as_deref().filter(|t| !t.is_empty()))
            {
                seg.push_str(&style.text(Code::Dim, &format!("/{ttl}")));
            }
            parts.push(seg);
        }
    } else {
        let mut seg = style.text(Code::Yellow, "cold");
        if let Some(tokens) = cache.recache_tokens.filter(|t| *t != 0.0) {
            seg.push(' ');
            seg.push_str(&style.text(Code::Dim, &token_count(tokens)));
        }
        parts.push(seg);
    }
    if let Some(misses) = cache.misses.as_ref().filter(|m| !m.is_zero()) {
        let mut seg = style.text(Code::Red, &format!("miss {}", misses.text()));
        let causes = cache.causes.as_deref().unwrap_or_default();
        if detail == Detail::Full && !causes.is_empty() {
            let short: Vec<&str> = causes.iter().map(|c| short_cause(c)).collect();
            seg.push(' ');
            seg.push_str(&style.text(Code::Dim, &format!("({})", short.join(", "))));
        }
        parts.push(seg);
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

fn short_cause(cause: &str) -> &str {
    match cause {
        "tools_changed" => "tools",
        "system_prompt_changed" => "system",
        "ttl_expired_5m" => "ttl",
        "likely_server_side" => "server",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::parse;
    use crate::marker::CACHE_END;
    use crate::style::Colour;
    use crate::text::display_width;

    fn render(json: &str, width: i64, colour: Colour) -> Option<String> {
        let input = parse(json.as_bytes()).expect("an object");
        let probe = Probe {
            width,
            now: 1_764_400_000.0 - 2_820.0,
            branch: None,
            file_counts: None,
        };
        load(&input, &probe, Style::new(colour))
    }

    const MISSES: &str = r#"{"prompt_cache": {"caching_observed": true, "warm": false,
        "misses": 2, "last_miss_cause": {"causes": ["tools_changed"]}}}"#;

    #[test]
    fn miss_causes_show_when_the_line_fits() {
        let line = render(MISSES, 200, Colour::Off).expect("a cache segment");
        assert_eq!(line, "cold miss 2 (tools)");
    }

    #[test]
    fn miss_causes_are_shed_when_only_the_shorter_rendering_fits() {
        let width = i64::try_from(display_width("cold miss 2")).expect("small");
        assert_eq!(
            render(MISSES, width, Colour::Off).as_deref(),
            Some("cold miss 2")
        );
    }

    #[test]
    fn causes_are_shortened_and_joined() {
        let json = r#"{"prompt_cache": {"caching_observed": true, "warm": false, "misses": 3,
            "last_miss_cause": {"causes": ["system_prompt_changed", "ttl_expired_5m",
            "likely_server_side", "model_changed"]}}}"#;
        assert_eq!(
            render(json, 200, Colour::Off).as_deref(),
            Some("cold miss 3 (system, ttl, server, model_changed)")
        );
    }

    #[test]
    fn no_cache_segment_when_caching_was_not_observed() {
        let json = r#"{"prompt_cache": {"caching_observed": false, "hit_ratio": 0}}"#;
        assert_eq!(render(json, 200, Colour::Off), None);
    }

    #[test]
    fn the_warm_countdown_is_wrapped_in_the_cache_marker_inside_green() {
        let json = r#"{"prompt_cache": {"caching_observed": true, "warm": true,
            "expires_at": 1764400000}}"#;
        let line = render(json, 200, Colour::On).expect("a cache segment");
        let expected = format!(
            "\x1b[2mwarm\x1b[0m \x1b[92m\x1b]7777;claude-statusline/1;cache-exp=1764400000\x0747m{CACHE_END}\x1b[0m"
        );
        assert_eq!(line, expected);
    }

    #[test]
    fn the_line_is_left_out_without_a_segment() {
        assert_eq!(render("{}", 200, Colour::Off), None);
    }
}
