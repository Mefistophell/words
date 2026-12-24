use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

struct Deck(PathBuf);
impl Deck {
    fn new(source: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("words-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("dict")).unwrap();
        fs::write(dir.join("dict/test.csv"), source).unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str], input: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_words"))
            .current_dir(&self.0)
            .arg("test")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    }
    fn progress(&self) -> serde_json::Value {
        serde_json::from_slice(&fs::read(self.0.join("progress/test.json")).unwrap()).unwrap()
    }
}
impl Drop for Deck {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn legacy_progress_survives_without_rewriting_source() {
    let source = "igen,again,Try again, please,4,0\nö,island,,0,1\n";
    let deck = Deck::new(source);
    deck.run(&["get"], "/\n/\n");
    assert_eq!(
        fs::read_to_string(deck.0.join("dict/test.csv")).unwrap(),
        source
    );
    let progress = deck.progress();
    let sides = &progress["cards"]["1:igen,again"]["sides"];
    assert_eq!(sides[0]["recalls"], 5);
    assert!(sides[1]["due"].is_string());
    assert!(deck.run(&[], "").contains("Reviewed 0"));
    assert!(deck.run(&["--reverse"], " \n3\n").contains("word: again"));
    assert_eq!(
        deck.progress()["cards"]["1:igen,again"]["sides"][1]["recalls"],
        1
    );
    assert!(deck.run(&["stats"], "").contains("Mastered 1 · Learning 1"));
}

#[test]
fn retry_and_stats_survive_restart() {
    let deck = Deck::new("igen,again,,2,0\n");
    let output = deck.run(&[], " \n1\n \n3\n");
    assert_eq!(output.matches("retry:").count(), 1);
    let stats = deck.run(&["stats"], "");
    assert!(stats.contains("Streak 1 day · Accuracy 50%"));
    assert!(stats.contains("igen — again   1 missed"));
    assert!(deck.run(&["--hard"], "/\ndel\n").contains("word: igen"));
    assert!(deck.run(&["--hard"], "").contains("Reviewed 0"));
}

#[test]
fn bounded_retry_and_eof() {
    let deck = Deck::new("a,b,");
    deck.run(&["get"], "/\n");
    assert!(!deck.0.join("progress/test.json").exists());
    let output = deck.run(&[], "\n\n");
    assert_eq!(output.matches("retry:").count(), 1);
    assert!(output.contains("Reviewed 2"));
}

#[test]
fn add_find_limit_and_new() {
    let deck = Deck::new("a,b,,2,0\nc,d,");
    deck.run(&["add"], "Igen,Again,Try again, please\n");
    assert!(deck
        .run(&["find", "IGEN"], "")
        .contains("igen — again [Try again, please]"));
    let output = deck.run(&["--new", "--limit", "1"], " \n4\n");
    assert!(!output.contains("word: a\n"));
    assert!(output.contains("Reviewed 1"));
}

#[test]
fn retry_follows_three_intervening_prompts() {
    let deck = Deck::new("a,b,\nc,d,\ne,f,\ng,h,\ni,j,");
    let output = deck.run(&[], "\n/\n3\n/\n3\n/\n3\nq\n");
    let before_retry = output.split_once("retry:").unwrap().0;
    assert_eq!(before_retry.matches("word:").count(), 4);
}

#[test]
fn invalid_progress_is_preserved() {
    let deck = Deck::new("a,b,");
    fs::create_dir(deck.0.join("progress")).unwrap();
    let path = deck.0.join("progress/test.json");
    fs::write(&path, "{").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_words"))
        .current_dir(&deck.0)
        .arg("test")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "{");
}

#[test]
fn installed_deck_and_progress_work_across_directories() {
    let deck = Deck::new("local,only,");
    let home = deck.0.join("data");
    let run = |cwd: &std::path::Path, args: &[&str], input: &str| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_words"))
            .current_dir(cwd)
            .env("WORDS_HOME", &home)
            .arg("sv")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(result.status.success());
        String::from_utf8(result.stdout).unwrap()
    };
    assert!(run(&deck.0, &["stats"], "").contains("Unseen 2179"));
    run(&deck.0, &["--limit", "1"], "/\n3\n");
    assert!(run(&home, &["stats"], "").contains("Learning 1"));
    run(&home, &["add"], "testord,test word,\n");
    assert!(run(&deck.0, &["stats"], "").contains("2180 entries"));
    assert!(run(&deck.0, &["find", "kaffe"], "").contains("Jag vill ha kaffe."));
}
