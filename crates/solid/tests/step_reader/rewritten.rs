//! A STEP file changed by hand: an instance found by what names it, and its line
//! written otherwise.

use super::held::{instances, naming};

/// The line of the file that instance `number` is written on.
pub fn line_of(text: &str, number: usize) -> &str {
    let opening = format!("#{number}=");
    (text.lines())
        .find(|line| line.starts_with(&opening))
        .unwrap_or_else(|| panic!("no instance is numbered #{number}"))
}

/// The file with `from` written `to` on the line of instance `number`.
pub fn rewritten(text: &str, number: usize, from: &str, to: &str) -> String {
    let line = line_of(text, number);
    assert_eq!(line.matches(from).count(), 1, "{from} on the line {line}");
    text.replacen(line, &line.replacen(from, to, 1), 1)
}

/// The instances named on the line of instance `number`, in its order.
pub fn named_by(text: &str, number: usize) -> Vec<usize> {
    let line = line_of(text, number);
    let (_, named) = line.split_once('=').expect("an instance line");
    (named.split('#').skip(1))
        .map(|after| {
            let digits = after.split(|sign: char| !sign.is_ascii_digit()).next();
            let digits = digits.expect("a number follows");
            digits.parse().expect("an instance number")
        })
        .collect()
}

/// The first face of the file on a surface of `keyword`.
pub fn face_on(text: &str, keyword: &str) -> usize {
    naming(text, "ADVANCED_FACE", "),", instances(text, keyword)[0])
}

/// The file with the sense of a face, a bound or an oriented edge turned over.
pub fn turned_over(text: &str, number: usize) -> String {
    let line = line_of(text, number);
    let [sense, other] = if line.contains(".T.") {
        [".T.", ".F."]
    } else {
        [".F.", ".T."]
    };
    rewritten(text, number, sense, other)
}
