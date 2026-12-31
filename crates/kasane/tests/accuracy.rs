//! The page about the accuracy names the tests behind its numbers. They have to exist and to use the numbers.

mod limits;
use limits::{ACCURACY, limit};

const TESTS: [(&str, &str); 4] = [
    ("exhaustive.rs", include_str!("exhaustive.rs")),
    ("independent.rs", include_str!("independent.rs")),
    ("reference.rs", include_str!("reference.rs")),
    ("wcag22.rs", include_str!("wcag22.rs")),
];

/// The code of the test `name` in `file`, up to the next attribute that starts a line, which is that of another item.
fn code(file: &str, name: &str) -> &'static str {
    let (_, text) = TESTS.iter().find(|(known, _)| *known == file).expect(file);
    let from = text.find(&format!("\nfn {name}()")).expect(name) + 1;
    let rest = &text[from..];
    &rest[..rest.find("\n#[").unwrap_or(rest.len())]
}

#[test]
fn the_tests_use_the_numbers_of_the_page() {
    let lines: Vec<_> = ACCURACY.lines().filter(|line| line.starts_with("| `")).collect();
    assert_eq!(lines.len(), 7);
    for line in lines {
        // The words in backquotes at the odd places: the first is the name, the last two are the file and the test
        let quoted: Vec<_> = line.split('`').skip(1).step_by(2).collect();
        let (name, [.., file, test]) = (quoted[0], &quoted[..]) else {
            panic!("no test: {line}")
        };
        assert!(limit(name) > 0.0 && limit(name).is_finite(), "{line}");
        assert!(
            line.contains("| Every value: ") || line.contains("| Samples: "),
            "{line}"
        );
        assert!(
            code(file, test).contains(&format!("limit(\"{name}\")")),
            "{test} does not use {name}"
        );
    }
}
