pub fn day1() {
    let mut dial = (i64::MAX / 2) - ((i64::MAX / 2) % 100) + 50;
    let mut count1 = 0;
    let mut count2 = 0;

    for line in include_str!("input/1.txt")
        .split('\n')
        .filter(|l| !l.is_empty())
    {
        let sign = match line.chars().nth(0).unwrap() {
            'L' => -1,
            'R' => 1,
            _ => panic!("ooph"),
        };
        let mag = line[1..].parse::<i64>().unwrap();
        assert!(mag != 0);

        count2 += mag.abs() / 100;
        let mag = mag % 100;
        
        let dial_new = dial + sign * mag;
        assert!(dial_new > 0);

        if dial_new % 100 == 0 {
            assert!(dial % 100 != 0);
            count1 += 1;
        } else if dial % 100 != 0 {
            count2 += ((dial / 100) - (dial_new / 100)).abs();
        }
        dial = dial_new;
    }

    println!("[day  1.1]: {}", count1);
    println!("[day  1.2]: {}", count1 + count2);
}