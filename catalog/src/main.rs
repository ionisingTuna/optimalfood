use serde::{Deserialize, Serialize};
use std::{collections::HashSet, env, error::Error, fs, process::ExitCode};

const SOURCE: &str = "catalog/foods.json";
const PAGE: &str = "index.html";
const START: &str = "// BEGIN GENERATED STARTER CATALOG\n";
const END: &str = "// END GENERATED STARTER CATALOG";

// Field names are the browser's existing schema. All values are per 100 g.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Food {
    n: String,
    kcal: f64,
    p: f64,
    c: f64,
    f: f64,
    fib: f64,
    vitc: f64,
    vitd: f64,
    ca: f64,
    fe: f64,
    mg: f64,
    k: f64,
    zn: f64,
    b12: f64,
    vita: f64,
    fol: f64,
}

fn validate(foods: &[Food]) -> Result<(), String> {
    if foods.is_empty() {
        return Err("the starter catalog cannot be empty".into());
    }
    let mut names = HashSet::new();
    for (i, food) in foods.iter().enumerate() {
        let name = &food.n;
        if name.is_empty() || name.trim() != name || name.chars().any(char::is_control) {
            return Err(format!(
                "food {}: name must be nonempty, trimmed and free of control characters",
                i + 1
            ));
        }
        if !names.insert(name.to_lowercase()) {
            return Err(format!("duplicate food name: {name}"));
        }
        let values = [
            ("kcal", food.kcal, 1000.),
            ("p", food.p, 100.),
            ("c", food.c, 100.),
            ("f", food.f, 100.),
            ("fib", food.fib, 100.),
            ("vitc", food.vitc, 100_000.),
            ("vitd", food.vitd, 100_000_000.),
            ("ca", food.ca, 100_000.),
            ("fe", food.fe, 100_000.),
            ("mg", food.mg, 100_000.),
            ("k", food.k, 100_000.),
            ("zn", food.zn, 100_000.),
            ("b12", food.b12, 100_000_000.),
            ("vita", food.vita, 100_000_000.),
            ("fol", food.fol, 100_000_000.),
        ];
        for (key, value, max) in values {
            if !(0. ..=max).contains(&value) {
                return Err(format!(
                    "{name}: {key} must be between 0 and {max} per 100 g"
                ));
            }
        }
    }
    Ok(())
}

fn generate(foods: &[Food], page: &str) -> Result<String, Box<dyn Error>> {
    validate(foods)?;
    if page.matches(START.trim_end()).count() != 1 || page.matches(END).count() != 1 {
        return Err("index.html must contain exactly one pair of starter catalog markers".into());
    }
    let (before, rest) = page
        .split_once(START)
        .ok_or("missing starter catalog start line")?;
    let (_, after) = rest
        .split_once(END)
        .ok_or("starter catalog end marker is out of order")?;
    let rows = foods
        .iter()
        .map(|food| {
            // JSON quoting alone does not make data safe in an HTML script element.
            serde_json::to_string(food).map(|row| {
                row.replace('<', "\\u003c")
                    .replace('\u{2028}', "\\u2028")
                    .replace('\u{2029}', "\\u2029")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(format!(
        "{before}{START}const FOODS = [\n{}\n];\n{END}{after}",
        rows.join(",\n")
    ))
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let should_write = match args.as_slice() {
        [flag] if flag == "--check" => false,
        [flag] if flag == "--write" => true,
        _ => return Err("use --check or --write from the repository root".into()),
    };
    let source = fs::read_to_string(SOURCE).map_err(|e| format!("{SOURCE}: {e}"))?;
    let foods: Vec<Food> = serde_json::from_str(&source).map_err(|e| format!("{SOURCE}: {e}"))?;
    let page = fs::read_to_string(PAGE).map_err(|e| format!("{PAGE}: {e}"))?;
    let generated = generate(&foods, &page)?;
    if generated != page {
        if !should_write {
            return Err("embedded starter catalog is out of date; rerun with --write".into());
        }
        fs::write(PAGE, generated)?;
        println!("Updated {PAGE} with {} starter foods.", foods.len());
    } else {
        println!("Verified {} starter foods in {PAGE}.", foods.len());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("optimalfood-catalog: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foods() -> Vec<Food> {
        serde_json::from_str(include_str!("../foods.json")).unwrap()
    }

    #[test]
    fn catalog_matches_checked_in_page() {
        let page = include_str!("../../index.html");
        assert_eq!(generate(&foods(), page).unwrap(), page);
    }

    #[test]
    fn rejects_empty_catalog_and_invalid_names() {
        assert!(validate(&[]).is_err());
        let mut foods = foods();
        foods[0].n = " ".into();
        assert!(validate(&foods).unwrap_err().contains("name"));
        foods[0].n = foods[1].n.to_uppercase();
        assert!(validate(&foods).unwrap_err().contains("duplicate"));
    }

    #[test]
    fn rejects_out_of_range_or_non_finite_values() {
        let mut foods = foods();
        for kcal in [-1., 1001., f64::INFINITY, f64::NAN] {
            foods[0].kcal = kcal;
            assert!(validate(&foods).unwrap_err().contains("kcal"));
        }
        foods[0].kcal = 50.;
        foods[0].p = 101.;
        assert!(validate(&foods).unwrap_err().contains(": p "));
    }

    #[test]
    fn rejects_unknown_fields_and_missing_nutrients() {
        let mut row = serde_json::to_value(&foods()[0]).unwrap();
        row.as_object_mut().unwrap().remove("kcal");
        assert!(serde_json::from_value::<Food>(row.clone()).is_err());
        row["kcal"] = 1.into();
        row["unknown"] = 0.into();
        assert!(serde_json::from_value::<Food>(row).is_err());
    }

    #[test]
    fn quotes_html_sensitive_name_and_preserves_surrounding_page() {
        let mut foods = foods();
        foods[0].n = "Food <sample> \"special\"".into();
        let page = format!("prefix\n{START}old\n{END}\nsuffix");
        let compiled = generate(&foods, &page).unwrap();
        assert!(compiled.contains(r#"Food \u003csample> \"special\""#));
        assert!(compiled.starts_with(&format!("prefix\n{START}")));
        assert!(compiled.ends_with(&format!("{END}\nsuffix")));
    }

    #[test]
    fn rejects_missing_duplicate_or_swapped_markers() {
        for page in [
            String::new(),
            format!("{END}\n{START}"),
            format!("{START}{START}{END}"),
        ] {
            assert!(generate(&foods(), &page).is_err());
        }
    }
}
