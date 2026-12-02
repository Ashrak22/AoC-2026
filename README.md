# 🎄 Advent of Code 2026 🎄

Welcome to my Advent of Code 2026 solutions! This repository contains my attempts at solving the daily programming puzzles from [Advent of Code 2026](https://adventofcode.com/2026).

## 📊 System Specifications

- **CPU:** Apple M4 Max
- **Threads:** 16
- **OS:** macOS 26.7.1 (kernel 25.6.0)
- **Rust:** `rustc 1.100.0 (0ef1bc386 2026-11-09)`
- **Runs:** best of 100 per day

## 🏃 Performance Results

All solutions are implemented in Rust and compiled with `--release` optimizations. Every day is timed by the harness in [`aoc/`](aoc/src/lib.rs): reading the input, each part, and every function annotated with `#[timed]` are measured separately.

**⭐ 4 stars · ⏱️ 55.88 µs total** (harness) · 3.63 ms wall time incl. process startup

| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |
|:---|:--:|---:|---:|---:|---:|---:|:---|
| [Day 1](#day-1) | ⭐⭐ | 10.83 µs | 16.79 µs | 12.96 µs | **41.21 µs** | 1.84 ms | `████████████` |
| [Day 2](#day-2) | ⭐⭐ | 9.38 µs | 1.67 µs | 3.04 µs | **14.67 µs** | 1.79 ms | `████▎       ` |
| **Total** | **4** | 20.21 µs | 18.46 µs | 16.00 µs | **55.88 µs** | 3.63 ms | |

*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.

### 🔥 Hotspots

The 10 most expensive spans by *self* time (time not covered by nested timed functions) across all days.

| Day | Span | Calls | Self | Total | % of day |
|:---|:---|---:|---:|---:|---:|
| [Day 1](#day-1) | `read input` | 1 | 10.83 µs | 10.83 µs | 26.3% |
| [Day 1](#day-1) | `part 1 › part1` | 1 | 9.62 µs | 16.58 µs | 23.4% |
| [Day 2](#day-2) | `read input` | 1 | 9.38 µs | 9.38 µs | 63.9% |
| [Day 1](#day-1) | `part 2 › part2 › get_counts` | 1 | 7.92 µs | 7.92 µs | 19.2% |
| [Day 1](#day-1) | `part 1 › part1 › get_counts` | 1 | 6.96 µs | 6.96 µs | 16.9% |
| [Day 1](#day-1) | `part 2 › part2` | 1 | 4.92 µs | 12.83 µs | 11.9% |
| [Day 2](#day-2) | `part 1 › part1 › get_bytes` | 1 | 1.08 µs | 1.08 µs | 7.4% |
| [Day 2](#day-2) | `part 2 › part2 › get_bytes` | 1 | 916 ns | 916 ns | 6.2% |
| [Day 2](#day-2) | `part 2 › part2 › get_counts` | 1 | 834 ns | 834 ns | 5.7% |
| [Day 2](#day-2) | `part 2 › part2` | 1 | 624 ns | 2.96 µs | 4.3% |

## 📅 Days

### Day 1

[Puzzle](https://adventofcode.com/2026/day/1) · [Solution](day01/src/main.rs)

```
Part 1: 138371296
Part 2: 445611491
```

```
function             total     self  calls  avg  min  max      %
read input        10.83 µs               1                 26.3%
part 1            16.79 µs   209 ns      1                 40.7%
└─ part1          16.58 µs  9.62 µs      1                 40.2%
   └─ get_counts   6.96 µs               1                 16.9%
part 2            12.96 µs   124 ns      1                 31.4%
└─ part2          12.83 µs  4.92 µs      1                 31.1%
   └─ get_counts   7.92 µs               1                 19.2%
```

*Total: 41.21 µs · Process: 1.84 ms · Input: 7.8 KiB · Instrumentation ≈ 238 ns (7 spans × 34 ns)*

### Day 2

[Puzzle](https://adventofcode.com/2026/day/2) · [Solution](day02/src/main.rs)

```
Part 1: 3492
Part 2: 5749
```

```
function                 total    self  calls     avg    min     max      %
read input             9.38 µs              1                         63.9%
part 1                 1.67 µs  208 ns      1                         11.4%
└─ part1               1.46 µs  376 ns      1                          9.9%
   └─ get_bytes        1.08 µs              1                          7.4%
part 2                 3.04 µs   84 ns      1                         20.7%
└─ part2               2.96 µs  624 ns      1                         20.2%
   ├─ get_bytes         916 ns              1                          6.2%
   ├─ get_counts        834 ns              1                          5.7%
   ├─ get_next          502 ns  460 ns      5  100 ns  42 ns  167 ns   3.4%
   │  └─ get_distance    42 ns             10    4 ns   0 ns   42 ns   0.3%
   └─ get_distance       82 ns              4   20 ns   0 ns   41 ns   0.6%
```

*Total: 14.67 µs · Process: 1.79 ms · Input: 959 B · Instrumentation ≈ 918 ns (27 spans × 34 ns)*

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

*Last updated: 2026-12-02 17:08:47*
