//! Reads the largest differences allowed from the page that promises them, so the tests and the page agree.

/// The page for users. Its table has one line for each comparison.
pub const ACCURACY: &str = include_str!("../../../../docs/reference/accuracy.md");

/// What the page allows for the comparison `name`: the first word of the fourth cell of its line.
pub fn limit(name: &str) -> f64 {
    let start = format!("| `{name}` |");
    let mut lines = ACCURACY.lines().filter(|line| line.starts_with(&start));
    let (Some(line), None) = (lines.next(), lines.next()) else {
        panic!("the page needs one line for {name}")
    };
    let cell = line.split(" | ").nth(3).expect("a line has seven cells");
    let number = cell.split_whitespace().next().unwrap_or_default();
    number
        .parse()
        .unwrap_or_else(|_| panic!("{name}: {cell} is not a number"))
}
