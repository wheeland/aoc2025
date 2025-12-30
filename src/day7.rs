pub fn day7() {
    let lines: Vec<Vec<_>> = include_str!("input/7.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let width = lines[0].len();
    assert!(lines.iter().all(|line| line.len() == width));

    let mut splits = 0;
    let mut timelines = vec![0u64; width];
    timelines[lines[0].iter().position(|ch| *ch == 'S').unwrap()] = 1;

    for y in 1..lines.len() {
        let mut timelines_new = vec![0; width];
        for (x, count) in timelines.iter().enumerate() {
            match lines[y][x] {
                '.' => timelines_new[x] += count,
                '^' => {
                    timelines_new[x - 1] += count;
                    timelines_new[x + 1] += count;
                    splits += 1;
                }
                _ => panic!("ooph"),
            }
        }
        timelines = timelines_new;
    }

    println!("[day  7.1]: {}", splits);
    println!("[day  7.2]: {}", timelines.iter().sum::<u64>());
}
