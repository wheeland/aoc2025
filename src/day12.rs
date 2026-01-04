struct Board {
    w: usize,
    h: usize,
    counts: Vec<usize>,
}

pub fn day12() {
    let input = include_str!("input/12.txt");
    let parts: Vec<_> = input.split("\n\n").collect();
    let pieces: Vec<_> = parts[0..parts.len() - 1]
        .iter()
        .enumerate()
        .map(|(idx, lines)| {
            let lines: Vec<_> = lines.split('\n').collect();
            assert_eq!(lines[0], format!("{}:", idx));
            lines
                .iter()
                .map(|line| line.chars().filter(|ch| *ch == '#'))
                .flatten()
                .count()
        })
        .collect();
    let boards: Vec<_> = parts
        .last()
        .unwrap()
        .lines()
        .map(|line| {
            let mut parts = line.split(": ");
            let mut dims = parts
                .next()
                .unwrap()
                .split("x")
                .map(|s| s.parse::<usize>().unwrap());
            let w = dims.next().unwrap();
            let h = dims.next().unwrap();
            let counts = parts
                .next()
                .unwrap()
                .split(' ')
                .map(|s| s.parse::<usize>().unwrap())
                .collect();
            Board { w, h, counts }
        })
        .collect();

    dbg!(&pieces);

    let task1 = boards
        .iter()
        .filter(|board| {
            board
                .counts
                .iter()
                .enumerate()
                .map(|(idx, count)| pieces[idx] * *count)
                .sum::<usize>()
                <= board.w * board.h
        })
        .count();

    println!("[day 12.1]: {}", task1);
}
