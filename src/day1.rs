use crate::counter_hashmap;
use std::collections::hash_map::HashMap;
use std::vec::Vec;

pub fn solve(raw_input: String) -> (u64, u64) {
    let input = raw_input.lines();

    let mut id_count_map: HashMap<u64, u64> = HashMap::default();
    for id in input {
        counter_hashmap::increment_key_count(&mut id_count_map, id.parse().unwrap());
    }

    let mut sorted_id_count: Vec<(u64, u64)> = id_count_map.into_iter().collect();
    sorted_id_count.sort_by_key(|&(_id, count)| std::cmp::Reverse(count));

    let most_common_ids = sorted_id_count.get(..3).unwrap();
    let part1 = most_common_ids.iter().map(|&(id, _count)| id).product();

    let least_common_ids = sorted_id_count.get(sorted_id_count.len() - 3..).unwrap();
    let part2 = least_common_ids.iter().map(|&(id, _count)| id).product();

    return (part1, part2);
}
