use std::{fs::{self, create_dir, create_dir_all}, io::Result, path::Path};

use chrono::Utc;

use crate::benchmark::BenchmarkResult;

#[derive(serde::Serialize)]
pub struct RunMetadata {
    pub warmups: usize,
    pub repetitions: usize,
    pub seed: u64,
    pub opt_level: u8,
}



pub fn save_run(
    results: &[BenchmarkResult],
    metadata: &RunMetadata,
    label: Option<&str>,
) -> Result<()>{

    let run_id = make_run_id(label, Some(metadata.opt_level));
    let run_dir = Path::new("runs").join(run_id);

    create_dir_all("runs")?;
    create_dir(&run_dir)?;
 
    save_measurements(&run_dir, results)?;
    save_summary(&run_dir, results)?;
    save_metadata(&run_dir, metadata)?;

    Ok(())
}



fn save_measurements(
    directory: &Path,
    results: &[BenchmarkResult],
) -> Result<()>{

    let path = directory.join("measurements.csv");

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["size", "trial", "elapsed_ms"])?;

    for r in results {
        for (index, elapsed) in r.measurements.iter().enumerate() {
            writer.serialize((
                r.size,
                index + 1,
                elapsed.as_millis(),
            ))?;
        }
    }

    writer.flush()?;

    Ok(())
}



fn save_summary(
    directory: &Path,
    results: &[BenchmarkResult],
) -> Result<()> {

    let path = directory.join("summary.csv");

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["size", "samples", "min_ms", "median_ms", "max_ms"])?;
 
    for r in results {
        writer.serialize((
            r.size,
            r.measurements.len(),
            r.measurements.iter().min().unwrap().as_millis(),
            r.median.as_millis(),
            r.measurements.iter().max().unwrap().as_millis(),

        ))?;
    }
 
    writer.flush()?;

    Ok(())
}



fn save_metadata(
    directory: &Path,
    metadata: &RunMetadata,
) -> Result<()> {

    let json = serde_json::to_string_pretty(metadata)?;
    
    fs::write(directory.join("metadata.json"), json)?;

    Ok(())
}



pub fn make_run_id(label: Option<&str>, opt_level: Option<u8>) -> String {

    let label = label.unwrap_or("baseline");

    let timestamp = Utc::now().format("%Y%m%dT%H%M%S%3fZ").to_string();
    
    match opt_level {
        Some(level) => format!("{timestamp}-{label}-opt{level}"),
        None => format!("{timestamp}-{label}")
    }
}
