use crate::data::{Chunk, Document};
use text_splitter::{Characters, TextSplitter};

struct Splitter {
    s: TextSplitter<Characters>,
}

impl Splitter {
    fn new() -> Self {
        Self {
            s: TextSplitter::new(100),
        }
    }

    fn split(self, d: Document) -> Vec<Chunk> {
        self.s
            .chunk_indices(&d.content)
            .map(|x| Chunk {
                content: x.1.to_string(),
                offset: x.0,
                source_url: d.source_url.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::data::Document;
    use lipsum::lipsum;

    #[test]
    fn new_splitter() {
        let test_text = Document {
            content: lipsum(1000),
            source_url: url::Url::parse("file::/etc/hosts").unwrap(),
        };
        let s = Splitter::new();
        let chunks = s.split(test_text);
        assert!(!chunks.is_empty());
    }
}
