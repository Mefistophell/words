use crate::{
    config::Config,
    db::{Direction, History, Progress, Totals},
    driver::Card,
};
use chrono::{Days, NaiveDate};
use rand::seq::SliceRandom;
use std::cmp::Reverse;
use words::LEARNED;

const TARGET: u8 = LEARNED as u8;

impl Direction {
    fn difficulty(&self) -> u64 {
        self.misses * 2 + self.hard
    }
    fn started(&self) -> bool {
        self.due.is_some() || self.recalls > 0
    }
    fn ready(&self, today: NaiveDate) -> bool {
        self.recalls < TARGET && self.due.is_none_or(|date| date <= today)
    }
}

impl Progress {
    fn mastered(&self) -> bool {
        self.retired || self.sides.iter().all(|side| side.recalls >= TARGET)
    }

    fn next_side(&self, today: NaiveDate) -> Option<usize> {
        self.sides
            .iter()
            .enumerate()
            .filter(|(i, side)| {
                side.ready(today) && (*i == 0 || side.started() || self.sides[0].recalls >= TARGET)
            })
            .min_by_key(|(_, side)| side.due)
            .map(|(i, _)| i)
    }

    fn hardest(&self) -> usize {
        usize::from(self.sides[1].difficulty() > self.sides[0].difficulty())
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Grade {
    Forgot,
    Hard,
    Good,
    Easy,
    Retire,
}

pub fn grade(
    history: &mut History,
    id: &str,
    side: usize,
    grade: Grade,
    retry: bool,
    today: NaiveDate,
) {
    let progress = history.cards.entry(id.to_owned()).or_default();
    if grade == Grade::Retire {
        progress.retired = true;
        return;
    }
    let totals = history.days.entry(today).or_default();
    totals.attempts += 1;
    let current = &mut progress.sides[side];
    // A same-session retry measures recall but keeps tomorrow's review.
    if retry {
        if grade == Grade::Forgot {
            current.misses += 1;
        } else {
            totals.correct += 1;
        }
        return;
    }
    let days = if grade == Grade::Forgot {
        current.misses += 1;
        current.recalls = current.recalls.saturating_sub(1);
        1
    } else {
        totals.correct += 1;
        current.recalls = (current.recalls + 1).min(TARGET);
        let interval = [1, 3, 7, 14, 1][current.recalls as usize - 1];
        match grade {
            Grade::Hard => {
                current.hard += 1;
                1
            }
            Grade::Easy => interval * 2,
            _ => interval,
        }
    };
    current.due = Some(today + Days::new(days));
    if side == 0 && current.recalls == TARGET && !progress.sides[1].started() {
        progress.sides[1].due = Some(today + Days::new(1));
    }
}

pub struct Prompt {
    pub dict: usize,
    pub index: usize,
    pub side: usize,
    pub retry: bool,
}

pub fn session(dicts: &[crate::dict::Dict], options: &Config, today: NaiveDate) -> Vec<Prompt> {
    let mut queue = Vec::new();
    let empty = Progress::default();
    for (dict, source) in dicts.iter().enumerate() {
        let history = &source.history;
        for (index, card) in source.cards.iter().enumerate() {
            let progress = history.cards.get(&card.id).unwrap_or(&empty);
            if card.item.translation.is_empty() || progress.retired {
                continue;
            }
            let side = if options.reverse {
                1
            } else if options.hard {
                progress.hardest()
            } else if let Some(side) = progress.next_side(today) {
                side
            } else {
                continue;
            };
            let state = &progress.sides[side];
            if options.new
                && (state.started() || (!options.reverse && history.cards.contains_key(&card.id)))
                || options.hard && state.difficulty() == 0
            {
                continue;
            }
            let priority = if options.hard { state.difficulty() } else { 0 };
            queue.push((
                (Reverse(priority), !state.started(), state.due),
                Prompt {
                    dict,
                    index,
                    side,
                    retry: false,
                },
            ));
        }
    }
    queue.shuffle(&mut rand::thread_rng());
    // Interleave equally ranked cards so small personal dictionaries get practice too.
    let mut ranks = std::collections::HashMap::new();
    let mut queue: Vec<_> = queue
        .into_iter()
        .map(|(key, prompt)| {
            let rank = ranks.entry((key, prompt.dict)).or_insert(0usize);
            *rank += 1;
            ((key, *rank), prompt)
        })
        .collect();

    queue.sort_by_key(|(key, _)| *key);
    let mut seen = std::collections::HashSet::new();
    queue
        .into_iter()
        .filter(|(_, prompt)| {
            dicts.len() == 1 || seen.insert(&dicts[prompt.dict].cards[prompt.index].id)
        })
        .take(options.limit)
        .map(|(_, prompt)| prompt)
        .collect()
}

fn accuracy(totals: &Totals) -> String {
    if totals.attempts == 0 {
        return "—".into();
    }
    format!(
        "{:.0}%",
        100.0 * totals.correct as f64 / totals.attempts as f64
    )
}

pub fn stats(cards: &[Card], history: &History, today: NaiveDate) {
    let mut mastered = 0;
    let mut learning = 0;
    let mut unseen = 0;
    let mut due = 0;
    let mut incomplete = 0;
    let mut difficult = Vec::new();
    for card in cards {
        if card.item.translation.is_empty() {
            incomplete += 1;
            continue;
        }
        let Some(progress) = history.cards.get(&card.id) else {
            unseen += 1;
            continue;
        };
        if progress.mastered() {
            mastered += 1;
            continue;
        }
        learning += 1;
        if progress.next_side(today).is_some() {
            due += 1;
        }
        let side = &progress.sides[progress.hardest()];
        if side.difficulty() > 0 {
            difficult.push((Reverse(side.difficulty()), card, side));
        }
    }
    let mut day = today;
    if !history.days.contains_key(&day) {
        day -= chrono::Duration::days(1);
    }
    let mut streak = 0;
    while history.days.contains_key(&day) {
        streak += 1;
        day -= chrono::Duration::days(1);
    }
    let mut total = Totals::default();
    for counts in history.days.values() {
        total.attempts += counts.attempts;
        total.correct += counts.correct;
    }
    println!("{} entries · {} incomplete", cards.len(), incomplete);
    println!(
        "Mastered {} · Learning {} · Unseen {}",
        mastered, learning, unseen
    );
    println!(
        "Due today {} · Streak {} day{} · Accuracy {} ({} attempt{})",
        due,
        streak,
        if streak == 1 { "" } else { "s" },
        accuracy(&total),
        total.attempts,
        if total.attempts == 1 { "" } else { "s" }
    );
    for (date, counts) in history.days.iter().rev().take(7) {
        println!(
            "{}   {:>4}   {}/{}",
            date,
            accuracy(counts),
            counts.correct,
            counts.attempts
        );
    }
    difficult.sort_by_key(|entry| entry.0);
    if !difficult.is_empty() {
        println!("Difficult words");
    }
    for (_, card, side) in difficult.into_iter().take(10) {
        println!(
            "{} — {}   {} missed · {} hard",
            card.item.word, card.item.translation, side.misses, side.hard
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driver::parse;
    #[test]
    fn intervals_flip_and_mastery() {
        let mut history = History::default();
        let mut day = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        for side in 0..2 {
            for days in [1, 3, 7, 14, 1] {
                grade(&mut history, "a", side, Grade::Good, false, day);
                let progress = &history.cards["a"];
                assert_eq!(progress.next_side(day), None);
                day += chrono::Duration::days(days);
                assert_eq!(progress.sides[side].due, Some(day));
                if !progress.mastered() {
                    assert_eq!(
                        progress.next_side(day),
                        Some(if progress.sides[side].recalls == 5 {
                            1
                        } else {
                            side
                        })
                    );
                }
            }
        }
        assert!(history.cards["a"].mastered());
    }

    #[test]
    fn ratings_and_retry_schedule() {
        let mut history = History::default();
        let day = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        for rating in [Grade::Good, Grade::Hard, Grade::Easy, Grade::Forgot] {
            grade(&mut history, "a", 0, rating, false, day);
            let delay = if rating == Grade::Easy { 14 } else { 1 };
            assert_eq!(
                history.cards["a"].sides[0].due,
                Some(day + Days::new(delay))
            );
        }
        grade(&mut history, "a", 0, Grade::Good, true, day);
        let side = &history.cards["a"].sides[0];
        assert_eq!(side.recalls, 2);
        assert_eq!(side.due, Some(day + Days::new(1)));
        assert_eq!(history.days[&day].correct, 4);
    }

    #[test]
    fn due_before_unseen_and_skip_incomplete() {
        let cards = parse("a,b,\nc,d,\ne,,").unwrap();
        let mut history = History::default();
        let day = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        grade(&mut history, &cards[1].id, 0, Grade::Good, false, day);
        let options = Config {
            limit: 20,
            ..Config::default()
        };
        let dicts = [crate::dict::Dict {
            cards,
            history,
            ..Default::default()
        }];
        assert_eq!(session(&dicts, &options, day).len(), 1);
        let queue = session(&dicts, &options, day + Days::new(1));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue[0].index, 1);
    }
}
