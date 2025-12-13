mod secrets;

use clap::{Parser, Subcommand};
use secrets::Secrets;
use std::path::PathBuf;

/// A tool to parse and manage environment secrets
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to the JSON file containing secrets
    #[arg(short, long, default_value = "secrets.json")]
    file: PathBuf,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List secrets (default)
    List {
        /// Filter by tag
        #[arg(short, long, value_delimiter=',', num_args=1..)]
        tags: Vec<String>,
    },
    /// Get a specific secret
    Get {
        /// Name of the secret
        name: String,
    },
    /// Export secrets to shell environment format
    Export {
        /// Filter by tag
        #[arg(short, long, value_delimiter=',', num_args=1..)]
        tags: Vec<String>,
        /// Filter by name
        #[arg(short, long)]
        name: Option<String>,
    },
}

fn main() {
    let args = Args::parse();

    // Load secrets
    let all_secrets = match Secrets::from_file(&args.file) {
        Ok(envs) => envs,
        Err(e) => {
            eprintln!(
                "Error loading secrets file '{}': {}",
                args.file.display(),
                e
            );
            std::process::exit(1);
        }
    };

    match args.command {
        Some(Commands::List { tags }) => {
            if !tags.is_empty() {
                println!("{}", all_secrets.filter_by_tag(&tags));
            } else {
                println!("{}", all_secrets);
            }
        }
        Some(Commands::Get { name }) => match all_secrets.get_by_name(&name) {
            Some(secret) => {
                println!("{}", secret);
            }
            None => {
                eprintln!("Secret '{}' not found", name);
                std::process::exit(1);
            }
        },
        Some(Commands::Export { tags, name }) => {
            if let Some(n) = name {
                match all_secrets.get_by_name(&n) {
                    Some(secret) => println!("{}", secret.to_shell_export()),
                    None => {
                        eprintln!("Secret '{}' not found", n);
                        std::process::exit(1);
                    }
                }
            } else if !tags.is_empty() {
                let filtered = all_secrets.filter_by_tag(&tags);
                for s in filtered.iter() {
                    println!("{}", s.to_shell_export())
                }
            } else {
                // Export all
                for s in all_secrets.iter() {
                    println!("{}", s.to_shell_export());
                }
            }
        }
        None => {
            // Default behavior: List all
            print!("{}", all_secrets);
        }
    }
}
