use std::ops::Range;

use num::integer::gcd;
use smallvec::{SmallVec, smallvec};

struct Machine {
    size: usize,
    light_target: usize,
    buttons: Vec<usize>,
    joltage_target: Vec<usize>,
}

#[derive(PartialEq, Eq, Clone)]
struct Equation(
    Vec<i32>, // last: rhs side of equation
);

impl Equation {
    fn left(&self) -> &[i32] {
        &self.0[0..self.0.len() - 1]
    }

    fn right(&self) -> i32 {
        *self.0.last().unwrap()
    }

    fn nonzero(&self) -> impl Iterator<Item = (usize, i32)> {
        self.left()
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, v)| *v != 0)
    }

    fn is_zero(&self) -> bool {
        let left_zero = self.left().iter().all(|n| *n == 0);
        let right_zero = self.right() == 0;
        assert!(!left_zero || right_zero);
        left_zero && right_zero
    }

    fn first_nonzero(&self) -> usize {
        self.nonzero().next().unwrap().0
    }

    fn reduce_first_nonzero(&self, with: &Self) -> Self {
        let p = self.first_nonzero();
        assert_eq!(self.0.len(), with.0.len());
        assert_eq!(p, with.first_nonzero());

        let lcm = num::integer::lcm(self.0[p], with.0[p]);
        let mut ret = Self(
            (0..self.0.len())
                .map(|i| lcm * self.0[i] / self.0[p] - lcm * with.0[i] / with.0[p])
                .collect(),
        );
        assert!(ret.0[0..=p].iter().all(|n| *n == 0));

        // normalize
        if !ret.is_zero() {
            let gcd = ret
                .0
                .iter()
                .filter(|n| **n != 0)
                .fold(None, |acc, n| Some(gcd(acc.unwrap_or(*n), *n)))
                .unwrap();
            let fac = if ret.0[ret.first_nonzero()] < 0 {
                -gcd
            } else {
                gcd
            };
            for n in &mut ret.0 {
                assert_eq!(*n % fac, 0);
                *n /= fac;
            }
        }

        ret
    }
}

fn best_solution(
    equations: &[Equation],
    bounds: &[Range<u32>],
    solved: &SmallVec<[Option<u32>; 16]>,
) -> Option<SmallVec<[u32; 16]>> {
    debug_assert!(
        equations
            .iter()
            .all(|eq| solved[eq.first_nonzero()].is_none())
    );

    if let Some(eq) = equations.last() {
        let mut solved = solved.clone();

        let mut unsolved = (0..eq.left().len())
            .rev()
            .filter(|idx| eq.left()[*idx] != 0 && solved[*idx].is_none());
        let first_unsolved = unsolved.next().unwrap();
        let first_unsolved_fac = eq.left()[first_unsolved];

        return if unsolved.next().is_none() {
            let value_left = eq.right()
                - eq.nonzero()
                    .filter_map(|(idx, n)| solved[idx].map(|v| n * v as i32))
                    .sum::<i32>();
            (value_left % first_unsolved_fac == 0)
                .then(|| {
                    let value = value_left / first_unsolved_fac;
                    (value >= 0).then(|| {
                        solved[first_unsolved] = Some(value as u32);
                        best_solution(&equations[0..equations.len() - 1], bounds, &solved)
                    })
                })
                .flatten()
                .flatten()
        } else {
            bounds[first_unsolved]
                .clone()
                .filter_map(|value| {
                    solved[first_unsolved] = Some(value);
                    best_solution(equations, bounds, &solved)
                })
                .min_by_key(|solved| solved.iter().sum::<u32>())
        };
    }

    Some(solved.iter().flatten().cloned().collect())
}

fn sort_equations(equations: &mut Vec<Equation>) {
    equations.sort_by_key(|eq| {
        -eq.left()
            .iter()
            .rev()
            .enumerate()
            .map(|(idx, n)| n.signum().abs() << idx)
            .sum::<i32>()
    });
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

    let task2 = machines
        .iter()
        .map(|machine| {
            let original_equations: Vec<_> = (0..machine.size)
                .map(|idx| {
                    let mut left: Vec<_> = machine
                        .buttons
                        .iter()
                        .map(|btn| (*btn >> idx) as i32 & 1)
                        .collect();
                    left.push(machine.joltage_target[idx] as i32);
                    Equation(left)
                })
                .collect();
            let mut equations = original_equations.clone();

            // compute min/max values for buttons
            let mut bounds = vec![(0, i32::MAX / 1024); machine.buttons.len()];
            loop {
                let mut changed = false;
                for eq in &equations {
                    let min = eq.nonzero().map(|(i, _)| bounds[i].0).sum::<i32>();
                    let max = eq.nonzero().map(|(i, _)| bounds[i].1).sum::<i32>();
                    for (idx, _) in eq.nonzero() {
                        let new_min = bounds[idx].0.max(eq.right() + bounds[idx].1 - max).max(0);
                        let new_max = bounds[idx].1.min(eq.right() + bounds[idx].0 - min);
                        changed |= bounds[idx].0 != new_min || bounds[idx].1 != new_max;
                        bounds[idx] = (new_min, new_max);
                    }
                }
                if !changed {
                    break;
                }
            }
            let bounds: Vec<_> = bounds
                .iter()
                .map(|(min, max)| (*min) as u32..(*max + 1) as u32)
                .collect();

            // reduce button after button
            for i in 0..machine.size {
                sort_equations(&mut equations);

                if let Some(pos) = equations.iter().position(|eq| eq.first_nonzero() == i) {
                    assert!(equations[pos..].iter().all(|eq| eq.first_nonzero() >= i));
                    for j in pos + 1..equations.len() {
                        if equations[j].first_nonzero() == i {
                            equations[j] = equations[j].reduce_first_nonzero(&equations[pos]);
                        }
                    }
                }

                equations.retain(|eq| !eq.is_zero());
                equations.dedup();
            }

            for i in 1..equations.len() {
                assert_ne!(
                    equations[i - 1].first_nonzero(),
                    equations[i].first_nonzero()
                );
            }

            let solution =
                best_solution(&equations, &bounds, &smallvec![None; machine.buttons.len()])
                    .unwrap();
            for eq in &original_equations {
                assert_eq!(
                    eq.nonzero()
                        .map(|(idx, fac)| solution[idx] as i32 * fac)
                        .sum::<i32>(),
                    eq.right()
                );
            }
            solution.iter().sum::<u32>()
        })
        .sum::<u32>();

    println!("[day 10.1]: {}", task1);
    println!("[day 10.2]: {}", task2);
}
