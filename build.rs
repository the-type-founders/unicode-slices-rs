use std::fs::File;
use std::io::Write;
use std::path::Path;

#[derive(serde::Deserialize)]
struct Data {
    languages: Vec<Language>,
}

#[derive(serde::Deserialize)]
struct Language {
    code: String,
    name: String,
    scripts: Vec<String>,
    slices: Vec<Vec<[u32; 2]>>,
}

const DATA: &str = include_str!("vendor/nam-files/data.json");

macro_rules! ok(($result:expr) => ($result.unwrap()));

fn main() {
    let root = ok!(std::env::var("OUT_DIR"));
    let path = Path::new(&root).join("data.rs");
    let mut file = ok!(File::create(&path));
    let data: Data = ok!(serde_json::from_str(DATA));
    let languages = data
        .languages
        .into_iter()
        .map(|language| {
            let total = language
                .slices
                .iter()
                .flatten()
                .map(|[start, end]| (end - start) as usize)
                .sum::<usize>();
            let slices = language
                .slices
                .into_iter()
                .map(|ranges| format!("&[{}]", write(ranges)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "Record {{ code: {:?}, name: {:?}, scripts: &{:?}, total: {total}, \
                 slices: &[{slices}] }}",
                language.code, language.name, language.scripts,
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    ok!(writeln!(file, "const DATA: &[Record] = &[{languages}];"));
}

fn write(ranges: Vec<[u32; 2]>) -> String {
    ranges
        .into_iter()
        .map(|[start, end]| format!("[{start},{}]", end - 1))
        .collect::<Vec<_>>()
        .join(",")
}
