//! Every file of this folder is built: `main.rs` names it.

/// A file of this folder that no `mod` line names is not built: its tests never run.
/// A `mod` line in a comment, or with a `cfg` that is false, or a file whose top carries
/// `#![cfg(..)]`, builds nothing either.
// F131, GR8-5
fn strip_comments(src: &str) -> String {
    let mut out = String::new();
    let (mut chars, mut depth) = (src.chars().peekable(), 0);
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('/', Some('*')) => {
                chars.next();
                depth += 1;
            }
            ('*', Some('/')) if depth > 0 => {
                chars.next();
                depth -= 1;
            }
            ('/', Some('/')) if depth == 0 => while chars.next_if(|&c| c != '\n').is_some() {},
            (c, _) if depth == 0 => out.push(c),
            ('\n', _) => out.push('\n'),
            _ => {}
        }
    }
    out
}

/// True when `attrs` holds a `cfg` or `cfg_attr` other than `cfg(test)` and a feature of the crate.
fn has_false_cfg(attrs: &str, features: &[String]) -> bool {
    let mut rest: String = attrs.split_whitespace().collect();
    rest = rest.replace("cfg(test)", "");
    for f in features {
        rest = rest.replace(&format!("cfg(feature=\"{f}\")"), "");
    }
    rest.contains("cfg")
}

/// The stems of `files` ((stem, text) pairs) that `main` does not build.
fn unbuilt_stems(main: &str, files: &[(String, String)], features: &[String]) -> Vec<String> {
    let main = strip_comments(main);
    files
        .iter()
        .filter(|(stem, text)| {
            let line = format!("mod {stem};");
            // the attributes of a `mod` line: what lies between it and the statement before it
            let named = main.match_indices(&line).any(|(at, _)| {
                let before = &main[..at];
                before.chars().next_back().is_none_or(char::is_whitespace) && {
                    let start = before.rfind([';', '}']).map_or(0, |k| k + 1);
                    !has_false_cfg(&before[start..], features)
                }
            });
            let top = strip_comments(text);
            let inner: String = top
                .lines()
                .filter(|l| l.trim_start().starts_with("#!["))
                .collect();
            !named || has_false_cfg(&inner, features)
        })
        .map(|(stem, _)| stem.clone())
        .collect()
}

#[test]
fn every_test_file_is_named_by_a_mod_line() {
    let main = include_str!("main.rs");
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/all");
    let files: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("the test folder")
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .filter_map(|p| {
            Some((
                p.file_stem()?.to_str()?.to_string(),
                std::fs::read_to_string(&p).ok()?,
            ))
        })
        .filter(|(stem, _)| stem != "main")
        .collect();
    let features: Vec<String> = include_str!("../../Cargo.toml")
        .split("[features]")
        .nth(1)
        .unwrap_or("")
        .lines()
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| Some(l.split('=').next()?.trim().to_string()))
        .filter(|f| !f.is_empty())
        .collect();
    let missing = unbuilt_stems(main, &files, &features);
    assert!(
        missing.is_empty(),
        "no live `mod` line in main.rs, or a false cfg at the top of the file, for: {missing:?}"
    );
}

#[test]
fn the_f131_check_sees_a_mod_line_that_builds_nothing() {
    let feat = vec!["oracle".to_string()];
    let f = |t: &str| vec![("a".to_string(), t.to_string())];
    assert!(unbuilt_stems("mod a;\n", &f(""), &feat).is_empty());
    assert!(unbuilt_stems("#[cfg(test)]\nmod a;\n", &f(""), &feat).is_empty());
    assert!(unbuilt_stems("#![cfg(test)]\nmod a;\n", &f("#![cfg(test)]\n"), &feat).is_empty());
    assert_eq!(unbuilt_stems("mod b;\n", &f(""), &feat), ["a"]);
    assert_eq!(unbuilt_stems("// mod a;\n", &f(""), &feat), ["a"]);
    assert_eq!(unbuilt_stems("/* mod a;\n*/\n", &f(""), &feat), ["a"]);
    assert_eq!(
        unbuilt_stems("#[cfg(any())]\nmod a;\n", &f(""), &feat),
        ["a"]
    );
    assert_eq!(
        unbuilt_stems("#[cfg(any())] mod a;\n", &f(""), &feat),
        ["a"]
    );
    assert_eq!(
        unbuilt_stems(
            "mod a;\n",
            &f("// c\n#![cfg(any())]\n#[test]\nfn t() {}\n"),
            &feat
        ),
        ["a"]
    );
    assert!(unbuilt_stems("mod a;\n", &f("// #![cfg(any())]\n"), &feat).is_empty());
    assert!(unbuilt_stems(
        "#[cfg(feature = \"oracle\")]\nmod a;\n",
        &f("#![cfg(feature = \"oracle\")]\n"),
        &feat
    )
    .is_empty());
    assert_eq!(
        unbuilt_stems("mod a;\n", &f("#![cfg(feature = \"nope\")]\n"), &feat),
        ["a"]
    );
}
