use std::{cmp::Ordering, collections::HashMap};

#[derive(Debug)]
pub struct Statistic {
    median: Option<i32>,
    mode: Option<i32>,
}

impl Statistic {
    pub fn from(v: &Vec<i32>) -> Self {
        Self {
            median: calculate_median(v),
            mode: calculate_mode(v),
        }
    }
}

enum Parity {
    Even,
    Odd,
}

impl Parity {
    fn from(num: usize) -> Self {
        match num % 2 {
            0 => Self::Even,
            1 => Self::Odd,
            _ => todo!(),
        }
    }
}

fn calculate_median(vet: &[i32]) -> Option<i32> {
    if !vet.is_sorted() || vet.is_empty() {
        return None;
    }
    let len = vet.len();
    match Parity::from(len) {
        Parity::Even => {
            let n1 = vet[len / 2 - 1];
            let n2 = vet[len / 2];
            Some(average(n1, n2))
        }
        Parity::Odd => Some(vet[len / 2]),
    }
}

fn average(n1: i32, n2: i32) -> i32 {
    (n1 + n2) / 2
}

fn calculate_mode(vet: &[i32]) -> Option<i32> {
    if vet.is_empty() {
        return None;
    }
    let mut map = HashMap::with_capacity(vet.len());
    for i in vet {
        map.entry(*i).and_modify(|c| *c += 1).or_insert(1);
    }
    let result = map.iter().fold(
        (0, 0, false),
        |(max_key, max_value, tie), (key, val)| match val.cmp(&max_value) {
            Ordering::Greater => (*key, *val, false),
            Ordering::Equal => (*key, *val, true),
            Ordering::Less => (max_key, max_value, tie),
        },
    );
    if result.2 { None } else { Some(result.0) }
}
