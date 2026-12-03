use std::cmp::Eq;
use std::collections::HashMap;
use std::hash::Hash;

pub fn increment_key_count<Key>(map: &mut HashMap<Key, u64>, key: Key)
where
    Key: Hash,
    Key: Eq,
{
    *map.entry(key).or_default() += 1;
}
