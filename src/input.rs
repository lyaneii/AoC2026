// use reqwest::{header::HeaderMap, header::HeaderValue};

pub fn get(day: u16, file_as_input: &str) -> Result<String, std::io::Error> {
    let input_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(".aoc_input")
        .join(day.to_string())
        .join(file_as_input);

    match std::fs::read_to_string(&input_path) {
        Ok(input) => Ok(input),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            get_from_web(day, file_as_input == "example")
        }
        Err(error) => Err(error),
    }
}

fn get_from_web(_day: u16, _get_example: bool) -> Result<String, std::io::Error> {
    // const BASE_URL: &str = "https://adventofcode.com/2026/day/";
    // let _load_env = dotenvy::dotenv();
    // let mut headers = HeaderMap::new();
    // headers.insert(
    //     reqwest::header::COOKIE,
    //     HeaderValue::from_static(&dotenvy::var("AOC_SESSION_COOKIE").unwrap()),
    // );
    // headers.insert(
    //     reqwest::header::USER_AGENT,
    //     HeaderValue::from_static(&dotenvy::var("AOC_USER_AGENT_VALUE").unwrap()),
    // );

    // let client = reqwest::blocking::ClientBuilder::new()
    //     .default_headers(headers)
    //     .build();

    let dummy = String::new();

    Ok(dummy)
}
