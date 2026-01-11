use nom::character::complete::line_ending;
use nom::combinator::map;
use nom::IResult;
use nom::multi::separated_list1;
use nom::sequence::tuple;
use pathfinding::num_traits::{abs, signum};
use crate::*;
use crate::day::nom_parsed_bytes;
use crate::parse_helpers::{parse_signed_nr_bytes, parse_unsigned_nr_bytes};


fn parse_directions(input: &[u8]) -> IResult<&[u8], i32> {
   Ok((&input[1..], if input[0] == b'L' {  -1 } else { 1 }))
}

fn parse_line(input: &[u8]) -> IResult<&[u8], i32> {
   map(tuple((parse_directions, parse_unsigned_nr_bytes::<i32>)), |(f, n)| f * n)(input)
}

fn parse_input(input: &[u8]) -> IResult<&[u8], Vec<i32>> {
   separated_list1(line_ending, parse_line)(input)
}

parsed_day!(nom_parsed_bytes(parse_input), solve);

fn solve(input: Vec<i32>) -> String {

   let mut position = 50;
   let mut zeros_reached = 0;
   let mut zero_passes = 0;

   for offset in input{
      let new_position= position + offset;
      if signum(new_position) != signum(position) {
         zero_passes += 1;
      }

      zero_passes += abs(new_position / 100);

      position = new_position % 100;
      if position == 0 {
         zeros_reached += 1;
         zero_passes -= 1;
      }
   }

   format!("{} {}", zeros_reached, zero_passes)
}