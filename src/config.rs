use std::path::PathBuf;

pub struct Config {
    pub local_doc_base: PathBuf,
}

impl Config {
    pub fn try_default() -> Result<Self, std::io::Error> {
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
