use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;


#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub aspect_ratio: Option<f64>,
    pub size: (u32, u32),
    pub sample_count: usize,
    pub save_path: String,
    pub calc_depth: usize,
}

impl Config {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, ron::Error> {
        let reader = BufReader::new(File::open(path)?);
        ron::de::from_reader(reader)
    }
}