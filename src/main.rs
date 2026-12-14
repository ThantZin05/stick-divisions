use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// ------------------------------------------------------------
// Algorithm 1: Min Heap
// Always combine the two shortest sticks.
// ------------------------------------------------------------

fn min_cost_heap(lengths: &[i64]) -> i64 {
    assert!(!lengths.is_empty(), "The stick list must not be empty");

    let mut heap: BinaryHeap<Reverse<i64>> = lengths.iter().copied().map(Reverse).collect();

    let mut total_cost = 0_i64;

    while heap.len() > 1 {
        let Reverse(first) = heap.pop().unwrap();
        let Reverse(second) = heap.pop().unwrap();

        let combined = first + second;
        total_cost += combined;

        heap.push(Reverse(combined));
    }

    total_cost
}

// ------------------------------------------------------------
// Algorithm 2: BTreeMap
// Store stick lengths and their frequencies in sorted order.
// ------------------------------------------------------------

fn take_smallest(pieces: &mut BTreeMap<i64, usize>) -> i64 {
    let (&length, &count) = pieces.iter().next().expect("No stick available");

    if count == 1 {
        pieces.remove(&length);
    } else {
        pieces.insert(length, count - 1);
    }

    length
}

fn min_cost_btreemap(lengths: &[i64]) -> i64 {
    assert!(!lengths.is_empty(), "The stick list must not be empty");

    let mut pieces = BTreeMap::new();

    for &length in lengths {
        *pieces.entry(length).or_insert(0) += 1;
    }

    let mut total_cost = 0_i64;

    for _ in 1..lengths.len() {
        let first = take_smallest(&mut pieces);
        let second = take_smallest(&mut pieces);

        let combined = first + second;
        total_cost += combined;

        *pieces.entry(combined).or_insert(0) += 1;
    }

    total_cost
}

// ------------------------------------------------------------
// Input parsing: first values are the total length and n,
// followed by the lengths of the individual sticks.
// ------------------------------------------------------------

fn parse_input(input: &str) -> Vec<i64> {
    let mut tokens = input.split_whitespace();

    let total_length: i64 = tokens
        .next()
        .expect("Missing total stick length")
        .parse()
        .expect("Invalid total stick length");

    let n: usize = tokens
        .next()
        .expect("Missing number of sticks")
        .parse()
        .expect("Invalid number of sticks");

    let lengths: Vec<i64> = tokens
        .take(n)
        .map(|token| token.parse().expect("Invalid stick length"))
        .collect();

    assert!(n > 0, "At least one stick is required");
    assert_eq!(lengths.len(), n, "Incorrect number of stick lengths");
    assert_eq!(
        lengths.iter().sum::<i64>(),
        total_length,
        "Stick lengths do not match the total length"
    );

    lengths
}

// ------------------------------------------------------------
// Benchmark: Each algorithm is measured 7 times per input file.
// The median measurement is reported.
// ------------------------------------------------------------

fn median_time<F>(mut algorithm: F, repetitions: usize) -> Duration
where
    F: FnMut() -> i64,
{
    assert!(repetitions > 0, "At least one measurement is required");

    // One warm-up run is not included in the measurements.
    std::hint::black_box(algorithm());

    let mut measurements = Vec::with_capacity(repetitions);

    for _ in 0..repetitions {
        let start = Instant::now();
        let result = algorithm();
        std::hint::black_box(result);
        measurements.push(start.elapsed());
    }

    measurements.sort_unstable();
    measurements[measurements.len() / 2]
}

fn find_input_files(directory: &Path) -> Vec<PathBuf> {
    let mut input_files = Vec::new();

    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("Could not read {}: {}", directory.display(), error);
            return input_files;
        }
    };

    for entry in entries {
        match entry {
            Ok(entry) => {
                let path = entry.path();

                if path.extension().and_then(|extension| extension.to_str()) == Some("in")
                    && path.with_extension("out").exists()
                {
                    input_files.push(path);
                }
            }
            Err(error) => eprintln!("Could not read a directory entry: {}", error),
        }
    }

    input_files.sort();
    input_files
}

