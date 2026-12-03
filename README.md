# 🎄 Advent of Code 2026 🎄

Welcome to my Advent of Code 2026 solutions! This repository contains my attempts at solving the daily programming puzzles from [Advent of Code 2026](https://adventofcode.com/2026).

## 📊 System Specifications

- **CPU:** Apple M4 Max
- **Threads:** 16
- **OS:** macOS 26.7.1 (kernel 25.6.0)
- **Rust:** `rustc 1.100.1 (20ddd0171 2026-11-25)`
- **Runs:** best of 100 per day

## 🏃 Performance Results

All solutions are implemented in Rust and compiled with `--release` optimizations. Every day is timed by the harness in [`aoc/`](aoc/src/lib.rs): reading the input, each part, and every function annotated with `#[timed]` are measured separately.

**⭐ 6 stars · ⏱️ 7.96 ms total** (harness) · 13.73 ms wall time incl. process startup

| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |
|:---|:--:|---:|---:|---:|---:|---:|:---|
| [Day 1](#day-1) | ⭐⭐ | 11.00 µs | 16.46 µs | 12.33 µs | **40.38 µs** | 1.82 ms | `▏           ` |
| [Day 2](#day-2) | ⭐⭐ | 9.50 µs | 1.58 µs | 2.29 µs | **13.96 µs** | 1.80 ms | `▏           ` |
| [Day 3](#day-3) | ⭐⭐ | 15.75 µs | 186.92 µs | 7.70 ms | **7.90 ms** | 10.11 ms | `████████████` |
| **Total** | **6** | 36.25 µs | 204.96 µs | 7.71 ms | **7.96 ms** | 13.73 ms | |

*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.

### 🔥 Hotspots

The 10 most expensive spans by *self* time (time not covered by nested timed functions) across all days.

| Day | Span | Calls | Self | Total | % of day |
|:---|:---|---:|---:|---:|---:|
| [Day 3](#day-3) | `part 2 › part2` | 1 | 7.70 ms | 7.70 ms | 97.4% |
| [Day 3](#day-3) | `part 1 › part1` | 1 | 186.75 µs | 186.75 µs | 2.4% |
| [Day 3](#day-3) | `read input` | 1 | 15.75 µs | 15.75 µs | 0.2% |
| [Day 1](#day-1) | `read input` | 1 | 11.00 µs | 11.00 µs | 27.2% |
| [Day 1](#day-1) | `part 1 › part1` | 1 | 9.54 µs | 16.21 µs | 23.6% |
| [Day 2](#day-2) | `read input` | 1 | 9.50 µs | 9.50 µs | 68.1% |
| [Day 1](#day-1) | `part 2 › part2 › get_counts` | 1 | 7.08 µs | 7.08 µs | 17.5% |
| [Day 1](#day-1) | `part 1 › part1 › get_counts` | 1 | 6.67 µs | 6.67 µs | 16.5% |
| [Day 1](#day-1) | `part 2 › part2` | 1 | 5.12 µs | 12.21 µs | 12.7% |
| [Day 2](#day-2) | `part 2 › part2` | 1 | 1.25 µs | 2.21 µs | 8.9% |

## 📅 Days

### Day 1

[Puzzle](https://adventofcode.com/2026/day/1) · [Solution](day01/src/main.rs)

```
Part 1: 138371296
Part 2: 445611491
```

```
function             total     self  calls  avg  min  max      %
read input        11.00 µs               1                 27.2%
part 1            16.46 µs   249 ns      1                 40.8%
└─ part1          16.21 µs  9.54 µs      1                 40.1%
   └─ get_counts   6.67 µs               1                 16.5%
part 2            12.33 µs   126 ns      1                 30.5%
└─ part2          12.21 µs  5.12 µs      1                 30.2%
   └─ get_counts   7.08 µs               1                 17.5%
```

*Total: 40.38 µs · Process: 1.82 ms · Input: 7.8 KiB · Instrumentation ≈ 252 ns (7 spans × 36 ns)*

### Day 2

[Puzzle](https://adventofcode.com/2026/day/2) · [Solution](day02/src/main.rs)

```
Part 1: 3492
Part 2: 5749
```

```
function           total     self  calls  avg  min  max      %
read input       9.50 µs               1                 68.1%
part 1           1.58 µs   126 ns      1                 11.3%
└─ part1         1.46 µs   375 ns      1                 10.4%
   └─ get_bytes  1.08 µs               1                  7.8%
part 2           2.29 µs    84 ns      1                 16.4%
└─ part2         2.21 µs  1.25 µs      1                 15.8%
   └─ get_bytes   959 ns               1                  6.9%
```

*Total: 13.96 µs · Process: 1.80 ms · Input: 959 B · Instrumentation ≈ 238 ns (7 spans × 34 ns)*

### Day 3

[Puzzle](https://adventofcode.com/2026/day/3) · [Solution](day03/src/main.rs)

```
Part 1: 361
Part 2: 1880
```

```
function        total    self  calls  avg  min  max      %
read input   15.75 µs              1                  0.2%
part 1      186.92 µs  167 ns      1                  2.4%
└─ part1    186.75 µs              1                  2.4%
part 2        7.70 ms  250 ns      1                 97.4%
└─ part2      7.70 ms              1                 97.4%
```

*Total: 7.90 ms · Process: 10.11 ms · Input: 19.6 KiB · Instrumentation ≈ 175 ns (5 spans × 35 ns)*

## 🛠️ Building and Running

To run all days and regenerate this README:
```bash
./run-all.sh                # = cargo run -p runner --release
./run-all.sh --runs 5       # best of 5 runs per day
./run-all.sh 3 5            # only days 3 and 5 (README is not touched)
```

To run a specific day (prints answers + timing tree):
```bash
cargo run -p day01 --release
cargo run -p day01 --release -- example.txt   # different input file
```

To start a new day:
```bash
cargo run -p runner -- new 2
```

To run the tests:
```bash
cargo test -p day01
```

## ⏱️ Timing Harness

- `aoc::main!(part1, part2)` generates `main`, reads `data.txt` and runs each part inside its own span (`read input`, `part 1`, `part 2`).
- `#[timed]` on any function records every call: call count, total, average, min and max, nested under its caller. Recursive calls are folded into the outermost call (shown as `+N rec`).
- `aoc::time("label", || ...)` and `let _s = aoc::span("label");` time arbitrary sections.
- *self* = time spent in a span that is not covered by nested spans.
- Each span costs roughly two `Instant::now()` calls; the estimated instrumentation overhead is listed per day. Avoid `#[timed]` on tiny functions called millions of times.
- Spans are recorded per thread – spans opened inside worker threads (e.g. rayon) are not reported.

## 📝 Notes

Each day's solution is organized in its own workspace member with:
- `src/main.rs` - The solution code
- `data.txt` - The puzzle input
- `Cargo.toml` - Day-specific dependencies

---

*Last updated: 2026-12-03 21:06:54*
