//! The rendering reproduces the Python script's lines, markers removed, byte for byte.
//!
//! The fixtures are written by `tools/python-fixtures/generate.py`.

use serde_json::Value;
use statusline_core::files::FileCounts;
use statusline_core::{Colour, Probe, input, marker, render};

const CASES: &str = include_str!("../../../tests/fixtures/python/cases.json");

fn counts(value: &Value) -> Option<FileCounts> {
    let n = |key: &str| value[key].as_u64().expect("a count is an integer");
    value.is_object().then(|| FileCounts {
        added: n("add"),
        modified: n("mod"),
        deleted: n("del"),
        new: n("new"),
    })
}

#[test]
fn every_python_fixture_renders_the_same_lines() {
    let cases: Vec<Value> = serde_json::from_str(CASES).expect("the fixtures are JSON");
    assert!(!cases.is_empty());
    let mut failures = Vec::new();
    for case in &cases {
        let name = case["name"].as_str().expect("a case has a name");
        let data = serde_json::to_vec(&case["input"]).expect("the input serialises");
        let input = input::parse(&data).expect("a fixture input is an object");
        let probe = Probe {
            width: case["width"].as_i64().expect("the width is an integer"),
            now: case["now"].as_f64().expect("now is a number"),
            branch: case["branch"].as_str().map(str::to_owned),
            file_counts: counts(&case["file_counts"]),
        };
        let colour = if case["colour"].as_bool() == Some(true) {
            Colour::On
        } else {
            Colour::Off
        };
        let lines: Vec<String> = render(&input, &probe, colour)
            .iter()
            .map(|l| marker::strip(l))
            .collect();
        let expected: Vec<String> = case["lines"]
            .as_array()
            .expect("the lines are an array")
            .iter()
            .map(|l| l.as_str().expect("a line is a string").to_owned())
            .collect();
        if lines != expected {
            failures.push(format!(
                "{name}\n  got      {lines:?}\n  expected {expected:?}"
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} fixtures differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}
