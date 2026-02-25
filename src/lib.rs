//! Math-eval KAMI plugin — evaluate mathematical expressions with optional variables.

#[cfg(target_arch = "wasm32")]
mod wasm;

use kami_guest::kami_tool;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

kami_tool! {
    name: "dev.kami.math-eval",
    version: "0.1.0",
    description: "Evaluate mathematical expressions with optional variables and precision control",
    handler: handle,
}

/// Input schema for the math-eval plugin.
#[derive(Deserialize)]
struct Input {
    expression: String,
    #[serde(default)]
    variables: HashMap<String, f64>,
    #[serde(default = "default_precision")]
    precision: u32,
}

/// Output schema for the math-eval plugin.
#[derive(Serialize)]
struct Output {
    result: f64,
    expression: String,
    formatted: String,
}

fn default_precision() -> u32 {
    10
}

/// Parse input, evaluate the expression, return formatted JSON result.
fn handle(input: &str) -> Result<String, String> {
    let args: Input = kami_guest::parse_input(input)?;
    if args.expression.trim().is_empty() {
        return Err("empty expression".to_string());
    }
    let result = evaluate(&args.expression, &args.variables)?;
    let formatted = format!("{:.prec$}", result, prec = args.precision as usize);
    kami_guest::to_output(&Output {
        result,
        expression: args.expression,
        formatted,
    })
}

/// Evaluate an expression with user-supplied variables.
/// Constants `pi` and `e` are always available; math functions are built-in.
fn evaluate(expr: &str, vars: &HashMap<String, f64>) -> Result<f64, String> {
    let mut ctx = meval::Context::new();
    ctx.var("pi", std::f64::consts::PI);
    ctx.var("e", std::f64::consts::E);
    for (name, value) in vars {
        ctx.var(name.as_str(), *value);
    }
    meval::eval_str_with_context(expr, ctx).map_err(map_eval_err)
}

/// Map a meval error to a user-friendly string with context.
fn map_eval_err(e: meval::Error) -> String {
    match e {
        meval::Error::UnknownVariable(name) => format!("unknown variable: {name}"),
        _ => format!("{e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addition_simple() {
        let out = handle(r#"{"expression":"2 + 3"}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        assert_eq!(v["result"], 5.0);
    }

    #[test]
    fn power_and_sqrt() {
        let out = handle(r#"{"expression":"2^10 + sqrt(144)"}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        assert_eq!(v["result"], 1036.0);
    }

    #[test]
    fn trig_function() {
        let out = handle(r#"{"expression":"sin(0)"}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        let r = v["result"].as_f64().expect("f64");
        assert!(r.abs() < 1e-10);
    }

    #[test]
    fn variable_substitution() {
        let out = handle(r#"{"expression":"x * 2","variables":{"x":21}}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        assert_eq!(v["result"], 42.0);
    }

    #[test]
    fn pi_constant() {
        let out = handle(r#"{"expression":"pi"}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        let r = v["result"].as_f64().expect("f64");
        assert!((r - std::f64::consts::PI).abs() < 1e-6);
    }

    #[test]
    fn precision_formatting() {
        let out = handle(r#"{"expression":"1/3","precision":3}"#).expect("handle");
        let v: serde_json::Value = serde_json::from_str(&out).expect("json");
        assert_eq!(v["formatted"], "0.333");
    }

    #[test]
    fn empty_expression_error() {
        let result = handle(r#"{"expression":""}"#);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("empty expression"));
    }

    #[test]
    fn invalid_syntax_error() {
        // "@" is not a valid operator in meval — guaranteed parse error
        let result = handle(r#"{"expression":"2 @ 3"}"#);
        assert!(result.is_err());
    }

    #[test]
    fn unknown_variable_error() {
        let result = handle(r#"{"expression":"x + 1"}"#);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("unknown variable"));
    }
}
