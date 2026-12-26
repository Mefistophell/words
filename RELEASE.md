This maintenance release removes an obsolete development script from the source repository. The commands, dictionaries and progress format are unchanged from v0.2.0. If you already use v0.2.0, upgrading is optional.

## Try it

Practice offline with **2,330 Swedish → English entries** (`sv`) or **3,738 English → Russian entries** (`en`). Each entry includes an example.

Download the archive for your system and extract it. Open a terminal in the extracted folder and start with five words.

- **macOS** (Apple silicon or Intel) and **Linux** (x86-64) users can run `./words sv --limit 5`.
- **Windows** (x86-64) users can run `.\words.exe sv --limit 5` in PowerShell.

Press **Space** to reveal, **1–4** to rate your recall, and **q** to quit. Words saves each grade locally. Use `en` instead of `sv` to practice English.

## Bring your own words

Start with one dictionary. Run `./words sv_mine add` and enter `pendeltåg,commuter train,Jag tar ett pendeltåg till jobbet.` to create a personal dictionary. Practice it with `./words sv_mine` or mix it with the built-in dictionary using `./words sv,sv_mine --limit 5`. On Windows, use `.\words.exe` in place of `./words`.

Mixed sessions share one limit and prioritize due reviews. Each dictionary keeps its own progress. You can also search multiple dictionaries and see statistics for each one.

**Upgrading from v0.1.x?** Back up `dict/` and `progress/` before upgrading. Existing local CSVs take precedence over the built-in dictionaries. Progress carries over for unchanged word and translation pairs.

## Verify your download

Verify an archive or executable with `gh attestation verify <file> --repo Mefistophell/words`. The release includes signed GitHub build provenance and SHA-256 checksums. Apple Developer ID and Windows Authenticode signatures are unavailable. See the [README](https://github.com/Mefistophell/words#words) for installation from source, custom dictionaries and backups.

The source code and documentation are MIT licensed. Dictionary data, including both embedded dictionaries, is excluded. Each archive contains LICENSE and NOTICE.txt.
