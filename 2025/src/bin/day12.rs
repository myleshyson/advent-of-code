use aoc_2025::run_day;

fn part1(input: &str) -> u32 {
    let re = regex::Regex::new(r"^(?P<shapes>[\s\S]*?\n)\n(?P<grids>\dx\d:[\s\S]*)").unwrap();
    let capture = re.captures(input).unwrap();
    let shapes = capture.name("shapes").unwrap().as_str().trim();
    let grids = capture.name("grids").unwrap().as_str().trim();

    println!("{shapes}\n\n{grids}");
    0
}

fn part2(input: &str) -> u32 {
    0
}

fn main() {
    run_day(12, part1, part2);
}
