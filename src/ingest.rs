use std::path::{PathBuf, Path};
use color_eyre::eyre::{eyre, Result};
use tokio::fs::read;
use url::Url;
use walkdir::WalkDir;
use crate::data::Document;

pub fn files(p: &Path) -> Vec<PathBuf> {
    WalkDir::new(p)
        .into_iter()
        .filter_map(|e| e.ok()) // TODO log errors
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect()
}

pub async fn read_file(p: &Path) -> Result<Document> {
    let raw = read(p).await?;
    let c = String::from_utf8(raw)?;

    Ok(Document {
        content: c,
        source_url: Url::from_file_path(p)
            .map_err(|()| eyre!("wrong path. {} must be absolute", p.display()))?
    })
}

#[cfg(test)]
mod test {

use super::*;
    use crate::Config;
    use std::path::Path;

    #[test]
    fn walk() {
        let c: Config = Config::try_default().unwrap();
        let base = std::env::current_dir().unwrap();
        let test_v = base.join("test_doc/file");
        let files = files(Path::new(&c.local_doc_base));
        assert!(files.contains(&test_v));
    }

    #[tokio::test]
    async fn content() {
        const TEST_FILE_NAME: &str = "test_doc/file";
        let mut test_path = std::env::current_dir().unwrap();
        test_path.push(TEST_FILE_NAME);
        let c = read_file(&test_path).await.unwrap();
        assert_eq!(c.content, "foo bar\n".to_string());
    }
}
