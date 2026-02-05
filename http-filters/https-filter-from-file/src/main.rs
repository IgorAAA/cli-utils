use std::env;
use std::fs::File;
use std::io::*;

fn main() {
    let path = env::args()
        .nth(1)
        .expect("Usage: https_filter <input_file>");

    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let output = File::create("filtered_urls.txt").unwrap();
    let mut writer = BufWriter::new(output);

    for line in reader.lines() {
        let line = line.unwrap();
        if line.starts_with("https") {
            writeln!(writer, "{}", line).unwrap();
        }
    }

    let _ = writer.flush();
}
