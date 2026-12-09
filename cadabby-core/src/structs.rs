use std::{path::PathBuf, io, fmt};

/// Possible file entry types on the filesystem.
///
/// Special files such as symlinks, device files, and Unix sockets are not
/// supported by `cadabby` and will be ignored.
#[derive(Debug)]
pub enum EntryKind {
    File(FileEntry),
    Dir(DirEntry),
}

/// A file on the filesystem. Can only be a leaf node in an arena.
///
/// This only includes the file name; to get the full path name,
/// use [`abspath()`](`crate::abspath()`) for the proper [`NodeId`](`indextree::NodeId`).
#[derive(Debug)]
pub struct FileEntry {
    pub name: String,
}

/// A directory on the filesystem. Can be either a leaf node or a parent node.
///
/// This only includes the file name; to get the full path name,
/// use [`abspath`](`crate::abspath()`) for the proper [`NodeId`](`indextree::NodeId`).
#[derive(Debug)]
pub struct DirEntry {
    pub name: String,
}

/// An entry which could not be processed at some point.
///
/// Because processing an entry may fail due to a UTF-8 decoding error, and
/// path sizes given by the system are not know ahead of time,
/// the `path` is an [`Option<PathBuf>`].
#[derive(Debug)]
pub struct SkippedEntry {
    pub path: Option<PathBuf>,
    pub error: io::Error,
}

impl fmt::Display for SkippedEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
	match &self.path {
	    Some(p) => write!(f, "({}, {})", p.display(), self.error),
	    None => write!(f, "((none), {})", self.error),
	}
    }   
}
