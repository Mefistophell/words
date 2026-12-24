use chrono::Local;
use config::Config;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use db::History;
use driver::Card;
use practice::Grade;
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    process,
};

mod config;
mod db;
mod driver;
mod practice;

fn main() {
    if let Err(error) = run() {
        eprintln!("{}", error);
        process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    if matches!(env::args().nth(1).as_deref(), Some("-V" | "--version")) {
        println!("words {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if env::args().len() == 1 || env::args().any(|arg| matches!(arg.as_str(), "-h" | "--help")) {
        println!("Words · Offline vocabulary practice\n\nTry: words sv --limit 5\n\nwords <dictionary> [get] [--limit N] [--new | --hard] [--reverse]\nwords <dictionary> stats | add | find [word]\n\nUse WORDS_HOME to choose a data directory.");
        return Ok(());
    }
    let options = Config::parse(env::args().skip(1))?;
    // Keep existing project decks usable while sharing installed progress across directories.
    if let Some(home) = env::var_os("WORDS_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            if std::path::Path::new("dict").is_dir() {
                None
            } else {
                env::home_dir().map(|home| home.join(".words"))
            }
        })
    {
        fs::create_dir_all(&home)?;
        env::set_current_dir(home)?;
    }
    let filename = format!("dict/{}.csv", options.language);
    let path = format!("progress/{}.json", options.language);
    let _lock = if matches!(options.action.as_str(), "stats" | "find") {
        None
    } else {
        fs::create_dir_all("progress")?;
        let file = fs::File::create(format!("{}.lock", path))?;
        file.try_lock()
            .map_err(|_| "Dictionary is busy. Close the other session first.")?;
        Some(file)
    };
    if options.action == "add" {
        fs::create_dir_all("dict")?;
    }
    let mut source = match fs::read_to_string(&filename) {
        Ok(source) => source,
        Err(e) if options.language == "sv" && e.kind() == io::ErrorKind::NotFound => {
            include_str!("../dict/sv.csv").to_owned()
        }
        Err(e) if options.action == "add" && e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{}: {}", filename, e).into()),
    };
    let cards = driver::parse(&source)?;
    match options.action.as_str() {
        "add" => {
            println!("word,translation,context");
            let Some(line) = line()? else { return Ok(()) };
            let (word, translation, context) = driver::fields(&line)
                .filter(|(_, t, _)| !t.is_empty())
                .ok_or("Expected word,translation,context")?;
            if cards
                .iter()
                .any(|c| c.item.word.to_lowercase() == word.to_lowercase())
            {
                return Err("Word exists".into());
            }
            if !source.is_empty() && !source.ends_with('\n') {
                source.push('\n');
            }
            let example = if context.contains([',', '"']) {
                format!("\"{}\"", context.replace('"', "\"\""))
            } else {
                context.to_owned()
            };
            source.push_str(&format!(
                "{},{},{}\n",
                word.to_lowercase(),
                translation.to_lowercase(),
                example
            ));
            driver::save(&filename, source.as_bytes())?;
            println!("Added {}", word);
        }
        "find" => {
            let query = match options.query {
                Some(q) => q,
                None => {
                    println!("Word?");
                    let Some(q) = line()? else { return Ok(()) };
                    q
                }
            };
            let mut found = false;
            for card in &cards {
                if card.item.word.to_lowercase() == query.to_lowercase() {
                    println!(
                        "{} — {} [{}]",
                        card.item.word, card.item.translation, card.item.context
                    );
                    found = true;
                }
            }
            if !found {
                println!("The word '{}' does not exist", query);
            }
        }
        _ => {
            let mut history = History::load(&path, &cards)?;
            if options.action == "stats" {
                practice::stats(&cards, &history, Local::now().date_naive());
            } else {
                study(&options, &cards, &mut history, &path)?;
            }
        }
    }
    Ok(())
}

fn line() -> io::Result<Option<String>> {
    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    }
    Ok(Some(input.trim_end_matches(['\r', '\n']).to_string()))
}

struct RawMode;
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

fn key(interactive: bool) -> io::Result<String> {
    if !interactive {
        return Ok(line()?.unwrap_or_else(|| "q".into()));
    }
    io::stdout().flush()?;
    terminal::enable_raw_mode()?;
    let _guard = RawMode;
    loop {
        if let Event::Key(event) = event::read()? {
            if event.kind != KeyEventKind::Press {
                continue;
            }
            match event.code {
                KeyCode::Esc => return Ok("q".into()),
                KeyCode::Char('c' | 'd') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                    return Ok("q".into())
                }
                KeyCode::Char(ch) => return Ok(ch.to_string()),
                KeyCode::Enter => return Ok(String::new()),
                _ => {}
            }
        }
    }
}

fn study(options: &Config, cards: &[Card], history: &mut History, path: &str) -> io::Result<()> {
    let mut prompts = practice::session(cards, history, options, Local::now().date_naive());
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    if prompts.is_empty() {
        println!("No cards available for this session.");
    }
    let mut completed = 0;
    let mut correct = 0;
    'session: while completed < prompts.len() {
        let prompt = &prompts[completed];
        let card = &cards[prompt.index];
        let item = &card.item;
        let (question, answer) = if prompt.side == 0 {
            (&item.word, &item.translation)
        } else {
            (&item.translation, &item.word)
        };
        if interactive {
            let filled = 24 * completed / prompts.len();
            println!(
                "\x1b[2J\x1b[H\x1b[36m{}{}\x1b[0m",
                "━".repeat(filled),
                "─".repeat(24 - filled)
            );
        }
        let label = if prompt.retry { "retry" } else { "word" };
        println!(
            "{}   {}/{}\n\n  {}: {}\n\n[Space] Reveal   [Enter] Forgot   [q] Quit",
            options.language,
            completed + 1,
            prompts.len(),
            label,
            question
        );
        let reveal = loop {
            match key(interactive)?.as_str() {
                "q" => break 'session,
                " " | "/" => break true,
                "" => break false,
                _ => {}
            }
        };
        println!("\n  {} — {}", question, answer);
        if !item.context.is_empty() {
            println!("  {}", item.context);
        }
        let grade = if reveal {
            println!("\n[1] Forgot   [2] Hard   [3] Good   [4] Easy   [d] Retire   [q] Quit");
            loop {
                match key(interactive)?.as_str() {
                    "1" | "" => break Grade::Forgot,
                    "2" => break Grade::Hard,
                    "3" | "/" => break Grade::Good,
                    "4" => break Grade::Easy,
                    "d" | "del" => break Grade::Retire,
                    "q" => break 'session,
                    _ => {}
                }
            }
        } else {
            Grade::Forgot
        };
        practice::grade(
            history,
            &card.id,
            prompt.side,
            grade,
            prompt.retry,
            Local::now().date_naive(),
        );
        history.save(path)?;
        completed += 1;
        if matches!(grade, Grade::Hard | Grade::Good | Grade::Easy) {
            correct += 1;
        }
        if grade == Grade::Forgot && !prompt.retry {
            prompts.insert(
                (completed + 3).min(prompts.len()),
                practice::Prompt {
                    index: prompt.index,
                    side: prompt.side,
                    retry: true,
                },
            );
        }
        if interactive && !reveal {
            println!("[Space] Continue");
            if key(true)? == "q" {
                break;
            }
        }
    }
    summary(completed, correct);
    Ok(())
}

fn summary(completed: usize, correct: usize) {
    println!("Reviewed {} · Recalled {}", completed, correct);
}
