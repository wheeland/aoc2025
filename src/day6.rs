pub fn day6() {
    let lines: Vec<_> = include_str!("input/6.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .collect();

    let mut input1: Vec<Vec<_>> = lines
        .iter()
        .map(|line| line.split(' ').filter(|f| !f.is_empty()).collect())
        .collect();

    let operators = input1.pop().unwrap();
    let numbers: Vec<Vec<_>> = input1
        .into_iter()
        .map(|s| s.iter().map(|s| s.parse::<u64>().unwrap()).collect())
        .collect();

    let task1 = operators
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
        .sum::<u64>();

    println!("[day  6.1]: {}", task1);
}
