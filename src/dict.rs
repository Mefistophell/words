use crate::{
    db::History,
    driver::{self, Card},
};
use std::{error::Error, fs, io};

#[derive(Default)]
pub struct Dict {
    pub name: String,
    pub cards: Vec<Card>,
    pub history: History,
    pub progress: String,
    // Keep the exclusive lock until the last grade is saved.
    pub(crate) _lock: Option<fs::File>,
}

pub fn lock(name: &str) -> io::Result<fs::File> {
    fs::create_dir_all("progress")?;
    let file = fs::File::create(format!("progress/{name}.json.lock"))?;
    file.try_lock().map_err(|_| {
        io::Error::other(format!(
            "Dictionary '{name}' is busy. Close the other session first."
        ))
    })?;
    Ok(file)
}

pub fn source(name: &str, create: bool) -> io::Result<String> {
    let path = format!("dict/{name}.csv");
    match fs::read_to_string(&path) {
        Ok(source) => Ok(source),
        Err(e) if e.kind() == io::ErrorKind::NotFound => match name {
            "sv" => Ok(include_str!("../dict/sv.csv").to_owned()),
            "en" => Ok(include_str!("../dict/en.csv").to_owned()),
            _ if create => Ok(String::new()),
            _ => Err(io::Error::new(
                e.kind(),
                format!("Missing {path}. Create it with 'words {name} add'."),
            )),
        },
        Err(e) => Err(io::Error::new(e.kind(), format!("{path}: {e}"))),
    }
}

pub fn parse(name: &str, source: &str) -> io::Result<Vec<Card>> {
    driver::parse(source).map_err(|e| io::Error::new(e.kind(), format!("dict/{name}.csv: {e}")))
}

impl Dict {
    pub fn open(name: &str, action: &str) -> Result<Self, Box<dyn Error>> {
        let _lock = match action {
            "stats" | "find" => None,
            _ => Some(lock(name)?),
        };
        let cards = parse(name, &source(name, false)?)?;
        let progress = format!("progress/{name}.json");
        let history = if action == "find" {
            History::default()
        } else {
            History::load(&progress, &cards)?
        };
        Ok(Self {
            name: name.to_owned(),
            cards,
            history,
            progress,
            _lock,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn words(s: &str) -> Vec<String> {
        s.split(|ch: char| !ch.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase)
            .collect()
    }

    #[test]
    fn built_in_dicts_have_unique_complete_cards_with_usage_examples() {
        for (name, data) in [
            ("sv", include_str!("../dict/sv.csv")),
            ("en", include_str!("../dict/en.csv")),
        ] {
            let cards = parse(name, data).unwrap();
            let mut seen = HashSet::new();
            assert!(!cards.is_empty());
            for card in cards {
                let item = card.item;
                let label = format!("{name}: {}", item.word);
                assert!(seen.insert(item.word.to_lowercase()), "Duplicate {}", label);
                assert!(
                    !item.translation.trim().is_empty(),
                    "Missing translation for {}",
                    label
                );
                assert_eq!(
                    (item.frequency, item.learned),
                    (0, 0),
                    "Legacy grades for {label}"
                );
                let term = words(&item.word);
                let usage = words(item.context.split(" / ").next().unwrap());
                assert!(
                    !term.is_empty()
                        && usage.len() > term.len()
                        && usage.windows(term.len()).any(|phrase| phrase == term),
                    "Missing usage for {label}: {}",
                    item.context
                );
            }
        }
    }
}
