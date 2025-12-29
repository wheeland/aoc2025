pub fn day3() {
    let banks: Vec<Vec<_>> = include_str!("input/3.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '0'..='9' => c as u64 - '0' as u64,
                    _ => panic!("ooph"),
                })
                .collect()
        })
        .collect();

    fn max_joltage(mut bank: &[u64], len: usize) -> u64 {
        let mut result = 0;

        for i in (0..len).rev() {
            let (idx, digit) = bank[0..bank.len() - i]
                .iter()
                .enumerate()
                .max_by(
                    |(i1, d1), (i2, d2)| {
                        if d1 == d2 { i2.cmp(i1) } else { d1.cmp(d2) }
                    },
                )
                .unwrap();

            result *= 10;
            result += digit;
            bank = &bank[idx + 1..];
        }
        result
    }

    let task1 = banks.iter().map(|bank| max_joltage(bank, 2)).sum::<u64>();

    let task2 = banks.iter().map(|bank| max_joltage(bank, 12)).sum::<u64>();

    println!("[day  3.1]: {}", task1);
    println!("[day  3.2]: {}", task2);
}
