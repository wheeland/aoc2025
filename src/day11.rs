use std::collections::HashMap;

const DAC: usize = 1;
const FFT: usize = 2;
type Paths = [usize; 4];

fn compute_paths(
    from: &'static str,
    devices: &HashMap<&'static str, Vec<&'static str>>,
    paths: &mut HashMap<&'static str, Paths>,
) -> Paths {
    if from == "out" {
        [1, 0, 0, 0]
    } else if let Some(paths) = paths.get(from) {
        *paths
    } else {
        let mut result = devices
            .get(from)
            .unwrap()
            .iter()
            .map(|next| compute_paths(next, devices, paths))
            .fold([0; 4], |a, b| {
                [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
            });

        if from == "dac" {
            result[DAC] += result[0];
            result[DAC | FFT] += result[FFT];
            result[0] = 0;
            result[FFT] = 0;
        }

        if from == "fft" {
            result[FFT] += result[0];
            result[FFT | DAC] += result[DAC];
            result[0] = 0;
            result[DAC] = 0;
        }

        paths.insert(from, result);
        result
    }
}

pub fn day11() {
    let devices: HashMap<_, _> = include_str!("input/11.txt")
        .split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut parts = line.split(": ");
            let name = parts.next().unwrap();
            let connections: Vec<_> = parts.next().unwrap().split(' ').collect();
            (name, connections)
        })
        .collect();

    let task1 = compute_paths("you", &devices, &mut HashMap::new())
        .iter()
        .sum::<usize>();
    let task2 = compute_paths("svr", &devices, &mut HashMap::new())[DAC | FFT];

    println!("[day 11.1]: {}", task1);
    println!("[day 11.2]: {}", task2);
}