fn run_benchmark() {
    let repetitions = 7;
    let input_directory = Path::new("tests/inout");
    let input_files = find_input_files(input_directory);

    println!("Stick Divisions benchmark");
    println!("Measurements per algorithm: {}", repetitions);
    println!("Reported measurement: median of {} runs", repetitions);
    println!();

    if input_files.is_empty() {
        eprintln!(
            "No .in files found in {}. Check that the CSES test files have been downloaded.",
            input_directory.display()
        );
        return;
    }

    for (index, filename) in input_files.iter().enumerate() {
        let input_text = match fs::read_to_string(filename) {
            Ok(content) => content,
            Err(error) => {
                eprintln!("Could not read {}: {}", filename.display(), error);
                continue;
            }
        };

        let expected: i64 = fs::read_to_string(filename.with_extension("out"))
            .expect("Could not read expected output")
            .trim()
            .parse()
            .expect("Invalid expected output");

        let lengths = parse_input(&input_text);

        // Verify that both algorithms produce the expected answer.
        let heap_result = min_cost_heap(&lengths);
        let btree_result = min_cost_btreemap(&lengths);

        assert_eq!(
            heap_result,
            expected,
            "Min Heap result is incorrect for {}",
            filename.display()
        );

        assert_eq!(
            btree_result,
            expected,
            "BTreeMap result is incorrect for {}",
            filename.display()
        );

        // Benchmark both algorithms on the same input.
        let heap_time = median_time(|| min_cost_heap(&lengths), repetitions);
        let btree_time = median_time(|| min_cost_btreemap(&lengths), repetitions);

        let heap_ms = heap_time.as_secs_f64() * 1_000.0;
        let btree_ms = btree_time.as_secs_f64() * 1_000.0;

        let test_name = filename
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_else(|| "unknown".into());

        println!("Test case {}: {}", index + 1, test_name);
        println!("Number of sticks: {}", lengths.len());
        println!("Minimum total cost: {}", expected);
        println!("Min Heap: {:.3} ms", heap_ms);
        println!("BTreeMap: {:.3} ms", btree_ms);
        println!();
    }
}

// ------------------------------------------------------------
// Main: benchmark mode
// ------------------------------------------------------------

// CSES problem: https://cses.fi/problemset/task/1161/
// CSES Submission : https://cses.fi/problemset/result/19603466/
fn main() {
    if std::env::args().any(|argument| argument == "--benchmark") {
        run_benchmark();
        return;
    }

    let mut input = String::new();

    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read input");

    let lengths = parse_input(&input);
    let answer = min_cost_heap(&lengths);

    println!("{}", answer);
}

// ------------------------------------------------------------
// Unit tests for both algorithms and the input parser
// ------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::{min_cost_btreemap, min_cost_heap, parse_input};

    #[test]
    fn sample_input_returns_thirteen() {
        let lengths = vec![2, 3, 3];

        assert_eq!(min_cost_heap(&lengths), 13);
        assert_eq!(min_cost_btreemap(&lengths), 13);
    }

    #[test]
    fn one_stick_returns_zero() {
        let lengths = vec![8];

        assert_eq!(min_cost_heap(&lengths), 0);
        assert_eq!(min_cost_btreemap(&lengths), 0);
    }

    #[test]
    fn two_equal_sticks() {
        let lengths = vec![5, 5];

        assert_eq!(min_cost_heap(&lengths), 10);
        assert_eq!(min_cost_btreemap(&lengths), 10);
    }

    #[test]
    fn four_equal_sticks() {
        let lengths = vec![1, 1, 1, 1];

        assert_eq!(min_cost_heap(&lengths), 8);
        assert_eq!(min_cost_btreemap(&lengths), 8);
    }

    #[test]
    fn different_stick_lengths() {
        let lengths = vec![1, 2, 3, 4];

        assert_eq!(min_cost_heap(&lengths), 19);
        assert_eq!(min_cost_btreemap(&lengths), 19);
    }

    #[test]
    fn both_algorithms_agree_on_various_inputs() {
        let test_cases = vec![
            vec![2, 3, 3],
            vec![1, 1, 1, 1],
            vec![4, 5, 6, 7],
            vec![10, 20, 30, 40, 50],
            vec![8],
        ];

        for lengths in test_cases {
            assert_eq!(min_cost_heap(&lengths), min_cost_btreemap(&lengths));
        }
    }

    #[test]
    fn parser_reads_the_stick_lengths() {
        let lengths = parse_input("8 3\n2 3 3\n");

        assert_eq!(lengths, vec![2, 3, 3]);
    }
}
