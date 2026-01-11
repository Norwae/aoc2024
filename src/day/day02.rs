use std::collections::{HashMap, HashSet};
use std::num::NonZero;
use lazy_static::lazy_static;
use nom::bytes::complete::tag;
use nom::combinator::map;
use nom::IResult;
use nom::multi::separated_list1;
use nom::sequence::tuple;
use crate::*;
use crate::collections::ArrayBag;
use crate::day::nom_parsed_bytes;
use crate::parse_helpers::parse_unsigned_nr_bytes;

#[derive(Debug)]
struct IdRange(usize, usize);

/*
0: []
1: [1] // 11 -> 1, 1, 13 -> 1,3
2: [1] // 101 -> 1, 0, 1, 111 -> 1, 1, 1
3: [1, 2] // 1231 -> 1, 2, 3, 1 || 12, 31, 1212 -> 1,2,1,2 || 12, 12
4: [1]: 12345
5: [1,2,3]
6: [1]
7: [1,2, 4]
8: [1, 3]
9: [1, 2, 5]
10: [1]
11: [1, 2, 3, 4, 6]
12: [1]
13: [1, 2, 7]
14: [1, 3, 5]
 */

lazy_static! {
    static ref PRIME_FACTORS_PER_10_LOG: Vec<Vec<u32>> = vec![
        vec![],
        vec![1],
        vec![1],
        vec![2, 1],
        vec![1],
        vec![3, 2, 1],
        vec![1],
        vec![4, 2, 1],
        vec![3, 1],
        vec![5, 2, 1],
        vec![1],
        vec![6, 4, 3, 2, 1],
        vec![1],
        vec![7, 2, 1],
        vec![5, 3, 1],
    ];
}

fn parse_id_range(input: &[u8]) -> IResult<&[u8], IdRange> {
    map(
        tuple((parse_unsigned_nr_bytes, tag("-"), parse_unsigned_nr_bytes)), |(min, _, max)| IdRange(min, max))(input)
}

fn parse_input(input: &[u8]) -> IResult<&[u8], Vec<IdRange>> {
    let (rest, mut ranges) = separated_list1(tag(","), parse_id_range)(input)?;
    ranges.sort_by_key(|r| r.1);
    dbg!(&ranges);
    let mut unified_ranges = Vec::new();
    let mut current = ranges.pop().unwrap();

    while let Some(previous_range) = ranges.pop() {
        if previous_range.1 >= current.1 - 1 {
            current.0 = current.0.min(previous_range.0);
            dbg!(&current);
        } else {
            unified_ranges.push(current);
            dbg!(&unified_ranges);
            current = previous_range
        }
    }

    unified_ranges.push(current);
    dbg!(&unified_ranges);

    Ok((rest, unified_ranges))
}

parsed_day!(nom_parsed_bytes(parse_input), part2);

fn is_invalid(id: usize) -> bool {
    let length = id.ilog10();

    if length % 2 == 1 {
        let split = (length + 1) / 2;
        let ten_exp = 10usize.pow(split);
        let prefix = id / ten_exp;
        let suffix = id % ten_exp;

        prefix == suffix
    } else {
        false
    }
}

fn part1(input: &mut Vec<IdRange>) -> usize {
    let mut storage = ArrayBag::<usize, 1024>::default();
    for id_range in input {
        for id in id_range.0 ..= id_range.1 {
            if is_invalid(id) {
                storage.insert_if_absent(id);
            }
        }
    }

    storage.iter().sum()
}

fn is_invalid_extended(id: usize) -> Option<NonZero<u32>> {
    let candidate_lengths = &PRIME_FACTORS_PER_10_LOG[id.ilog10() as usize];

    'outer: for l in candidate_lengths {
        let ten_exp = 10usize.pow(*l);
        let suffix = id % ten_exp;
        let mut all_prefixes = id / ten_exp;

        while all_prefixes > 0 {
            let prefix = all_prefixes % ten_exp;
            if prefix != suffix {
                continue 'outer;
            }

            all_prefixes /= ten_exp;
        }

        return Some(NonZero::new(*l).unwrap());
    }
    None
}

fn part2(input: Vec<IdRange>) -> String {
    let mut storage_part_1 = HashSet::new();
    let mut storage_part_2 = HashSet::new();
    let mut tests = 0;
    for id_range in input {
        for id in id_range.0 ..= id_range.1 {
            tests += 1;
            if let Some(length) = is_invalid_extended(id) {
                storage_part_2.insert(id);
                let expected_length = NonZero::new((id.ilog10() + 1) / 2).unwrap();
                if length == expected_length {
                    storage_part_1.insert(id);
                }
            }
        }
    }

    format!("Part1: {}, Part2:  {}", storage_part_1.iter().sum::<usize>(),  storage_part_2.iter().sum::<usize>())
}