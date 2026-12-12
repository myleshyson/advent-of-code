pub mod aoc {
    use reqwest::header::COOKIE;

    pub fn get_input(day: u64) -> Result<String, reqwest::Error> {
        let client = reqwest::blocking::Client::new();

        client.get(format!("https://adventofcode.com/2026/day/{day}/input"))
            .header(COOKIE, "session=53616c7465645f5fd6694385ac54feb3fa432b524561ce865d7dd3c8ce1e45e539bf77543facad94753b8c7f1f2637a94640b6457424a04d57d3014c0584671a")
            .send()?
            .text()
    }
}
