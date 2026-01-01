struct Machine {
    size: usize,
    light_target: usize,
    buttons: Vec<usize>,
    joltage_target: Vec<usize>,
}

pub fn day10() {
    let machines: Vec<_> = include_str!("input/10.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut result = Machine { 
                size: 0,
                light_target: 0,
                buttons: Vec::new(),
                joltage_target: Vec::new(),
            };

            for part in line.split(' ') {
                let chars: Vec<_> = part.chars().collect();
                let (first, last) = (chars[0], chars[chars.len() - 1]);
                let mid = &chars[1..chars.len() - 1];

                match (first, last) {
                    ('[', ']') => {
                        result.size = mid.len() as _;
                        result.light_target = mid
                            .iter()
                            .enumerate()
                            .map(|(idx, ch)| match ch {
                                '#' => (1 << idx) as usize,
                                '.' => 0,
                                _ => panic!("ooph"),
                            })
                            .sum::<usize>();
                    }
                    ('(', ')') => {
                        result.buttons.push(
                            part[1..chars.len() - 1]
                                .split(',')
                                .map(|s| 1usize << s.parse::<usize>().unwrap())
                                .sum::<usize>(),
                        );
                    }
                    ('{', '}') => {
                        result.joltage_target.extend(
                            part[1..chars.len() - 1]
                                .split(',')
                                .map(|s| s.parse::<usize>().unwrap()),
                        );
                    }
                    _ => panic!("ooph"),
                }
            }
            result
        })
        .collect();

    let task1 = machines
        .iter()
        .map(|machine| {
            let mut state_cost = vec![usize::MAX; 1 << machine.size];

            for button_perm in 0usize..(1 << machine.buttons.len()) {
                let mut state = 0;
                for (i, button) in machine.buttons.iter().enumerate() {
                    if button_perm & (1 << i) != 0 {
                        state ^= button;
                    }
                }
                state_cost[state] = state_cost[state].min(button_perm.count_ones() as usize);
            }

            state_cost[machine.light_target]
        })
        .sum::<usize>();
    
    println!("[day 10.1]: {}", task1);
}
