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

    // compress x/y-coordinates
    let mut unique_x: Vec<_> = red_tiles.iter().map(|t| t.0).collect();
    let mut unique_y: Vec<_> = red_tiles.iter().map(|t| t.1).collect();
    unique_x.sort();
    unique_x.dedup();
    unique_y.sort();
    unique_y.dedup();

    let compressed_tiles: Vec<_> = red_tiles
        .iter()
        .map(|tile| {
            let x = unique_x.binary_search(&tile.0).unwrap();
            let y = unique_y.binary_search(&tile.1).unwrap();
            (2 * x + 1, 2 * y + 1)
        })
        .collect();

    // create compressed field
    let size_x = 2 * unique_x.len() + 3;
    let size_y = 2 * unique_y.len() + 3;
    let mut compressed_field = vec![vec![false; size_y]; size_x];
    for tile in &compressed_tiles {
        compressed_field[tile.0][tile.1] = true;
    }

    // draw lines into field
    for i1 in 0..compressed_tiles.len() {
        let i2 = (i1 + 1) % compressed_tiles.len();
        let x0 = compressed_tiles[i1].0.min(compressed_tiles[i2].0);
        let x1 = compressed_tiles[i1].0.max(compressed_tiles[i2].0);
        let y0 = compressed_tiles[i1].1.min(compressed_tiles[i2].1);
        let y1 = compressed_tiles[i1].1.max(compressed_tiles[i2].1);
        for x in x0..=x1 {
            for y in y0..=y1 {
                compressed_field[x][y] = true;
            }
        }
    }

    // flood-fill from top-left-most point
    let mut to_fill = Vec::new();
    for y in 0..size_y {
        for x in 0..size_x {
            if to_fill.is_empty() && compressed_field[x][y] {
                assert!(compressed_field[x + 1][y]);
                assert!(compressed_field[x][y + 1]);
                assert!(!compressed_field[x + 1][y + 1]);
                to_fill.push((x + 1, y + 1));
            }
        }
    }

    while let Some((x, y)) = to_fill.pop() {
        if !compressed_field[x][y] {
            compressed_field[x][y] = true;
            to_fill.push((x - 1, y));
            to_fill.push((x + 1, y));
            to_fill.push((x, y - 1));
            to_fill.push((x, y + 1));
        }
    }

    let mut task1 = 0;
    let mut task2 = 0;
    for p1 in 0..compressed_tiles.len() {
        for p2 in 0..p1 {
            let dx = (red_tiles[p1].0 - red_tiles[p2].0).abs();
            let dy = (red_tiles[p1].1 - red_tiles[p2].1).abs();
            let area = (dx + 1) * (dy + 1);
            task1 = task1.max(area);

            let x0 = compressed_tiles[p1].0.min(compressed_tiles[p2].0);
            let x1 = compressed_tiles[p1].0.max(compressed_tiles[p2].0);
            let y0 = compressed_tiles[p1].1.min(compressed_tiles[p2].1);
            let y1 = compressed_tiles[p1].1.max(compressed_tiles[p2].1);
            let filled = (x0..=x1).all(|x| (y0..=y1).all(|y| compressed_field[x][y]));
            if filled {
                task2 = task2.max(area);
            }
        }
    }

    println!("[day  9.1]: {}", task1);
    println!("[day  9.2]: {}", task2);
}
