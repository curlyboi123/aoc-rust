use std::collections::HashMap;

use anyhow::Result;

pub fn solve(file_string: &str) -> Result<(String, String)> {
    Ok((
        part1(file_string).to_string(),
        part2(file_string).to_string(),
    ))
}

fn part1(file_string: &str) -> u64 {
    let answers: Vec<Vec<&str>> = file_string
        .split("\n\n")
        .map(|group| group.split_whitespace().collect())
        .collect();

    let mut total_answer_count: u64 = 0;

    for (group_idx, group) in answers.iter().enumerate() {
        log::debug!("Group {group_idx}");
        let mut group_answer_count: HashMap<char, usize> = HashMap::new();

        for (person_idx, &person_answers) in group.iter().enumerate() {
            log::debug!("Person {person_idx}: {person_answers}");
            for answer in person_answers.chars() {
                group_answer_count
                    .entry(answer)
                    .and_modify(|cnt| *cnt += 1)
                    .or_insert(1);
            }
        }
        log::debug!("Group answer count: {group_answer_count:?}");
        let group_total = group_answer_count.keys().len();

        total_answer_count += u64::try_from(group_total).unwrap();
    }
    total_answer_count
}

fn part2(file_string: &str) -> u64 {
    let answers: Vec<Vec<&str>> = file_string
        .split("\n\n")
        .map(|group| group.split_whitespace().collect())
        .collect();
    log::info!("Answers: ");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day06_sample.txt");

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 11);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
