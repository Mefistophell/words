use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Error, ErrorKind, Write};
use words::{Item, LEARNED};

pub struct Card {
    pub id: String,
    pub item: Item,
}

pub fn fields(line: &str) -> Option<(&str, &str, &str)> {
    let mut parts = line.splitn(3, ',');
    let word = parts.next()?.trim();
    let translation = parts.next()?.trim();
    let context = parts.next()?;
    if word.is_empty() {
        return None;
    }
    Some((word, translation, context))
}

fn parse_item(line: &str) -> Option<Item> {
    let (word, translation, context) = fields(line)?;
    let mut item = Item::new(word, translation, context);
    // Only the context can contain commas. Quoted examples always use the new format.
    if context.len() >= 2 && context.starts_with('"') && context.ends_with('"') {
        item.context = context[1..context.len() - 1].replace("\"\"", "\"");
    } else if let Some((prefix, flag)) = context.rsplit_once(',') {
        if let Some((example, count)) = prefix.rsplit_once(',') {
            if flag.is_empty() || flag.parse::<i32>().is_ok() {
                item.learned = match flag {
                    "" | "0" => 0,
                    "1" => 1,
                    _ => return None,
                };
                item.frequency = count.parse().ok()?;
                if !(0..LEARNED).contains(&item.frequency) {
                    return None;
                }
                item.context = example.to_owned();
            }
        } else if prefix.is_empty() && flag.parse::<i8>().is_ok() {
            return None;
        }
    }
    Some(item)
}

pub fn parse(content: &str) -> io::Result<Vec<Card>> {
    let mut cards = Vec::new();
    let mut occurrences = HashMap::new();
    for (index, line) in content.trim_start_matches('\u{feff}').lines().enumerate() {
        if line.trim().is_empty() || matches!(line, "=====" | "***Driver***") {
            continue;
        }
        let item = parse_item(line).ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidData,
                format!(
                    "Invalid dictionary row {}. Expected word,translation,context",
                    index + 1
                ),
            )
        })?;
        let pair = format!("{},{}", item.word, item.translation);
        let number = occurrences.entry(pair.clone()).or_insert(0usize);
        *number += 1;
        cards.push(Card {
            id: format!("{}:{}", number, pair),
            item,
        });
    }
    Ok(cards)
}

pub fn save(filename: &str, output: &[u8]) -> io::Result<()> {
    let temporary = format!("{}.{}.tmp", filename, rand::random::<u64>());
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = file
        .write_all(output)
        .and_then(|_| fs::rename(&temporary, filename));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn imports_mixed_dictionaries() {
        let cards = parse("igen,again,Try again, please,3,0\n\n=====\nö,island,,4,1\n***Driver***\na,b,,0,\r\na,b,example\n").unwrap();
        assert_eq!(cards[0].item.context, "Try again, please");
        assert_eq!(cards[1].item.learned, 1);
        assert_eq!(cards[2].item.learned, 0);
        assert_ne!(cards[2].id, cards[3].id);
    }
    #[test]
    fn reports_bad_row_without_panicking() {
        for row in ["a,b,,0", "a,b,,bad,0", "a,b,,5,0", "a,b,,0,2"] {
            let error = parse(&format!("a,b,,0,0\n{}", row)).err().unwrap();
            assert!(error.to_string().contains("row 2"));
        }
    }
}
