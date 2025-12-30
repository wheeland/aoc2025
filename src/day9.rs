pub fn day9() {
    let red_tiles: Vec<_> = include_str!("input/9.txt")
        .split('\n')
        .filter_map(|line| {
            let mut parts = line.split(',');
            let x = parts.next();
            let y = parts.next();
            x.zip(y)
        })
        .map(|(x, y)| (x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap()))
        .collect();

    let mut task1 = 0;
    for p1 in 0..red_tiles.len() {
        for p2 in 0..p1 {
            let dx = (red_tiles[p1].0 - red_tiles[p2].0).abs();
            let dy = (red_tiles[p1].1 - red_tiles[p2].1).abs();
            task1 = task1.max((dx + 1) * (dy + 1));
        }
    }

    println!("[day  9.1]: {}", task1);
}
