use crate::driver::{self, Card};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::{fs, io};

#[derive(Default, Serialize, Deserialize)]
pub struct Direction {
    pub recalls: u8,
    pub due: Option<NaiveDate>,
    pub misses: u64,
    pub hard: u64,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Progress {
    pub sides: [Direction; 2],
    pub retired: bool,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Totals {
    pub attempts: u64,
    pub correct: u64,
}

#[derive(Default, Serialize, Deserialize)]
pub struct History {
    pub cards: BTreeMap<String, Progress>,
    pub days: BTreeMap<NaiveDate, Totals>,
}

impl History {
    pub fn load(path: &str, cards: &[Card]) -> io::Result<Self> {
        let mut history: Self = match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
                io::Error::new(io::ErrorKind::InvalidData, format!("{}: {}", path, e))
            })?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e),
        };
        for card in cards {
            if card.item.frequency > 0 || card.item.learned != 0 {
                history.cards.entry(card.id.clone()).or_insert_with(|| {
                    let mut progress = Progress::default();
                    progress.sides[0].recalls = card.item.frequency as u8;
                    progress.retired = card.item.learned != 0;
                    progress
                });
            }
        }
        Ok(history)
    }

    pub fn save(&self, path: &str) -> io::Result<()> {
        driver::save(path, &serde_json::to_vec_pretty(self)?)
    }
}
