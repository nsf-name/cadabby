use crate::{EntryKind, DirEntry, FileEntry, SkippedEntry};
use indextree::{Arena, NodeId};
use walkdir::WalkDir;
use std::{
    path::Path,
    path::PathBuf, io,
    io::ErrorKind,
};

/// Given a [`NodeId`], this function returns the absolute path of the entry.
/// This function does not modify the underlying arena and is safe to reuse,
/// and works for all variants of [`EntryKind`].
///
/// Note that this function will panic if a values is not present for an entry;
/// if the tree was not modified since being created by [`walker()`], this
/// function is always memory-safe.
pub fn abspath(node: NodeId, arena: &Arena<EntryKind>) -> PathBuf {
    node.ancestors(&arena)
	// SAFETY: never fails because we never remove elements from the tree
	.filter_map(|e| match arena.get_data(e).unwrap() {
            EntryKind::File(f) => Some(f.name.as_str()),
            EntryKind::Dir(d) => Some(d.name.as_str()),
	})
	.collect::<Vec<_>>()
	.into_iter() 
	.rev()  // ancestors goes leaf->root, paths go root->leaf
	.collect()
}

/// Recursively walks a directory, storing data into the `skips` vector.
/// Instantiating `skips` yourself is needed in order to
/// ensure ownership remains simple. The [`NodeId`] returned in the `Result`
/// always refers to the root node of the directory tree, which is always of
/// the type [`EntryKind::Dir`].
///
/// This function will return [`Ok`] if there is no issue opening at least the
/// root directory of the file tree (which is presumed to exist). Otherwise,
/// it will return [`io::Error`]. All errors encountered while walking the
/// file tree are stored in `skips`, and it is up to the caller to ensure
/// that these errors are handled in some manner, or at least presented to
/// the user.
///
/// You can use it like this:
/// ```
/// let path = PathBuf::from(cli.path);
/// let mut skips: Vec<SkippedEntry> = Vec::new();
/// let (root, tree) = walker(&path, &mut skips)?;
/// ```
///
/// Note that there are no [`NodeId`] entries where there is no cooresponding
/// [`EntryKind`], so accessing arena elements is always safe. However,
/// modifying the arena is not safe and may result in an error.
///
pub fn walker(root: &Path, skips: &mut Vec<SkippedEntry>) -> Result<(NodeId, Arena<EntryKind>), io::Error> {
    let root_name = root.to_string_lossy().into_owned();
    // let's use tree based arena with a decent amount of space
    let mut arena = Arena::with_capacity(4096);
    // now add the root directory
    let root_node = arena.new_node(EntryKind::Dir(
	DirEntry { name: String::from(root_name) }
    ));

    let mut stack: Vec<NodeId> = vec![root_node];

    for entry in WalkDir::new(root).min_depth(1).sort_by_file_name() {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                skips.push(SkippedEntry {
                    path: e.path().map(Path::to_owned),
                    error: e.into(),
                });
                continue;
            }
        };

        let depth = entry.depth(); // min_depth(1) so this is >= 1 always
        let parent = stack[depth - 1];
	let name = entry.file_name().to_string_lossy().into_owned();
 
        let kind = if entry.file_type().is_dir() {
	    EntryKind::Dir(DirEntry {
                name: name,
            })
        } else if entry.file_type().is_symlink() {
	    // we don't support symlinks because of their complexity
	    skips.push(SkippedEntry {
		path: Some(Path::to_owned(entry.path())),
		error: io::Error::new(ErrorKind::Unsupported, "Unsupported symlink"),
	    });
	    continue;
	} else if entry.file_type().is_file() {
	    EntryKind::File(FileEntry {
                name: name,
            })
	} else {
	    // other types also cannot really be handled well
	    skips.push(SkippedEntry {
		path: Some(Path::to_owned(entry.path())),
		error: io::Error::new(ErrorKind::Unsupported, "Unsupported special file"),
	    });
	    continue;  
	};
	
	let node = parent.append_value(kind, &mut arena);

        if entry.file_type().is_dir() {    
            stack.truncate(depth);
            stack.push(node);
        }
    }
    
    Ok((root_node, arena))
}
