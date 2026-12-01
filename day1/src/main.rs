use std::{collections::HashMap, fs, process::exit};

use crate::Order::{Ascending, Descending};

struct Count {
    count: i32,
    value: i32,
}

#[derive(PartialEq, Eq)]
enum Order {
    Descending,
    Ascending,
}

fn main() {
    let input_string = fs::read_to_string("input.txt");
    if input_string.is_err() {
        println!("Error reading the file");
        exit(84)
    }
    let input_string = input_string.unwrap();
    let mut input_numbers = Vec::new();
    for n in input_string.split("\n") {
        if n.is_empty() {
            continue;
        }
        if let Ok(value) = n.parse::<i32>() {
            input_numbers.push(value);
        } else {
            println!("Could not parse value: {}", n);
            exit(84);
        }
    }
    let result = most_3_common_ids(&input_numbers, Descending);
    println!(
        "Most common ids result is: {:?} and all multiplied give: {}",
        result,
        result.iter().rfold(1, |acc, &x| acc * x)
    );
    let result = most_3_common_ids(&input_numbers, Ascending);
    println!(
        "Less common ids result is: {:?} and all multiplied give: {}",
        result,
        result.iter().rfold(1, |acc, &x| acc * x)
    );
}

fn most_3_common_ids(ids: &Vec<i32>, order: Order) -> Vec<i32> {
    let mut map: HashMap<&i32, Count> = HashMap::new();

    for id in ids.iter() {
        if let Some(value) = map.get(id) {
            map.insert(
                id,
                Count {
                    count: value.count + 1,
                    value: *id,
                },
            );
        } else {
            map.insert(
                id,
                Count {
                    count: 1,
                    value: *id,
                },
            );
        }
    }
    let mut result = Vec::from_iter(map.iter());
    if order == Descending {
        result.sort_by(|a, b| a.1.count.cmp(&b.1.count).reverse());
    } else {
        result.sort_by(|a, b| a.1.count.cmp(&b.1.count));
    }
    let mut final_3_value = Vec::new();
    (0..3).for_each(|i| {
        final_3_value.push(result[i].1.value);
    });
    final_3_value
}
