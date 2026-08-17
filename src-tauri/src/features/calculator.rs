/// Alfred-style calculator: plain expressions evaluate inline, `=` prefix
/// forces advanced mode (functions like sin, cos, sqrt, log...).

/// Returns Some(result) if the query evaluates to a number.
pub fn eval(query: &str) -> Option<f64> {
    let (expr, forced) = match query.strip_prefix('=') {
        Some(rest) => (rest.trim(), true),
        None => (query.trim(), false),
    };
    if expr.is_empty() {
        return None;
    }
    if !forced && !looks_like_math(expr) {
        return None;
    }
    let normalized = expr.replace('×', "*").replace('÷', "/").replace(',', "");
    let value = meval::eval_str(&normalized).ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(value)
}

/// Heuristic: inline (prefix-less) math must contain a digit and at least one
/// operator, and use only characters that appear in arithmetic expressions.
fn looks_like_math(expr: &str) -> bool {
    let has_digit = expr.chars().any(|c| c.is_ascii_digit());
    let has_op = expr.chars().any(|c| "+-*/^%".contains(c)) || expr.contains("pi") || expr.contains('e');
    let valid_chars = expr
        .chars()
        .all(|c| c.is_ascii_digit() || " +-*/^%().,eEpi×÷".contains(c));
    // A bare number is not worth showing a calculator row for; an operator is required.
    has_digit && has_op && valid_chars
}

pub fn format_result(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        let formatted = format!("{value:.10}");
        formatted.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_arithmetic() {
        assert_eq!(eval("2+2"), Some(4.0));
        assert_eq!(eval("3 * (4 + 5)"), Some(27.0));
        assert_eq!(eval("10 / 4"), Some(2.5));
    }

    #[test]
    fn advanced_mode_with_equals() {
        assert_eq!(eval("=sqrt(16)"), Some(4.0));
        let sin = eval("=sin(0)").unwrap();
        assert!(sin.abs() < 1e-9);
    }

    #[test]
    fn plain_text_is_not_math() {
        assert_eq!(eval("safari"), None);
        assert_eq!(eval("hello world"), None);
        assert_eq!(eval("42"), None); // bare number: no operator
    }

    #[test]
    fn formats_cleanly() {
        assert_eq!(format_result(4.0), "4");
        assert_eq!(format_result(2.5), "2.5");
    }
}
