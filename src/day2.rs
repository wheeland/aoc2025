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

const fn id2base(n: u64) -> u64 {
    let d = digits(n);
    assert!(d > 0 && d % 2 == 0);
    n / 10u64.pow(d / 2)
}

const fn base2id(n: u64) -> u64 {
    n * (10u64.pow(digits(n)) + 1)
}

const _: () = assert!(id2base(123999) == 123);
const _: () = assert!(base2id(123) == 123123);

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

    let mut count = 0;
    for (mut lo, mut hi) in ranges {
        if digits(lo) % 2 != 0 {
            lo = 10u64.pow(digits(lo));
        }
        
        if digits(hi) % 2 != 0 {
            hi = 10u64.pow(digits(hi) - 1) - 1;
        }

        if lo < hi {
            let mut lo_b = id2base(lo);
            if base2id(lo_b) < lo {
                lo_b += 1;
            }

            let mut hi_b = id2base(hi);
            if base2id(hi_b) > hi {
                hi_b -= 1;
            }
            
            assert!(base2id(lo_b) >= lo);
            assert!(base2id(hi_b) <= hi);

            for b in lo_b..(hi_b + 1) {
                count += base2id(b);
            }
        }
    }

    println!("[day  2.1]: {}", count);
}