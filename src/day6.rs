pub fn day6() {
    let lines: Vec<_> = include_str!("input/6.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .collect();

    let task1 = {
        let mut input: Vec<Vec<_>> = lines
            .iter()
            .map(|line| line.split(' ').filter(|f| !f.is_empty()).collect())
            .collect();

        let operators = input.pop().unwrap();
        let numbers: Vec<Vec<_>> = input
            .into_iter()
            .map(|s| s.iter().map(|s| s.parse::<u64>().unwrap()).collect())
            .collect();

        operators
            .iter()
            .enumerate()
            .map(|(n, op)| {
                let numbers = numbers.iter().map(|numbers| numbers[n]);
                match *op {
                    "+" => numbers.sum::<u64>(),
                    "*" => numbers.product::<u64>(),
                    _ => panic!("ooph"),
                }
            })
            .sum::<u64>()
    };

    let task2 = {
        let operations: Vec<_> = lines
            .last()
            .unwrap()
            .chars()
            .enumerate()
            .filter(|(_, ch)| *ch != ' ')
            .collect();

        let digit_lines: Vec<Vec<_>> = lines[0..lines.len() - 1]
            .iter()
            .map(|line| line.chars().collect())
            .collect();

        operations
            .iter()
            .enumerate()
            .map(|(op_idx, (start_idx, op_ch))| {
                let end_idx = if op_idx < operations.len() - 1 {
                    operations[op_idx + 1].0 - 1
                } else {
                    digit_lines.last().unwrap().len()
                };

                if *start_idx != 0 {
                    assert!(digit_lines.iter().all(|line| line[start_idx - 1] == ' '));
                }

                let numbers = (*start_idx..end_idx).map(|idx| {
                    let mut result = 0;
                    for line in &digit_lines[0..lines.len() - 1] {
                        let ch = line[idx];
                        if ('0'..='9').contains(&ch) {
                            result *= 10;
                            result += ch as u64 - '0' as u64;
                        } else {
                            assert_eq!(ch, ' ');
                        }
                    }
                    result
                });

                match op_ch {
                    '+' => numbers.sum::<u64>(),
                    '*' => numbers.product::<u64>(),
                    _ => panic!("ooph"),
                }
            })
            .sum::<u64>()
    };

    println!("[day  6.1]: {}", task1);
    println!("[day  6.2]: {}", task2);
}
