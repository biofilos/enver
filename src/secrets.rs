use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Deserialize, Serialize, Clone)]
pub struct Secret {
    pub name: String,
    pub value: String,
    pub tags: Vec<String>,
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}. Tags: {}", self.name, self.tags.join(", "))
    }
}

impl Secret {
    pub fn to_shell_export(&self) -> String {
        let escaped_value = self.value.replace("'", "'\\''");
        format!("export {}='{}'", self.name, escaped_value)
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Secrets(pub Vec<Secret>);

impl fmt::Display for Secrets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for secret in self.iter() {
            writeln!(f, "{}", secret)?;
        }
        Ok(())
    }
}

impl Secrets {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let secrets = serde_json::from_reader(reader)?;
        Ok(secrets)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Secret> {
        self.0.iter()
    }

    pub fn filter_by_tag(&self, tags: &[String]) -> Secrets {
        Secrets(
            self.iter()
                .filter(|s| tags.iter().any(|req_tag| s.tags.contains(req_tag)))
                .cloned()
                .collect(),
        )
    }

    pub fn get_by_name(&self, name: &str) -> Option<&Secret> {
        self.iter().find(|s| s.name == name)
    }
}
