//! The clear text of ISO 10303-21 as the numbered instances of its data
//! section, each one record or, for a complex instance, several.

use std::collections::BTreeMap;

use crate::step::Unread;

/// A value of a record, an enumeration as it is written, between its dots.
#[derive(Debug)]
pub enum Value {
    Reference(usize),
    Number(f64),
    Text(String),
    Enumeration(String),
    List(Vec<Value>),
    Typed(String, Vec<Value>),
    Unset,
    Derived,
}

#[derive(Debug)]
pub struct Record {
    pub keyword: String,
    pub values: Vec<Value>,
}

const MALFORMED: Unread = Unread::Malformed { entity: None };

/// The instances of the data section, by number. The header is passed over:
/// nothing in it changes what the solid is.
pub fn instances(text: &str) -> Result<BTreeMap<usize, Vec<Record>>, Unread> {
    let statements = statements(text).ok_or(MALFORMED)?;
    let mut statements = statements.iter().map(|statement| statement.trim());
    if statements.next() != Some("ISO-10303-21") {
        return Err(MALFORMED);
    }
    statements
        .by_ref()
        .find(|statement| *statement == "DATA")
        .ok_or(MALFORMED)?;
    let mut instances = BTreeMap::new();
    loop {
        match statements.next() {
            Some("ENDSEC") => return Ok(instances),
            Some(statement) => {
                let (number, records) = Cursor::of(statement).instance().ok_or(MALFORMED)?;
                if instances.insert(number, records).is_some() {
                    return Err(Unread::Malformed {
                        entity: Some(number),
                    });
                }
            }
            None => return Err(MALFORMED),
        }
    }
}

/// The text cut at every `;` that stands outside a string, comments dropped.
fn statements(text: &str) -> Option<Vec<String>> {
    let mut statements = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(char) = chars.next() {
        match char {
            '\'' => {
                current.push(char);
                loop {
                    let inside = chars.next()?;
                    current.push(inside);
                    if inside == '\'' {
                        if chars.peek() != Some(&'\'') {
                            break;
                        }
                        current.extend(chars.next());
                    }
                }
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut last = ' ';
                while !(last == '*' && chars.peek() == Some(&'/')) {
                    last = chars.next()?;
                }
                chars.next();
            }
            ';' => statements.push(std::mem::take(&mut current)),
            _ => current.push(char),
        }
    }
    current.trim().is_empty().then_some(statements)
}

/// How deep lists and typed values may nest in one record: a few levels in
/// any file, and a bound that keeps a statement of nothing but parentheses
/// from overflowing the stack.
const NESTING: usize = 64;

struct Cursor {
    chars: Vec<char>,
    at: usize,
    depth: usize,
}

impl Cursor {
    fn of(statement: &str) -> Cursor {
        Cursor {
            chars: statement.chars().collect(),
            at: 0,
            depth: 0,
        }
    }

    fn peek(&mut self) -> Option<char> {
        while self
            .chars
            .get(self.at)
            .is_some_and(|char| char.is_whitespace())
        {
            self.at += 1;
        }
        self.chars.get(self.at).copied()
    }

    fn take(&mut self, wanted: char) -> Option<()> {
        (self.peek()? == wanted).then(|| self.at += 1)
    }

    fn while_in(&mut self, keeps: impl Fn(char) -> bool) -> String {
        self.peek();
        let start = self.at;
        while self.chars.get(self.at).is_some_and(|char| keeps(*char)) {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    fn number(&mut self) -> Option<usize> {
        self.while_in(|char| char.is_ascii_digit()).parse().ok()
    }

    fn keyword(&mut self) -> Option<String> {
        let keyword =
            self.while_in(|char| char.is_ascii_alphanumeric() || char == '_' || char == '-');
        (!keyword.is_empty()).then(|| keyword.to_ascii_uppercase())
    }

    fn instance(&mut self) -> Option<(usize, Vec<Record>)> {
        self.take('#')?;
        let number = self.number()?;
        self.take('=')?;
        let mut records = Vec::new();
        if self.peek()? == '(' {
            self.take('(')?;
            while self.peek()? != ')' {
                records.push(self.record()?);
            }
            self.take(')')?;
        } else {
            records.push(self.record()?);
        }
        self.peek().is_none().then_some((number, records))
    }

    fn record(&mut self) -> Option<Record> {
        let keyword = self.keyword()?;
        let values = self.values()?;
        Some(Record { keyword, values })
    }

    fn values(&mut self) -> Option<Vec<Value>> {
        self.take('(')?;
        self.depth += 1;
        if self.depth > NESTING {
            return None;
        }
        let mut values = Vec::new();
        if self.peek()? != ')' {
            values.push(self.value()?);
            while self.peek()? == ',' {
                self.take(',')?;
                values.push(self.value()?);
            }
        }
        self.take(')')?;
        self.depth -= 1;
        Some(values)
    }

    fn value(&mut self) -> Option<Value> {
        match self.peek()? {
            '#' => {
                self.take('#')?;
                Some(Value::Reference(self.number()?))
            }
            '\'' => self.text().map(Value::Text),
            '.' => {
                self.take('.')?;
                let name = self.keyword()?;
                self.take('.')?;
                Some(Value::Enumeration(format!(".{name}.")))
            }
            '$' => self.take('$').map(|()| Value::Unset),
            '*' => self.take('*').map(|()| Value::Derived),
            '(' => self.values().map(Value::List),
            char if char.is_ascii_digit() || char == '-' || char == '+' => {
                let text = self.while_in(|char| {
                    char.is_ascii_digit() || matches!(char, '-' | '+' | '.' | 'E' | 'e')
                });
                text.parse().ok().map(Value::Number)
            }
            char if char.is_ascii_alphabetic() => {
                let name = self.keyword()?;
                Some(Value::Typed(name, self.values()?))
            }
            _ => None,
        }
    }

    /// A string, each doubled quote in it read as one.
    fn text(&mut self) -> Option<String> {
        self.take('\'')?;
        let mut text = String::new();
        loop {
            let char = *self.chars.get(self.at)?;
            self.at += 1;
            if char == '\'' {
                if self.chars.get(self.at) != Some(&'\'') {
                    return Some(text);
                }
                self.at += 1;
            }
            text.push(char);
        }
    }
}
