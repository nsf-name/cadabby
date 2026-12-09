//! # Introduction
//! This is the core of `cadabby`, a content-defined chunking and compression
//! tool.
//!
//! `cadabby_core` works on a Patricia trie of file entries, converting them
//! into chunks and operating on them in parallel to create the minimal
//! set of chunks and metadata info needed to cleanly reconstruct the directory.
//!
//! To use this library, please look at the implementation of [`walker()`] and
//! [`utils`], as they do the most amount of work in manipulating the data
//! structures.

pub mod structs;
pub use structs::{
    EntryKind,
    FileEntry,
    DirEntry,
    SkippedEntry,
};

pub mod walker;
pub use walker::{walker, abspath};

pub mod utils;
pub use utils::{
    chunker,
    hasher,
    chunkhash,
};
