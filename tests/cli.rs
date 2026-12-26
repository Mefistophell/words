use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

struct Dict(PathBuf);
impl Dict {
    fn new(source: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("words-{}", rand::random::<u64>()));
        fs::create_dir(&dir).unwrap();
        fs::create_dir(dir.join("dict")).unwrap();
        fs::write(dir.join("dict/test.csv"), source).unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str], input: &str) -> String {
        self.run_dicts("test", args, input)
    }
    fn run_dicts(&self, names: &str, args: &[&str], input: &str) -> String {
        let mut child = Command::new(env!("CARGO_BIN_EXE_words"))
            .current_dir(&self.0)
            .env_remove("WORDS_HOME")
            .arg(names)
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
impl Drop for Dict {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn legacy_progress_survives_without_rewriting_source() {
    let source = "igen,again,Try again, please,4,0\nö,island,,0,1\n";
    let dict = Dict::new(source);
    dict.run(&["get"], "/\n/\n");
    assert_eq!(
        fs::read_to_string(dict.0.join("dict/test.csv")).unwrap(),
        source
    );
    let progress = dict.progress();
    let sides = &progress["cards"]["1:igen,again"]["sides"];
    assert_eq!(sides[0]["recalls"], 5);
    assert!(sides[1]["due"].is_string());
    assert!(dict.run(&[], "").contains("Reviewed 0"));
    assert!(dict.run(&["--reverse"], " \n3\n").contains("word: again"));
    assert_eq!(
        dict.progress()["cards"]["1:igen,again"]["sides"][1]["recalls"],
        1
    );
    assert!(dict.run(&["stats"], "").contains("Mastered 1 · Learning 1"));
}

#[test]
fn retry_and_stats_survive_restart() {
    let dict = Dict::new("igen,again,,2,0\n");
    let output = dict.run(&[], " \n1\n \n3\n");
    assert_eq!(output.matches("retry:").count(), 1);
    let stats = dict.run(&["stats"], "");
    assert!(stats.contains("Streak 1 day · Accuracy 50%"));
    assert!(stats.contains("igen — again   1 missed"));
    assert!(dict.run(&["--hard"], "/\ndel\n").contains("word: igen"));
    assert!(dict.run(&["--hard"], "").contains("Reviewed 0"));
}

#[test]
fn bounded_retry_and_eof() {
    let dict = Dict::new("a,b,");
    dict.run(&["get"], "/\n");
    assert!(!dict.0.join("progress/test.json").exists());
    let output = dict.run(&[], "\n\n");
    assert_eq!(output.matches("retry:").count(), 1);
    assert!(output.contains("Reviewed 2"));
}

#[test]
fn add_find_limit_and_new() {
    let dict = Dict::new("a,b,,2,0\nc,d,");
    dict.run(&["add"], "Igen,Again,Try again, please\n");
    assert!(dict
        .run(&["find", "IGEN"], "")
        .contains("Igen — Again [Try again, please]"));
    let output = dict.run(&["--new", "--limit", "1"], " \n4\n");
    assert!(!output.contains("word: a\n"));
    assert!(output.contains("Reviewed 1"));
}

#[test]
fn retry_follows_three_intervening_prompts() {
    let dict = Dict::new("a,b,\nc,d,\ne,f,\ng,h,\ni,j,");
    let output = dict.run(&[], "\n/\n3\n/\n3\n/\n3\nq\n");
    let before_retry = output.split_once("retry:").unwrap().0;
    assert_eq!(before_retry.matches("word:").count(), 4);
}

#[test]
fn invalid_progress_is_preserved() {
    let dict = Dict::new("a,b,");
    fs::create_dir(dict.0.join("progress")).unwrap();
    let path = dict.0.join("progress/test.json");
    fs::write(&path, "{").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_words"))
        .current_dir(&dict.0)
        .env_remove("WORDS_HOME")
        .arg("test")
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert_eq!(fs::read_to_string(path).unwrap(), "{");
}

#[test]
fn installed_dict_and_progress_work_across_directories() {
    let dict = Dict::new("local,only,");
    let home = dict.0.join("data");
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
    let size = include_str!("../dict/sv.csv").lines().count();
    assert!(run(&dict.0, &["stats"], "").contains(&format!("Unseen {size}")));
    run(&dict.0, &["--limit", "1"], "/\n3\n");
    assert!(run(&home, &["stats"], "").contains("Learning 1"));
    run(&home, &["add"], "testord,test word,\n");
    assert!(run(&dict.0, &["stats"], "").contains(&format!("{} entries", size + 1)));
    assert!(run(&dict.0, &["find", "kaffe"], "").contains("Jag vill ha kaffe."));
}

#[test]
fn three_dicts_share_a_limit_and_keep_independent_progress() {
    let dict = Dict::new("one,ett,\ntwo,två,\n");
    dict.run_dicts("sv_mine", &["add"], "flaska,bottle,\"En flaska, tack.\"\n");
    dict.run_dicts("sv_new2", &["add"], "cykelväg,bike path,Ny cykelväg.\n");
    let names = "sv,sv_mine,sv_new2";
    let output = dict.run_dicts(names, &["--new", "--limit", "3"], "/\n3\n/\n3\n/\n3\n");
    assert!(output.contains("Reviewed 3 · Recalled 3"));
    assert!(output.contains("word: flaska"));
    assert!(output.contains("word: cykelväg"));
    assert!(output.contains("En flaska, tack."));
    assert!(!output.contains("\"En flaska"));
    for name in names.split(',') {
        let stats = dict.run_dicts(name, &["stats"], "");
        assert!(stats.contains("Learning 1"));
        assert!(stats.contains("(1 attempt)"));
    }
    assert!(!dict.0.join(format!("progress/{names}.json")).exists());
    let stats = dict.run_dicts(names, &["stats"], "");
    assert_eq!(stats.matches("Learning 1").count(), 3);
    assert!(stats.contains("[sv_mine]"));
}

#[test]
fn mixed_reviews_prioritize_due_and_retry_the_original_dict() {
    let dict = Dict::new("kaffe,coffee,\n");
    fs::write(dict.0.join("dict/extra.csv"), "kaffe,café,,2,0\n").unwrap();
    let output = dict.run_dicts("test,extra", &["--limit", "1"], "\n/\n3\n");
    assert!(output.contains("extra   1/1"));
    assert!(output.contains("retry: kaffe"));
    assert!(output.contains("Reviewed 2 · Recalled 1"));
    assert!(!dict.0.join("progress/test.json").exists());
    let stats = dict.run_dicts("extra", &["stats"], "");
    assert!(stats.contains("50% (2 attempts)"));
    let hard = dict.run_dicts("test,extra", &["--hard"], "q\n");
    assert!(hard.contains("extra   1/1"));
    let reverse = dict.run_dicts("test,extra", &["--reverse"], "/\n3\n/\n3\n");
    assert!(reverse.contains("word: café"));
    assert!(reverse.contains("word: coffee"));
    assert_eq!(
        dict.progress()["cards"]["1:kaffe,coffee"]["sides"][1]["recalls"],
        1
    );
}

#[test]
fn lookup_shows_each_source_and_practice_skips_overlapping_pairs() {
    let dict = Dict::new("kaffe,coffee,First\n");
    fs::write(
        dict.0.join("dict/extra.csv"),
        "\u{feff}kaffe,coffee,Second\n",
    )
    .unwrap();
    let names = "test,extra,test";
    let result = dict.run_dicts(names, &["find", "KAFFE"], "");
    assert_eq!(
        result,
        "[test] kaffe — coffee [First]\n[extra] kaffe — coffee [Second]\n"
    );
    let output = dict.run_dicts(names, &[], "/\n3\n");
    assert!(output.contains("1/1"));
    assert!(output.contains("Reviewed 1"));
    let stats = dict.run_dicts(names, &["stats"], "");
    assert_eq!(stats.matches("Learning 1").count(), 1);
}

#[test]
fn invalid_dict_lists_and_ambiguous_writes_fail_before_practice() {
    let dict = Dict::new("a,b,\n");
    for (names, action, reason) in [
        ("test,missing", "get", "words missing add"),
        ("test,,other", "stats", "Invalid dictionary"),
        ("test,../else", "get", "Invalid dictionary"),
        ("test,other", "add", "Choose one dictionary"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_words"))
            .current_dir(&dict.0)
            .env_remove("WORDS_HOME")
            .args([names, action])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains(reason));
        assert!(output.stdout.is_empty());
    }
    assert_eq!(
        fs::read_to_string(dict.0.join("dict/test.csv")).unwrap(),
        "a,b,\n"
    );
}

#[test]
fn both_embedded_dicts_work_without_local_csv_files() {
    let dict = Dict::new("a,b,\n");
    let stats = dict.run_dicts("sv,en", &["stats"], "");
    assert_eq!(stats.matches("· 0 incomplete").count(), 2);
    assert!(stats.contains(&format!(
        "Unseen {}",
        include_str!("../dict/en.csv").lines().count()
    )));
    assert!(dict
        .run_dicts("en", &["find", "hustle"], "")
        .contains("суета"));
    assert!(dict.run_dicts("sv", &["find", "ö"], "").contains("island"));
    assert!(!dict.0.join("dict/en.csv").exists());
    assert!(!dict.0.join("dict/sv.csv").exists());
}
