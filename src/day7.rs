pub fn day7() {
    let lines: Vec<Vec<_>> = include_str!("input/7.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    let width = lines[0].len();
    assert!(lines.iter().all(|line| line.len() == width));

    let mut splits = 0;
    let mut rays = vec![false; width];
    rays[lines[0].iter().position(|ch| *ch == 'S').unwrap()] = true;

    for y in 1..lines.len() {
        let mut rays_new = vec![false; width];
        for x in rays
            .iter()
            .enumerate()
            .filter_map(|(idx, ray)| ray.then_some(idx))
        {
            match lines[y][x] {
                '.' => rays_new[x] = true,
                '^' => {
                    rays_new[x - 1] = true;
                    rays_new[x + 1] = true;
                    splits += 1;
                }
                _ => panic!("ooph"),
            }
        }
        rays = rays_new;
    }

    println!("[day  7.1]: {}", splits);
}
