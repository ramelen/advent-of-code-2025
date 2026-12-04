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
Day 01, part one (took      0.376 ms): 1102 (variant 'iterative')
Day 01, part two (took      0.263 ms): 6175
Day 02, part one (took     57.527 ms): 44854383294
Day 02, part one (took      0.021 ms): 44854383294 (variant 'fancy')
Day 02, part two (took    171.524 ms): 55647141923
Day 02, part two (took     41.042 ms): 55647141923 (variant 'memoized')
Day 02, part two (took      0.090 ms): 55647141923 (variant 'fancy')
Day 03, part one (took      0.347 ms): 17193
Day 03, part two (took      0.138 ms): 171297349921310
Day 04, part one (took      0.219 ms): 1419
Day 04, part two (took      3.181 ms): 8739
Day 05, part one (took      0.318 ms): 848
Day 05, part two (took      0.232 ms): 334714395325710
Day 06, part one (took      0.249 ms): 6503327062445
Day 06, part two (took      0.345 ms): 9640641878593
Day 07, part one (took      0.130 ms): 1555
Day 07, part two (took      0.102 ms): 12895232295789
Day 08, part one (took     31.643 ms): 29406
Day 08, part one (took     33.151 ms): 29406 (variant 'kruskal')
Day 08, part one (took     18.625 ms): 29406 (variant 'heap')
Day 08, part two (took     36.397 ms): 7499461416
Day 08, part two (took     38.221 ms): 7499461416 (variant 'kruskal')
Day 08, part two (took     22.609 ms): 7499461416 (variant 'heap')
Day 09, part one (took      0.149 ms): 4771508457
Day 09, part two (took     22.264 ms): 1539809693
Day 09, part two (took      3.525 ms): 1539809693 (variant 'fancy')
Day 10, part one (took     13.423 ms): 409
Day 10, part two                     : skipped due to long runtime (variant 'long')
Day 10, part two                     : skipped due to long runtime (variant 'less long')
Day 10, part two (took    106.458 ms): 15489 (variant 'fancy')
Day 11, part one (took      0.189 ms): 613
Day 11, part two (took      0.537 ms): 372918445876116
Day 12, part one (took      0.383 ms): 526
```

To change the days that are run or their inputs, edit `src/main.rs` in your favorite text editor.
