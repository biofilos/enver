use clap::Parser;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

/// A tool to parse and manage environment secrets
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the JSON file containing secrets
    #[arg(short, long)]
    file: PathBuf,
    #[arg(short, long)]
    tags: Option<String>,
    #[arg(short, long)]
    name: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
struct Secret {
    name: String,
    value: String,
    tags: Vec<String>,
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Secrets(Vec<Secret>);

impl fmt::Display for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for secret in self.iter() {
            writeln!(f, "{}", secret)?;
        }
        Ok(())
    }
}

impl Secrets {
    fn iter(&self) -> impl Iterator<Item = &Secret> {
        self.0.iter()
    }
    fn filter_by_tag(&self, tag: &str) -> Secrets {
        Secrets(
            self.iter()
                .filter(|s| s.tags.contains(&tag.to_string()))
                .cloned()
                .collect(),
        )
    }
    fn get_by_name(&self, name: &str) -> Option<&Secret> {
        self.iter().find(|s| s.name == name)
    }
    fn list(&self) {
        for s in self.iter() {
            println!("{}", s)
        }
    }
}

fn parse_env(filename: PathBuf) -> Result<Secrets, Box<dyn Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let secrets = serde_json::from_reader(reader)?;
    Ok(secrets)
}

fn main() {
    let args = Args::parse();
    let envs = match parse_env(args.file) {
        Ok(envs) => envs,
        Err(e) => {
            eprintln!("Error loading secrets file: {}", e);
            std::process::exit(1);
        }
    };
    if let Some(name) = args.name {
        match envs.get_by_name(&name) {
            Some(secret) => println!("{}", secret.value),
            None => eprintln!("Secret {} not found", name),
        }
    } else if let Some(tags) = args.tags {
        let filtered = envs.filter_by_tag(&tags);
        println!("{}", filtered);
    } else {
        envs.list();
    }
}
