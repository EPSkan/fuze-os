//! Integer quantities use catalog data, including languages with more than two forms.

use serde_json::Value as Json;

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

pub fn validate(rules: &Json) -> Result<(), String> {
    for (category, rule) in rules.as_object().ok_or("plural rules must be an object")? {
        if !matches!(category.as_str(), "zero" | "one" | "two" | "few" | "many") {
            return Err(format!("unknown plural category {category}"));
        }
        evaluate(rule, 0, 0)?;
    }
    Ok(())
}

pub fn category(rules: &Json, count: usize) -> Result<String, String> {
    let rules = rules.as_object().ok_or("plural rules must be an object")?;
    for (category, rule) in rules {
        if evaluate(rule, count as u64, 0)? != 0 {
            return Ok(category.clone());
        }
    }
    Ok("other".to_owned())
}

fn evaluate(rule: &Json, count: u64, depth: usize) -> Result<u64, String> {
    if depth > 16 {
        return Err("plural rule is too deep".into());
    }
    if rule == "n" {
        return Ok(count);
    }
    if let Some(value) = rule.as_u64() {
        return if value <= MAX_SAFE_INTEGER {
            Ok(value)
        } else {
            Err("plural operand exceeds JavaScript integer precision".into())
        };
    }
    let values = rule.as_array().ok_or("invalid plural operand")?;
    let [operator, left, right] = values.as_slice() else {
        return Err("plural operator needs two operands".into());
    };
    let left = evaluate(left, count, depth + 1)?;
    let right = evaluate(right, count, depth + 1)?;
    Ok(match operator.as_str() {
        Some("eq") => u64::from(left == right),
        Some("ne") => u64::from(left != right),
        Some("lt") => u64::from(left < right),
        Some("le") => u64::from(left <= right),
        Some("and") => u64::from(left != 0 && right != 0),
        Some("or") => u64::from(left != 0 || right != 0),
        Some("mod") if right != 0 => left % right,
        _ => return Err("invalid plural operator or divisor".into()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shared_cases_match_each_language_family() {
        let fixtures: Json =
            serde_json::from_str(include_str!("../../test/unit.d/shell/plural-cases.json"))
                .unwrap();
        for fixture in fixtures.as_array().unwrap() {
            validate(&fixture["rules"]).unwrap();
            for case in fixture["cases"].as_array().unwrap() {
                assert_eq!(
                    category(&fixture["rules"], case[0].as_u64().unwrap() as usize).unwrap(),
                    case[1],
                    "{}: {}",
                    fixture["language"],
                    case[0]
                );
            }
        }
    }

    #[test]
    fn invalid_rules_are_errors_not_code_execution_or_division_by_zero() {
        for rules in [
            json!({"one":["mod","n",0]}),
            json!({"one":["exec","n",1]}),
            json!({"one":true}),
            json!({"one":["eq","n",u64::MAX]}),
        ] {
            assert!(category(&rules, 1).is_err());
        }
        assert!(validate(&json!({"wrong":1})).is_err());
    }
}
