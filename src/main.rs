mod data;
mod ingest;
use crate::ingest::{files, read_file};
use std::path::{Path, PathBuf};

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let c: Config = Config::try_default()?;
    let files = files(Path::new(&c.local_doc_base));
    for e in files {
        let doc = read_file(&e).await?;
        println!("{} -> {}", doc.file_location.display(), doc.content);
    }
    Ok(())
}

struct Config {
    pub local_doc_base: PathBuf,
}

impl Config {
    fn try_default() -> Result<Self, std::io::Error> {
        let cwd = std::env::current_dir()?;
        let local_doc_base = cwd.join("./test_doc");
        Ok(Self { local_doc_base })
    }
}

#[cfg(test)]
mod test {
    use std::path::Path;

use super::*;

    #[test]
    fn cfg_defaults() {
        let c: Config = Config::try_default().unwrap();
        let the_last = c.local_doc_base.file_name().unwrap();
        assert_eq!(&the_last, Path::new("test_doc"));
    }
}
