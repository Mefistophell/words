# Words

**Learn vocabulary in your terminal, a few cards at a time.** Words comes with 2,179 Swedish–English flashcards. It remembers what you missed, schedules reviews and saves each answer locally. No account or internet connection is needed to study.

[Download Words](https://github.com/Mefistophell/words/releases/latest) · [Make your own deck](#make-your-own-deck) · [Report a problem](https://github.com/Mefistophell/words/issues)

```text
sv   1/5

  word: kaffe

[Space] Reveal   [Enter] Forgot   [q] Quit

  kaffe — coffee
  Jag vill ha kaffe. / I would like coffee.

[1] Forgot   [2] Hard   [3] Good   [4] Easy   [d] Retire   [q] Quit
```

## Start with five cards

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

With [Rust](https://rustup.rs/) 1.89 or newer and Git installed, run

```sh
cargo install --locked --git https://github.com/Mefistophell/words.git --tag v0.1.4 words
words sv --limit 5
```

From a clone, use `cargo run --locked -- sv --limit 5` or `./words sv --limit 5` on macOS and Linux. The launcher builds the current release binary with Cargo.

## Practice

Think of the translation, press **Space** to reveal it, then grade your recall. Some cards include an example sentence. Press **q** to quit at any time. Words saves every grade immediately.

| Key | Grade | What happens next |
| --- | --- | --- |
| **1** or **Enter** | Forgot | Retry once after up to three other cards, then review tomorrow |
| **2** | Hard | Review tomorrow |
| **3** | Good | Review in 1, 3, 7 or 14 days as you progress |
| **4** | Easy | Double the Good interval |

Hard, Good and Easy advance one level. A miss costs one level. After five levels, Words starts asking for the translation in reverse the next day. Complete both directions to master a card. Press **d** after revealing to retire a card permanently from practice.

```sh
words sv                  # Up to 20 cards, due reviews first
words sv --new --limit 5  # Five unseen cards
words sv --hard           # Focus on previous misses and Hard ratings
words sv --reverse        # See English first
words sv find kaffe       # Look up a Swedish word
words sv stats            # Check reviews, streak and accuracy
```

Each session fills spare places with new cards. Retries count toward accuracy and keep tomorrow’s review. Reverse and hard practice can bring reviews forward. Dates follow your local calendar.

## Make your own deck

Run `words travel add` and enter one line when prompted.

```text
biljett,ticket,En biljett till Malmö tack.
```

Start practicing with `words travel`. To import more cards, edit `dict/travel.csv` in your data directory. Use UTF-8, one card per line, without a header. Keep commas out of the first two fields. Quote examples that contain commas and keep the final comma when there is no example.

```csv
biljett,ticket,En biljett till Malmö tack.
tåg,train,
volym,volume,"Sänk volymen, tack."
```

## Progress and backups

Words chooses the data directory in this order.

1. The directory you set in `WORDS_HOME`.
2. The current directory if it contains a `dict/` folder, including a source checkout.
3. `.words` in your home directory.

Back up **both** `dict/` and `progress/`. Your review history lives in `progress/<deck>.json`. The built-in Swedish deck works without a CSV. Adding a Swedish card creates an editable copy that takes precedence over future bundled versions.

Words identifies cards by word and translation. Editing an example or reordering unique cards preserves progress. Changing either term starts a new card. Identical pairs are numbered in file order. Older five-column decks still work and their saved counts seed missing progress.

## Contribute

Found a translation that could be better? [Open an issue](https://github.com/Mefistophell/words/issues/new) with the word, the current translation and your suggested correction. For code changes, run `cargo fmt --check` and `cargo test --locked` before submitting a pull request.

## License

The Words source code and documentation are available under the [MIT License](LICENSE). The dictionaries, including the Swedish deck bundled in the executable, are separate. See the [dictionary notice](NOTICE.txt) for scope.
