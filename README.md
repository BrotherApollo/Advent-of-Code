# Advent of Code

My Advent of Code solutions, experiments, and unfinished attempts. Code lives under `<year>/<language>/`, and browser sketches live under `<year>/p5/dayN/`. Year notes track progress where available.

| Year | Code | Progress |
| --- | --- | --- |
| [2015](2015/) | [Python](2015/python/), [TypeScript](2015/typescript/), [p5.js](2015/p5/) | [Year notes](2015/README.md) |
| [2021](2021/) | [Python](2021/python/) | |
| [2024](2024/) | [Python](2024/python/) | [Year notes](2024/README.md) |
| [2025](2025/) | [Python](2025/python/), [p5.js](2025/p5/) | [Year notes](2025/README.md) |
| [2026](2026/) | [Rust](2026/rust/) | [Progress and setup](2026/README.md) |

## Run locally

- **Rust** — Open [2026/rust](2026/rust/) and use `cargo run --bin day03` or `cargo test --bin day03`. Each day has its own binary under `src/bin/`.
- **Python** — Most scripts expect to run from the repository root with puzzle inputs under the year's `data/` directory. Check the script for the file path it expects.
- **p5.js** — Put your puzzle input in `data.txt` beside the sketch's `index.html`. Run `python -m http.server 8000` in that directory and open `http://localhost:8000`.

Keep personal puzzle inputs local. Git ignores the input files used by these projects. Small sample maps used in tests live alongside the solution code.
