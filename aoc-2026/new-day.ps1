
$ErrorActionPreference = "Stop"

# Find project directories
$projectRoot = $PSScriptRoot
$daysDir = Join-Path $projectRoot "src/days"
$mainFile = Join-Path $projectRoot "src/main.rs"

# Find existing days
$existingDays = Get-ChildItem $daysDir -Directory |
    Where-Object { $_.Name -match '^day(\d+)$' } |
    ForEach-Object { [int]$Matches[1] }

$nextDay = if ($existingDays) {
    ($existingDays | Measure-Object -Maximum).Maximum + 1
} else {
    1
}

$dayName = "day" + $nextDay.ToString("00")
$dayDir = Join-Path $daysDir $dayName

if (Test-Path $dayDir) {
    throw "$dayName already exists!"
}

Write-Host "Creating $dayName..." -ForegroundColor Cyan

# Create directory
New-Item -ItemType Directory -Path $dayDir | Out-Null

# Create files
@'
mod solution;

const INPUT: &str = include_str!("input.txt");
const EXAMPLE: &str = include_str!("example.txt");

pub fn run(use_example: bool) {
    let input = if use_example { EXAMPLE } else { INPUT };

    println!("Day DAY_NUMBER");
    println!("Part 1: {}", solution::part1(input));
    println!("Part 2: {}", solution::part2(input));
}
'@.Replace("DAY_NUMBER", "$nextDay") |
    Set-Content (Join-Path $dayDir "mod.rs")

@'
pub fn part1(input: &str) -> i32 {
    todo!()
}

pub fn part2(input: &str) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("example.txt");

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
'@ | Set-Content (Join-Path $dayDir "solution.rs")

New-Item -ItemType File -Path (Join-Path $dayDir "input.txt") | Out-Null
New-Item -ItemType File -Path (Join-Path $dayDir "example.txt") | Out-Null

# Completely regenerate main.rs
$mainContent = @'
use std::time::Instant;

mod days {
DAY_MODULES
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let day = args
        .get(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(1);

    let use_example = args
        .get(2)
        .is_some_and(|s| s == "example");

    let start = Instant::now();

    match day {
DAY_MATCHES
        _ => panic!("Day {} not implemented", day),
    }

    println!("Runtime: {:?}", start.elapsed());
}
'@

$modules = @()
$matchLines = @()

$allDays = Get-ChildItem $daysDir -Directory |
    Where-Object { $_.Name -match '^day(\d+)$' } |
    Sort-Object { [int]($_.Name.Substring(3)) }

foreach ($existingDay in $allDays) {
    $number = [int]$existingDay.Name.Substring(3)
    $name = $existingDay.Name

    $modules += "    pub mod $name;"
    $matchLines += "        ${number} => days::$name::run(use_example),"
}

$mainContent = $mainContent.Replace(
    "DAY_MODULES",
    ($modules -join "`r`n")
)

$mainContent = $mainContent.Replace(
    "DAY_MATCHES",
    ($matchLines -join "`r`n")
)

Set-Content -Path $mainFile -Value $mainContent
