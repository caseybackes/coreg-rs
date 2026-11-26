use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Deserialize)]
struct FrameMetadata {
    timestamp: u64,
    width: u32,
    height: u32,
    bpp: u8,
}

fn main() -> ExitCode {
    let mut args = env::args_os();
    let program = args.next().unwrap_or_default();
    let Some(directory) = args.next() else {
        eprintln!("Usage: {} <frame-directory>", PathBuf::from(program).display());
        return ExitCode::FAILURE;
    };
    if args.next().is_some() {
        eprintln!("Please provide exactly one frame directory.");
        return ExitCode::FAILURE;
    }

    let directory = PathBuf::from(directory);
    match directory.metadata() {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            eprintln!("Not a directory: {}", directory.display());
            return ExitCode::FAILURE;
        }
        Err(error) => {
            eprintln!("Cannot access directory {}: {error}", directory.display());
            return ExitCode::FAILURE;
        }
    }

    let metadata_path = directory.join("metadata.txt");
    let file = match File::open(&metadata_path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Cannot open {}: {error}", metadata_path.display());
            return ExitCode::FAILURE;
        }
    };
    let records: HashMap<String, FrameMetadata> = match serde_json::from_reader(BufReader::new(file)) {
        Ok(records) => records,
        Err(error) => {
            eprintln!("Cannot parse {}: {error}", metadata_path.display());
            return ExitCode::FAILURE;
        }
    };

    let mut frames: Vec<_> = records.into_iter().collect();
    frames.sort_by(|(name_a, a), (name_b, b)| {
        a.timestamp.cmp(&b.timestamp).then_with(|| name_a.cmp(name_b))
    });

    println!("Frame directory: {}", directory.display());
    println!("Frames in metadata: {}", frames.len());
    for (name, frame) in frames.iter().take(5) {
        println!(
            "{}  timestamp={}  {}x{}  bpp={}",
            name, frame.timestamp, frame.width, frame.height, frame.bpp
        );
    }
    let Some((name, frame)) = frames.first() else {
        eprintln!("No frames found in metadata.");
        return ExitCode::FAILURE;
    };
    if frame.bpp != 8 {
        eprintln!("First frame has {} bits per pixel; this reader currently supports 8.", frame.bpp);
        return ExitCode::FAILURE;
    }
    let expected_size = u64::from(frame.width) * u64::from(frame.height);
    if expected_size == 0 {
        eprintln!("First frame has zero width or height.");
        return ExitCode::FAILURE;
    }
    let image_path = directory.join(name);
    let pixels = match std::fs::read(&image_path) {
        Ok(pixels) => pixels,
        Err(error) => {
            eprintln!("Cannot read {}: {error}", image_path.display());
            return ExitCode::FAILURE;
        }
    };
    println!("First frame: {name}");
    println!("Expected bytes: {expected_size}");
    println!("Actual bytes:   {}", pixels.len());
    if pixels.len() as u64 != expected_size {
        eprintln!("Frame size does not match metadata.");
        return ExitCode::FAILURE;
    }
    let min = pixels.iter().min().expect("non-empty frame");
    let max = pixels.iter().max().expect("non-empty frame");
    println!("Pixel range: {min}..={max}");
    ExitCode::SUCCESS
}
