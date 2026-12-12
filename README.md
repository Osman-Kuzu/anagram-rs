# anagram-rs
This command-line tool groups distinct words in a local text file by their anagrams.
## What it does
It splits file contents on whitespace and commas, lowercases tokens, strips simple surrounding punctuation, removes duplicate normalized words, and prints groups of matching sorted letters in a stable order.
## Quick start
```
cargo run --quiet -- sample.txt
```
```
enlist,listen,silent
```
Each output line is one anagram group found in the local sample file.
## Tests
```
cargo test -j 1
```
Rust standard library only.
## Roadmap
Further work is tracked in [ROADMAP.md](ROADMAP.md), including support for reading multiple files.
