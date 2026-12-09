use fastcdc::{v2020::StreamCDC, v2020};
use memmap2::MmapOptions;
use rayon::prelude::*;
use blake3::Hash;
use std::{fs::File, io};

/// A chunk of a [`File`].
#[derive(Debug)]
pub struct Chunk {
    pub offset: u64,
    pub length: usize,
}

/// A hashed chunk of a [`File`].
#[derive(Debug)]
pub struct HashChunk {
    pub offset: u64,
    pub length: usize,
    pub hash: Hash, 
}

/// Chunks and hashes a [`File`].
///
/// This function returns an error if either chunking or hashing fails;
/// see [`chunker()`] and [`hasher()`] for more information.
pub fn chunkhash(file: File) -> Result<Vec<HashChunk>, io::Error> {
    let chunks = chunker(&file)?;
    hasher(&file, chunks)
}

/// Get chunks for regions of a [`File`].
///
/// If there is an error in producing a FastCDC cut for chunks, the iterator
/// will stop and return [`fastcdc::v2020::Error`].
pub fn chunker(file: &File) -> Result<Vec<Chunk>, v2020::Error> {
    StreamCDC::new(file, 4096, 16384, 65534)
        .map(|result| result.map(|c| Chunk { offset: c.offset, length: c.length }))
        .collect()
}

/// Get chunks and hash them, using `mmap()` to minimize reads.
///
/// If there is an error in producing a BLAKE3 hash for chunks, the iterator
/// will stop and return [`io::Error`].
///
/// Note that this function uses `mmap()` and assumes that the file is not being
/// modified by other processes while it is being processed. If this invariant
/// is broken, this function panics.
pub fn hasher(file: &File, chunks: Vec<Chunk>) -> Result<Vec<HashChunk>, io::Error> {
    chunks
	.par_iter()
        .map(|chunk| -> io::Result<HashChunk> {
            let mmap = unsafe {
		MmapOptions::new()
                    .offset(chunk.offset)
                    .len(chunk.length)
                    .map(file)?
            };
            Ok(HashChunk {
		offset: chunk.offset,
		length: chunk.length,
		hash: blake3::hash(&mmap),
            })
	})
        .collect()
}

/// Get chunks and compress them, using mmap() to minimize reads.
///
/// If there is an error in using `zstd` to compress chunks, the iterator
/// will stop and return [`io::Error`].
///
/// Note that this function uses `mmap()` and assumes that the file is not being
/// modified by other processes while it is being processed. If this invariant
/// is broken, this function panics.
pub fn compress(_file: &File, chunks: Vec<HashChunk>) -> Result<Vec<HashChunk>, io::Error> {
    chunks
        .par_iter()
        .map(|_chunk| {
	    // TODO: implement this logically
	    todo!()
	})
        .collect()
	
    // TODO: basically do the same thing as hash()
    // with mmap(), but with zstd.
}
