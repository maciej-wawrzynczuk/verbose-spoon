use std::path::PathBuf;

pub const DOC_BASE_ENV_VAR_NAME: &str = "SPOON_DOC_BASE";

pub struct Config {
    pub local_doc_base: PathBuf,
}

impl Config {
    pub fn try_default() -> Result<Self, std::env::VarError> {
        let local_doc_base_txt = std::env::var(DOC_BASE_ENV_VAR_NAME)?;
        // let cwd = std::env::current_dir()?;
        // let local_doc_base = cwd.join("./test_doc");
        Ok(Self {
            local_doc_base: PathBuf::from(local_doc_base_txt),
        })
    }
}

#[cfg(test)]
mod test {
    // use super::*;
    use crate::config::test_utils::*;
    use std::path::Path;

    #[test]
    fn cfg_defaults() {
        let c = make_test_config();
        let the_last = c.local_doc_base.file_name().unwrap();
        assert_eq!(&the_last, Path::new(BASE));
    }
}

#[cfg(test)]
pub mod test_utils {
    use crate::config::Config;

    pub const BASE: &str = "test_doc";

    pub fn make_test_config() -> Config {
        let cwd = std::env::current_dir().unwrap();
        let local_doc_base = cwd.join(BASE);
        let b = local_doc_base.to_str().unwrap();
        temp_env::with_var(crate::config::DOC_BASE_ENV_VAR_NAME, Some(b), || {
            Config::try_default().unwrap()
        })
    }
}
