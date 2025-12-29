use std::{cmp::Ordering, ops::Range};

fn overlap(lhs: &Range<u64>, rhs: &Range<u64>) -> bool {
    lhs.start < rhs.end && rhs.start < lhs.end
}

fn contains(outer: &Range<u64>, inner: &Range<u64>) -> bool {
    outer.start <= inner.start && outer.end >= inner.end
}

pub fn day5() {
    let lines = include_str!("input/5.txt").split('\n');

    let ranges: Vec<_> = lines
        .clone()
        .filter_map(|line| {
            let mut parts = line.split('-');
            parts
                .next()
                .zip(parts.next())
                .map(|(begin, end)| begin.parse::<u64>().unwrap()..end.parse::<u64>().unwrap() + 1)
        })
        .collect();

    let items: Vec<_> = lines.filter_map(|line| line.parse::<u64>().ok()).collect();

    let mut ranges_map: Vec<Range<u64>> = Vec::new();
    for mut new_range in ranges {
        for range in &ranges_map {
            if overlap(&range, &new_range) {
                new_range = new_range.start.min(range.start)..new_range.end.max(range.end);
            }
        }
        ranges_map.retain(|range| {
            let overlap = overlap(&range, &new_range);
            assert!(!overlap || contains(&new_range, &range));
            !overlap
        });
        ranges_map.push(new_range);
        ranges_map.sort_by_key(|r| r.start);
    }

    let count1 = items
        .iter()
        .cloned()
        .filter_map(|item| {
            ranges_map
                .binary_search_by(|range| {
                    if item < range.start {
                        Ordering::Greater
                    } else if item >= range.end {
                        Ordering::Less
                    } else {
                        Ordering::Equal
                    }
                })
                .ok()
        })
        .count();

    let count2 = ranges_map
        .iter()
        .cloned()
        .map(|range| range.count())
        .sum::<usize>();

    println!("[day  5.1]: {}", count1);
    println!("[day  5.2]: {}", count2);
}
