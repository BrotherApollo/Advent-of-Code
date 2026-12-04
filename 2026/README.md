# 2026

I'm using this year to practice Rust. Each day lives in its own binary under [rust/src/bin](rust/src/bin/).

| Day | Source | Part 1 | Part 2 |
| --- | --- | --- | --- |
| 01 | [day01.rs](rust/src/bin/day01.rs) | Complete | Complete |
| 02 | [day02.rs](rust/src/bin/day02.rs) | Code present | Code present |
| 03 | [day03.rs](rust/src/bin/day03.rs) | Sample tests | Sample tests |
| 04 | [day04.rs](rust/src/bin/day04.rs) | Complete | Complete |

## Run a day

From the repository root, go to the Rust project and run the day's binary.

```sh
cd 2026/rust
cargo run --bin day03
```

Put your personal input in `inputs/day03.txt`, replacing `03` with the day number for other binaries. The input files are ignored by Git. The checked-in toolchain file selects stable Rust for Windows GNU.

## Run the sample tests

```sh
cargo test --bin day03
cargo test --bin day03 part2_sample_maps
```

The Day 3 samples are embedded in the tests, so running them doesn't require a personal input file.
