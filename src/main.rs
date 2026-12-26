use chrono::Local;
use config::Config;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use dict::Dict;
use practice::Grade;
use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    process,
};

mod config;
mod db;
mod dict;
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
        println!(
            "Words · Offline vocabulary practice

Built in: sv (Swedish → English), en (English → Russian)
Start with one dictionary: words sv --limit 5
Create your own: words sv_mine add
Mix dictionaries: words sv,sv_mine,sv_new2

words <dictionary[,dictionary...]> [get] [--limit N] [--new | --hard] [--reverse]
words <dictionary[,dictionary...]> stats | find [word]
words <dictionary> add

Use WORDS_HOME to choose a data directory."
        );
        return Ok(());
    }
    let options = Config::parse(env::args().skip(1))?;
    // Keep existing project dictionaries usable while sharing installed progress across directories.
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
    if options.action == "add" {
        return add(&options.dictionaries[0]);
    }
    let mut dicts = options
        .dictionaries
        .iter()
        .map(|name| Dict::open(name, &options.action))
        .collect::<Result<Vec<_>, _>>()?;
    match options.action.as_str() {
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
            let query_lower = query.to_lowercase();
            for dict in &dicts {
                for card in &dict.cards {
                    let item = &card.item;
                    if item.word.to_lowercase() == query_lower {
                        if dicts.len() > 1 {
                            print!("[{}] ", dict.name);
                        }
                        print!("{} — {}", item.word, item.translation);
                        if !item.context.is_empty() {
                            print!(" [{}]", item.context);
                        }
                        println!();
                        found = true;
                    }
                }
            }
            if !found {
                println!("The word '{}' does not exist", query);
            }
        }
        "stats" => {
            let today = Local::now().date_naive();
            for dict in &dicts {
                if dicts.len() > 1 {
                    println!("[{}]", dict.name);
                }
                practice::stats(&dict.cards, &dict.history, today);
            }
        }
        _ => study(&options, &mut dicts)?,
    }
    Ok(())
}

fn add(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let _lock = dict::lock(name)?;
    let mut source = dict::source(name, true)?;
    let cards = dict::parse(name, &source)?;
    let filename = format!("dict/{name}.csv");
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
    let example = if context.len() >= 2 && context.starts_with('"') && context.ends_with('"') {
        context.to_owned()
    } else if context.contains([',', '"']) {
        format!("\"{}\"", context.replace('"', "\"\""))
    } else {
        context.to_owned()
    };
    source.push_str(&format!("{},{},{}\n", word, translation, example));
    fs::create_dir_all("dict")?;
    driver::save(&filename, source.as_bytes())?;
    println!("Added {}", word);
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

fn study(options: &Config, dicts: &mut [Dict]) -> io::Result<()> {
    let mut prompts = practice::session(dicts, options, Local::now().date_naive());
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    if prompts.is_empty() {
        println!("No words available for this session.");
    }
    let mut completed = 0;
    let mut correct = 0;
    'session: while completed < prompts.len() {
        let prompt = &prompts[completed];
        let dict = &mut dicts[prompt.dict];
        let card = &dict.cards[prompt.index];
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
            dict.name,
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
            &mut dict.history,
            &card.id,
            prompt.side,
            grade,
            prompt.retry,
            Local::now().date_naive(),
        );
        dict.history.save(&dict.progress)?;
        completed += 1;
        if matches!(grade, Grade::Hard | Grade::Good | Grade::Easy) {
            correct += 1;
        }
        if grade == Grade::Forgot && !prompt.retry {
            prompts.insert(
                (completed + 3).min(prompts.len()),
                practice::Prompt {
                    retry: true,
                    ..*prompt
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
