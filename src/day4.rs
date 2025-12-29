fn remove_rolls(field: &Vec<Vec<bool>>) -> (usize, Vec<Vec<bool>>) {
    let mut new_field = field.clone();
    let mut removed = 0;

    for (y, row) in field.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if *cell {
                let x0 = x.max(1) - 1;
                let x1 = x.min(row.len() - 2) + 1;
                let y0 = y.max(1) - 1;
                let y1 = y.min(field.len() - 2) + 1;
                let mut neigbor_rolls = 0;
                for ox in x0..=x1 {
                    for oy in y0..=y1 {
                        if (ox != x || oy != y) && field[oy][ox] {
                            neigbor_rolls += 1;
                        }
                    }
                }
                if neigbor_rolls < 4 {
                    new_field[y][x] = false;
                    removed += 1;
                }
            }
        }
    }

    (removed, new_field)
}

pub fn day4() {
    let mut field: Vec<Vec<bool>> = include_str!("input/4.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '@' => true,
                    '.' => false,
                    _ => panic!("nay"),
                })
                .collect()
        })
        .collect();

    let (count1, _) = remove_rolls(&field);

    let mut count2 = 0;
    loop {
        let (removed, new_field) = remove_rolls(&field);
        count2 += removed;
        field = new_field;
        if removed == 0 {
            break;
        }
    }

    println!("[day  4.1]: {}", count1);
    println!("[day  4.2]: {}", count2);
}
