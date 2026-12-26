# Words

**Learn vocabulary in your terminal, a few words at a time.** Use a built-in dictionary or make your own in any language. Words remembers what you missed, schedules reviews and saves each answer locally. No account or internet connection is needed to study.

[Download Words](https://github.com/Mefistophell/words/releases/latest) · [Make your own dictionary](#make-your-own-dictionary) · [Report a problem](https://github.com/Mefistophell/words/issues)

```text
sv   1/5

  word: kaffe

[Space] Reveal   [Enter] Forgot   [q] Quit

  kaffe — coffee
  Jag vill ha kaffe. / I would like coffee.

[1] Forgot   [2] Hard   [3] Good   [4] Easy   [d] Retire   [q] Quit
```

## Start with five words

**Start with one dictionary.** Use `sv` for Swedish → English (2,330 entries) or `en` for English → Russian (3,738 entries). Each entry includes an example sentence or phrase. You can also [make your own dictionary](#make-your-own-dictionary).

Download and extract the [latest release](https://github.com/Mefistophell/words/releases/latest). Open a terminal in the extracted folder.

| System | Archive | First session |
| --- | --- | --- |
| macOS, Apple silicon or Intel | `words-macos-universal.tar.gz` | `./words sv --limit 5` |
| Linux, x86-64 | `words-linux-x86_64.tar.gz` | `./words sv --limit 5` |
| Windows, x86-64 | `words-windows-x86_64.zip` | `.\words.exe sv --limit 5` |

To run `words` from anywhere, place the executable in a folder on your `PATH`.

### Verify a download

Starting with v0.1.3, the release workflow signs a build attestation for each archive, the executable inside it and the checksum list. With [GitHub CLI](https://cli.github.com/) installed and signed in, run this command in the download folder. Substitute your archive name or the path to the extracted executable.

```sh
gh attestation verify words-macos-universal.tar.gz --repo Mefistophell/words
```

The [attestation](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) links the file to the GitHub workflow that built it. Each release includes the signed bundle in `provenance.jsonl` and archive checksums in `SHA256SUMS`. The binaries lack Apple Developer ID and Windows Authenticode signatures, so macOS or Windows may display a warning. You can also build from source.

### Install from source

With [Rust](https://rustup.rs/) 1.89 or newer, run these commands from the project directory.

```sh
cargo install --locked --path .
words sv --limit 5
```

From a clone, use `cargo run --locked -- sv --limit 5` or `./words sv --limit 5` on macOS and Linux. The launcher builds the current release binary with Cargo.

## Practice

Think of the translation, press **Space** to reveal it, then grade your recall. The example appears with the translation when available. Press **q** to quit at any time. Words saves every grade immediately.

| Key | Grade | What happens next |
| --- | --- | --- |
| **1** or **Enter** | Forgot | Retry once after up to three other words, then review tomorrow |
| **2** | Hard | Review tomorrow |
| **3** | Good | Review in 1, 3, 7 or 14 days as you progress |
| **4** | Easy | Double the Good interval |

Hard, Good and Easy advance one level. A miss costs one level. After five levels, Words starts asking for the translation in reverse the next day. Complete both directions to master a word. Press **d** after revealing to retire a word permanently from practice.

```sh
words sv                  # Swedish → English, up to 20 words
words en                  # English → Russian, due reviews first
words sv --new --limit 5  # Five unseen words
words sv --hard           # Focus on previous misses and Hard ratings
words sv --reverse        # See English first
words sv find kaffe       # Look up a Swedish word
words sv stats            # Check reviews, streak and accuracy
```

Each session fills spare places with new words. Retries count toward accuracy and keep tomorrow’s review. Reverse and hard practice can bring reviews forward. Dates follow your local calendar.

## Make your own dictionary

To create `sv_mine`, run `words sv_mine add`. Enter one line at the prompt.

```text
pendeltåg,commuter train,Jag tar ett pendeltåg till jobbet.
```

Repeat the command to add another word. Practice just your own words with `words sv_mine`. Your first word creates `dict/sv_mine.csv` in your [data directory](#progress-and-backups). Personal CSVs in this checkout are ignored by Git by default.

You can also create a dictionary in a text editor. Save `dict/sv_new2.csv` as UTF-8, one entry per line, without a header.

```csv
biljettautomat,ticket machine,Var finns en biljettautomat?
avgång,departure,
platsbiljett,seat reservation,"En platsbiljett, tack."
```

Use the columns `word,translation,example`. Keep commas out of the first two fields. Quote examples that contain commas and keep the final comma when there is no example. Use a short name like `sv_mine` without a path or the `.csv` extension.

## Mix dictionaries

To practice several dictionaries together, separate their names with commas.

```sh
words sv,sv_mine,sv_new2 --limit 10
words sv_mine,sv_new2 find pendeltåg
words sv,sv_mine,sv_new2 stats
```

One limit applies to the whole session. Due words come first, and equally ranked words rotate between dictionaries. If the same word and translation appear in several dictionaries, Words asks once. Grades and retries stay with the dictionary shown in the prompt. Search results and statistics are grouped by dictionary.

Use a single name with `add` so Words knows where to save the word. If a selected dictionary is missing, Words stops before practice starts and shows how to create it.

## Progress and backups

Words chooses the data directory in this order.

1. The directory you set in `WORDS_HOME`.
2. The current directory if it contains a `dict/` folder, including a source checkout.
3. `.words` in your home directory.

Back up **both** `dict/` and `progress/`. Your review history lives in `progress/<dictionary>.json`. Both built-in dictionaries work without CSV files. A local `dict/sv.csv` or `dict/en.csv` takes precedence over its bundled version. Adding to a built-in dictionary creates an editable copy if needed. Keep additions in a separate dictionary such as `sv_mine` to pick up future built-in updates automatically.

To share a personal dictionary, send just its CSV. The recipient can put it in their own `dict/` folder and use its filename without `.csv`.

Words identifies each entry by its word and translation. Editing an example or reordering unique entries preserves progress. Changing either term starts a new entry. Identical pairs are numbered in file order. Older five-column dictionaries still work and their saved counts seed missing progress.

## Contribute

Found a translation that could be better? [Open an issue](https://github.com/Mefistophell/words/issues/new) with the word, the current translation and your suggested correction. For code changes, run `cargo fmt --check` and `cargo test --locked` before submitting a pull request.

## License

The Words source code and documentation are available under the [MIT License](LICENSE). The dictionaries, including both dictionaries bundled in the executable, are separate. See the [dictionary notice](NOTICE.txt) for scope.
