# My rag app

A simple RAG app in rust. For educational purpose.

## Premises

### Data flow

- Data source: local text, MD files.

### General

- written in rust
- async. Adopt tokio early
- config from env

### Config

Environent vars:

- `SPOON_`

## Workflow

### Indexing

#### Ingesting

Input: a local directory with text files  
Output: collection of structs containing the file content and metadata.
How:

- Synchronously create list of files. Witch `walkdir`.
- Read with `tokio::fs`
- I want to keep it generic. Other storage methods possible. Use URIs.
- So the base path must be absolute.

#### Chunking

Input: From ingesting.
Output: Add chunk offset.

text-splitter
TODO: We are here...

#### Embedding

TBD

#### Vector storage

TBD

## Libraries

### General libraries

- tokio
- color_eyre for top level error handling
- thiserror for reusable code
- figment
- serde
