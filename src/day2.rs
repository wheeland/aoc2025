use std::collections::HashSet;

const fn digits(n: u64) -> u32 {
    if n == 0 {
        0
    } else {
        digits(n / 10) + 1
    }
}

const _: () = assert!(digits(0) == 0);
const _: () = assert!(digits(5) == 1);
const _: () = assert!(digits(123) == 3);
const _: () = assert!(digits(1234) == 4);

fn base2id(base: u64, parts: u32) -> u64 {
    let d = digits(base);
    (0..parts)
        .map(|exp| base * 10u64.pow(exp * d))
        .sum()
}

fn extract(parts: u32, mut lo: u64, mut hi: u64, into: &mut HashSet<u64>) {
    assert!(parts > 1);

    if digits(lo) % parts != 0 {
        lo = 10u64.pow((digits(lo) / parts + 1) * parts - 1);
    }
    
    if digits(hi) % parts != 0 {
        hi = 10u64.pow((digits(hi) / parts) * parts) - 1;
    }

    assert_eq!(digits(lo) % parts, 0);
    assert_eq!(digits(hi) % parts, 0);
    
    if lo < hi {
        assert_eq!(digits(lo), digits(hi));
        assert_eq!(digits(lo) % parts, 0);
        let series_len = digits(lo) / parts;
        assert!(series_len >= 1);

        let mut lo_base = lo / 10u64.pow(series_len * (parts - 1));
        if base2id(lo_base, parts) < lo {
            lo_base += 1;
        }
        assert!(base2id(lo_base, parts) >= lo);

        let mut hi_base = hi / 10u64.pow(series_len * (parts - 1));
        if base2id(hi_base, parts) > hi {
            hi_base -= 1;
        }
        assert!(base2id(hi_base, parts) <= hi);

        for base in lo_base..(hi_base + 1) {
            into.insert(base2id(base, parts));
        }
    }
}

pub fn day2() {
    let ranges: Vec<_> = include_str!("input/2.txt")
        .split(',')
        .map(|line| {
            let mut parts = line.trim().split('-');
            let lo = parts.next().unwrap().parse::<u64>().unwrap();
            let hi = parts.next().unwrap().parse::<u64>().unwrap();
            assert!(parts.next().is_none());
            (lo, hi)
        })
        .collect();

    let mut count1 = 0;
    let mut count2 = 0;
    for (lo, hi) in ranges {
        let mut invalid = HashSet::new();
        extract(2, lo, hi, &mut invalid);
        count1 += invalid.iter().sum::<u64>();
        
        let mut invalid = HashSet::new();
        for parts in 2..(digits(hi) + 1) {
            extract(parts, lo, hi, &mut invalid);
        }
        count2 += invalid.iter().sum::<u64>();
    }

    println!("[day  2.1]: {}", count1);
    println!("[day  2.2]: {}", count2);
}

#[cfg(test)]
mod test {
    use crate::day2::base2id;

    #[test]
    fn test_base2id() {
        assert_eq!(base2id(123, 1), 123);
        assert_eq!(base2id(123, 2), 123123);
        assert_eq!(base2id(123, 3), 123123123);
        assert_eq!(base2id(123, 4), 123123123123);
    }
}