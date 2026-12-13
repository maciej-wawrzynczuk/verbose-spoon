use url::Url;

pub struct Document {
    pub content: String,
    pub source_url: Url, // source_uri
    // consider adding file hash for incremental indexing.
}

pub struct Chunk {
    pub content: String,
    pub source_url: Url,
    pub offset: usize,
}
