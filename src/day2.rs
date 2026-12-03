use std::collections::HashMap;
use crate::counter_hashmap;

fn index_from_waypoint(char: char) -> u64 {
    match char {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => 0,
    }
}

fn steps_until_next_waypoint(current: &u64, next: u64) -> u64 {

    if *current == next {
        return 6;
    } else if *current > next {
        return 6 - *current + next;
    }
    return next - *current;
}

pub fn solve(raw_input: String) -> (u64, u64) {
    let input: Vec<u64> = raw_input
        .chars()
        .map(&|waypoint| index_from_waypoint(waypoint))
        .collect();
    
    let mut part1 = 0;
    let mut current_waypoint = 0;
    for next_waypoint in &input {
        part1 += steps_until_next_waypoint(&current_waypoint, *next_waypoint);
        current_waypoint = *next_waypoint;
    }

    let mut waypoint_count_map: HashMap<u64, u64> = HashMap::default();
    for waypoint in &input {
        counter_hashmap::increment_key_count(&mut waypoint_count_map, *waypoint);
    }

    let mut sorted_waypoint_counts: Vec<(u64, u64)> = waypoint_count_map.into_iter().collect();
    sorted_waypoint_counts.sort_by_key(|waypoint| waypoint.0);

    let mut part2 = 0;
    for waypoint in &sorted_waypoint_counts {
        part2 += waypoint.1 * 6;
    }
    part2 -= sorted_waypoint_counts.len() as u64;
    return (part1, part2);
}
