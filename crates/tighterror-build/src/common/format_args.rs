use regex::Regex;

pub fn named_args(format: &str) -> Result<Vec<String>, String> {
    let ident = Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").unwrap();
    let count = Regex::new(r"([A-Za-z0-9_]+)\$").unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut add = |name: &str| -> Result<(), String> {
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(format!("a positional argument `{{{name}}}` names no field"));
        }
        if !ident.is_match(name) {
            return Err(format!("`{name}` is not a field name"));
        }
        if !names.iter().any(|n| n == name) {
            names.push(name.to_owned());
        }
        Ok(())
    };

    let mut chars = format.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
            }
            '{' => {
                let mut arg = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) => arg.push(c),
                        None => return Err("a `{` is not closed".to_owned()),
                    }
                }
                let (name, spec) = arg.split_once(':').unwrap_or((&arg, ""));
                add(name)?;
                if spec.contains(".*") {
                    return Err(format!("the precision `.*` of `{{{arg}}}` names no field"));
                }
                for cap in count.captures_iter(spec) {
                    add(&cap[1])?;
                }
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
            }
            '}' => return Err("a `}` is not opened".to_owned()),
            _ => {}
        }
    }
    Ok(names)
}

#[cfg(test)]
mod testing {
    use super::*;

    // Checks the names that a format gives, in the order of their first
    // use. It simulates plain, repeated and escaped placeholders, and
    // widths and precisions taken from a field.
    #[test]
    fn test_named_args() {
        let cases: &[(&str, &[&str])] = &[
            // format, names
            ("no placeholder", &[]),
            ("{arg}", &["arg"]),
            ("{arg:?} and {arg}", &["arg"]),
            ("{a} {b:>5} {_c}", &["a", "b", "_c"]),
            ("{{arg}} {{", &[]),
            ("{{{arg}}}", &["arg"]),
            ("{arg:>width$.prec$}", &["arg", "width", "prec"]),
        ];
        for (format, names) in cases {
            assert_eq!(named_args(format).unwrap(), *names, "{format}");
        }
    }

    // Checks that a format which names no field in a placeholder, or whose
    // braces don't match, fails. It simulates positional arguments and
    // expressions that Rust's inline arguments don't take.
    #[test]
    fn test_bad_formats() {
        for format in [
            "{}",
            "{:?}",
            "{0}",
            "{1:?}",
            "{arg:1$}",
            "{arg:.*}",
            "{arg.len()}",
            "{ arg }",
            "{arg",
            "arg}",
        ] {
            assert!(named_args(format).is_err(), "{format}");
        }
    }
}
