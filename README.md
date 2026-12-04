# Advent of Code 2025

My solutions to all 12 days of [advent of code](https://adventofcode.com/2025), refactored after the fact with brief comments and some new and faster algorithms.

## Building from source

The best way to run my code is to clone the repository and build it yourself. In a terminal:

```sh
git clone https://github.com/ramelen/advent-of-code-2025.git
cd advent-of-code-2025
```

Now you can run the repo if you have [rust](https://rust-lang.org/tools/install/) installed:

```sh
cargo run --release
```

This will print out the answers for each day and how long they took, which for my machine looks like:

```
Day 01, part one (took      0.241 ms): 1102
Day 01, part one (took      0.116 ms): 1102 (variant 'iterative')
Day 01, part one (took      0.116 ms): 1102 (variant 'while')
Day 01, part one (took      0.116 ms): 1102 (variant 'indexed')
Day 01, part one (took      0.111 ms): 1102 (variant 'loop')
Day 01, part one (took      0.106 ms): 1102 (variant 'recursive')
Day 01, part one (took      0.106 ms): 1102 (variant 'tailrec')
Day 01, part one (took      0.103 ms): 1102 (variant 'unsafe')
Day 01, part two (took      0.115 ms): 6175
Day 02, part one (took     37.239 ms): 44854383294
Day 02, part one (took      0.020 ms): 44854383294 (variant 'fancy')
Day 02, part two (took    169.540 ms): 55647141923
Day 02, part two (took     40.902 ms): 55647141923 (variant 'memoized')
Day 02, part two (took      0.087 ms): 55647141923 (variant 'fancy')
Day 03, part one (took      0.504 ms): 17193
Day 03, part two (took      0.141 ms): 171297349921310
Day 04, part one (took      0.218 ms): 1419
Day 04, part two (took      3.205 ms): 8739
Day 05, part one (took      0.112 ms): 848
Day 05, part two (took      0.104 ms): 334714395325710
Day 06, part one (took      0.200 ms): 6503327062445
Day 06, part two (took      0.347 ms): 9640641878593
Day 07, part one (took      0.179 ms): 1555
Day 07, part two (took      0.103 ms): 12895232295789
Day 08, part one (took     24.951 ms): 29406
Day 08, part one (took     27.252 ms): 29406 (variant 'kruskal')
Day 08, part one (took     14.164 ms): 29406 (variant 'heap')
Day 08, part two (took     27.313 ms): 7499461416
Day 08, part two (took     28.478 ms): 7499461416 (variant 'kruskal')
Day 08, part two (took     15.126 ms): 7499461416 (variant 'heap')
Day 09, part one (took      0.150 ms): 4771508457
Day 09, part two (took     21.208 ms): 1539809693
Day 09, part two (took      3.499 ms): 1539809693 (variant 'fancy')
Day 10, part one (took     13.183 ms): 409
Day 10, part two                     : skipped due to long runtime (variant 'long')
Day 10, part two (took   6970.840 ms): 15489 (variant 'fancy')
Day 11, part one (took      1.013 ms): 613
Day 11, part two (took      0.545 ms): 372918445876116
Day 12, part one (took      0.158 ms): 526
```

To change the days that are run or their inputs, edit `src/main.rs` in your favorite text editor.
