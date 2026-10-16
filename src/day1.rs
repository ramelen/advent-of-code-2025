use crate::util::*;

pub const SOLUTIONS: &[&dyn Solver] = &[
    &Solution::new(1, Part::One, &parse, &solve_part_one),
    &Solution::new_variant(1, Part::One, "iterative", &parse, &solve_part_one_iterative),
    &Solution::new_variant(1, Part::One, "while", &parse, &solve_part_one_while_loop),
    &Solution::new_variant(1, Part::One, "indexed", &parse, &solve_part_one_indexed),
    &Solution::new_variant(1, Part::One, "loop", &parse, &solve_part_one_inf_loop),
    &Solution::new_variant(1, Part::One, "recursive", &parse, &solve_part_one_recursive),
    &Solution::new_variant(1, Part::One, "tailrec", &parse, &solve_part_one_tailrec),
    &Solution::new_variant(1, Part::One, "unsafe", &parse, &|deltas| {
        solve_part_one_asm(&deltas)
    }),
    &Solution::new(1, Part::Two, &parse, &solve_part_two),
];

// parse input into a list of signed dial turn instructions
fn parse(input: &str) -> Result<Vec<i32>, String> {
    input.lines().map(helpers::parse_instruction).collect()
}
// count the number of times the dial lands on zero
fn solve_part_one(deltas: Vec<i32>) -> Result<u64, String> {
    Ok(deltas
        .into_iter()
        .scan(50, |pos, delta| {
            *pos += delta;
            Some(*pos % 100)
        })
        .filter(|&pos| pos == 0)
        .count() as u64)
}

// count the number of times the dial lands on zero
fn solve_part_one_iterative(deltas: Vec<i32>) -> Result<u64, String> {
    let mut zero_count = 0;
    let mut curr_pos = 50;

    for delta in deltas {
        curr_pos = (curr_pos + delta) % 100;
        if curr_pos == 0 {
            zero_count += 1;
        }
    }

    Ok(zero_count)
}

// count the number of times the dial lands on zero
fn solve_part_one_while_loop(deltas: Vec<i32>) -> Result<u64, String> {
    let mut zero_count = 0;
    let mut curr_pos = 50;

    let mut delta_iter = deltas.into_iter();
    while let Some(delta) = delta_iter.next() {
        curr_pos = (curr_pos + delta) % 100;
        if curr_pos == 0 {
            zero_count += 1;
        }
    }

    Ok(zero_count)
}

// count the number of times the dial lands on zero
fn solve_part_one_indexed(deltas: Vec<i32>) -> Result<u64, String> {
    let mut zero_count = 0;
    let mut curr_pos = 50;

    let mut i = 0;
    while i < deltas.len() {
        curr_pos = (curr_pos + deltas[i]) % 100;
        if curr_pos == 0 {
            zero_count += 1;
        }
        i += 1;
    }

    Ok(zero_count)
}

// count the number of times the dial lands on zero
fn solve_part_one_inf_loop(deltas: Vec<i32>) -> Result<u64, String> {
    let mut zero_count = 0;
    let mut curr_pos = 50;

    let mut i = 0;
    loop {
        if i >= deltas.len() {
            return Ok(zero_count);
        }

        curr_pos = (curr_pos + deltas[i]) % 100;
        if curr_pos == 0 {
            zero_count += 1;
        }

        i += 1;
    }
}

// count the number of times the dial lands on zero
fn solve_part_one_recursive(deltas: Vec<i32>) -> Result<u64, String> {
    fn inner(curr_pos: i32, deltas: &[i32]) -> u64 {
        if deltas.as_ref().is_empty() {
            return 0;
        }

        let new_pos = (curr_pos + deltas[0]) % 100;
        ((new_pos == 0) as u64) + inner(new_pos, &deltas[1..])
    }
    Ok(inner(50, &deltas))
}

// count the number of times the dial lands on zero
fn solve_part_one_tailrec(deltas: Vec<i32>) -> Result<u64, String> {
    fn inner(zero_count: u64, curr_pos: i32, deltas: &[i32]) -> u64 {
        if deltas.as_ref().is_empty() {
            return zero_count;
        }

        let new_pos = (curr_pos + deltas[0]) % 100;
        inner(zero_count + ((new_pos == 0) as u64), new_pos, &deltas[1..])
    }
    Ok(inner(0, 50, &deltas))
}

#[rustfmt::skip]
fn solve_part_one_asm(deltas: &[i32]) -> Result<u64, String> { let mut ptr = deltas.as_ptr();
	let mut n_zeros = 0;                                              // mov x9, #0x0
	if deltas.len() == 0 { return Ok(0); };                           // cbz x1, 0x28
	let mut n_bytes = deltas.len() * 4;                               // lsl x10, x1, #2
	let mut pos = 50;                                                 // mov w11, #0x32
	loop { let delta = unsafe { *ptr }; unsafe { ptr = ptr.add(1); }; // ldr w12, [x0], #0x4
	pos += delta;                                                     // add w11, w12, w11
	let cmp = pos % 100;                                              // tst w11, #0x7f (not quite but close enough)
	if cmp == 0 { n_zeros += 1 };                                     // cinc x9, x9, eq
	n_bytes -= 1;                                                     // subs x10, x10, #0x4
	if n_bytes == 0 { break; }; }                                     // b.ne 0x10
	let result = Ok                                                   // mov x10, #-0x1
	               (n_zeros);                                         // stp x10, x9, [x8]
	result                                                          } // ret

// count the number of times the dial passes over zero
fn solve_part_two(deltas: Vec<i32>) -> Result<u64, String> {
    // the number of times the dial has passed over zero
    let mut zero_count = 0;

    // excecute each turn instruction
    let mut position = 50; // current dial position
    for delta in deltas {
        // number of whole revolutions (rounded towards zero) for this delta
        zero_count += (delta / 100).unsigned_abs() as u64;

        // add the remainder to the current position
        let new_pos = position + delta % 100;

        // don't double count when the old position was zero, and don't count if the new position hasn't actually passed over zero
        if !(position == 0 || (1..100).contains(&new_pos)) {
            zero_count += 1;
        }

        // wrap the number to the range [0, 99]
        position = new_pos.rem_euclid(100);
    }

    Ok(zero_count)
}

mod helpers {
    use super::*;

    // parse a line into a signed dial turn instruction
    pub fn parse_instruction(input: &str) -> Result<i32, String> {
        // split into direction character (L | R) and distance (natural)
        let (direction_str, distance_str) = input.split_at(1);

        // parse distance as an unsigned int (so that negative inputs are errors) and convert to a signed int
        let distance = parse_int::<u32>(distance_str)?
            .try_into()
            .map_err(|_| format!("distance too large: '{distance_str}'"));

        // negate the distance if the turn direction is left
        match direction_str {
            "L" => distance.map(i32::strict_neg),
            "R" => distance,
            direction_str => Err(format!("no such turn direction '{direction_str}'")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT: &str = "\
        L68\n\
        L30\n\
        R48\n\
        L5\n\
        R60\n\
        L55\n\
        L1\n\
        L99\n\
        R14\n\
        L82";

    #[test]
    fn test_parse() {
        assert_eq!(
            Ok(vec![-68, -30, 48, -5, 60, -55, -1, -99, 14, -82]),
            parse(INPUT)
        );
    }

    #[test]
    fn test_solve_part_one() {
        assert_eq!(Ok(3), parse(INPUT).and_then(solve_part_one));
    }

    #[test]
    fn test_solve_part_two() {
        assert_eq!(Ok(6), parse(INPUT).and_then(solve_part_two));
    }
}
