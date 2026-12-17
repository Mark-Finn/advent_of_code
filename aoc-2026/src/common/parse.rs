use std::fmt::Debug;
use std::str::FromStr;
use regex::{regex};

pub fn extract_numbers<'a, T>(input: &'a str) -> impl Iterator<Item = T> + 'a
where
    T: FromStr,
    T::Err: Debug,
{
    regex!(r"\d+")
        .find_iter(input)
        .filter_map(|m| m.as_str().parse::<T>().ok())
}