use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);

    let input_path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("Usage: url_bucketer <input_file> <filter1> [filter2 ... filterN]");
            std::process::exit(2);
        }
    };

    let filters: Vec<String> = args.collect();
    if filters.is_empty() {
        eprintln!("Please provide at least one filter parameter.");
        eprintln!("Usage: url_bucketer <input_file> <filter1> [filter2 ... filterN]");
        std::process::exit(2);
    }

    // Prepare writers: one per filter + one "other"
    let mut writers: Vec<(String, BufWriter<File>)> = Vec::with_capacity(filters.len() + 1);

    for f in &filters {
        let out_name = format!("filtered_{}.txt", sanitize_for_filename(f));
        let file = File::create(&out_name)?;
        writers.push((out_name, BufWriter::new(file)));
    }

    let other_name = "filtered_other.txt".to_string();
    let other_file = File::create(&other_name)?;
    let mut other_writer = BufWriter::new(other_file);

    // Read input synchronously, stream processing (no buffering whole file)
    let input_file = File::open(&input_path)?;
    let reader = BufReader::new(input_file);

    let mut total_lines: u64 = 0;
    let mut https_lines: u64 = 0;
    let mut bucket_counts: Vec<u64> = vec![0; filters.len()];
    let mut other_count: u64 = 0;

    for line in reader.lines() {
        total_lines += 1;
        let line = line?;

        // Only lines that start with https
        if !line.starts_with("https") {
            continue;
        }
        https_lines += 1;

        // Bucket by first matching filter (substring match)
        let mut matched = false;
        for (i, filt) in filters.iter().enumerate() {
            if line.contains(filt) {
                writeln!(writers[i].1, "{}", line)?;
                bucket_counts[i] += 1;
                matched = true;
                break; // "first match wins"
            }
        }

        if !matched {
            writeln!(other_writer, "{}", line)?;
            other_count += 1;
        }

        // If you want "match ALL filters" instead of first match wins:
        // - remove `break;`
        // - and change logic so a line can be written to multiple writers,
        //   and only go to "other" if it matched none.
    }

    // Flush everything explicitly
    for (_, w) in writers.iter_mut() {
        w.flush()?;
    }
    other_writer.flush()?;

    // Print summary
    eprintln!("Input: {}", input_path);
    eprintln!("Total lines read: {}", total_lines);
    eprintln!("Lines starting with 'https': {}", https_lines);

    for (i, (out_name, _)) in writers.iter().enumerate() {
        eprintln!("  -> {}: {}", out_name, bucket_counts[i]);
    }
    eprintln!("  -> {}: {}", other_name, other_count);

    Ok(())
}

/// Make a safe-ish filename chunk from an arbitrary filter string.
/// Keeps ASCII letters/digits, turns everything else into '_', collapses repeats.
fn sanitize_for_filename(s: &str) -> String {
    if s.is_empty() {
        return "empty".to_string();
    }

    let mut out = String::with_capacity(s.len());
    let mut prev_underscore = false;

    for ch in s.chars() {
        let ok = ch.is_ascii_alphanumeric();
        if ok {
            out.push(ch.to_ascii_lowercase());
            prev_underscore = false;
        } else if !prev_underscore {
            out.push('_');
            prev_underscore = true;
        }
    }

    // Trim leading/trailing underscores
    while out.starts_with('_') {
        out.remove(0);
    }
    while out.ends_with('_') {
        out.pop();
    }

    if out.is_empty() {
        "filter".to_string()
    } else {
        out
    }
}
