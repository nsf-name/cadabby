# Cadabby

`cadabby` is a tool for making compressed archives of files that takes advantage of content-aware chunking to (theoretically) reduce the amount of space needed. It uses a variety of tools towards this end and tries to be fast at accomplishing its goals.

## Usage
Install Rust with `rustup` ([click here](https://rustup.rs) for more information):
```bash 
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Then `cd` to this directory. Run the following:
```bash
cargo build --release
```
You can now run the binary in two ways: 
```bash
$ cargo run --release -- $PATH # include -v if you want
$ ./target/release/cadabby $PATH # this also works
```
When the program begins, you simply need to wait for it to finish running. Warnings about partial errors are printed with the `-v` flag. You will then find your archive made in the current working directory.

To see documentation, run:
```bash
$ cargo doc --open
```
Click around in your browser for more info. Documentation for all crates used in this repo is presented. This project's documentation is under `cadabby` and `cadabby_core` in the left sidebar.

## Goals
This project has the following goals:
- See empirically how often hash collisions really happen for FastCDC-defined chunks
- Figure out the potential savings benefit from compressing only low-entropy chunks
- Figure out the potential savings benefit from only saving unique chunks
- Improve on many of the performance limitations of previous attempts at this, particularly [`casync`](https://github.com/systemd/casync)
- Learn the Rust language and build something actually usable with it

## Design
Internally, `cadabby` does the following things while running:
- It first starts by walking the directory tree starting from the directory argument it was passed, using a stack-based approach to do a BFS of the sub-directories.
- These entries are stored in a Patricia trie, so each element contains only the bare minimum path information needed to build up the complete path by descending the tree from any given node to the root. Addressing files by path rather than by file descriptor or inode results in immense savings.
- The tree is then walked to find each file (which is every leaf that is of the type `EntryKind::File`; since files can only be leaves, searching all leaves suffices and is efficient).
- We then chunk each file entry with one sequential streaming read through FastCDC, reading the whole file in small chunks and loading some of the file into the kernel's file cache. We then use `mmap()` for reading the file again in parallel to hopefully re-use this cache for hashing each chunk. Each hash is stored in a hash table, so we can keep track of how many times they repeat.
TODO: the next parts
- Then we compute the Shannon entropy of each hash. If it is above 6, we do not attempt to compress the chunk; if it is below, we attempt to compress the chunk with Zstandard. Once we have compressed the chunk, we compare its new size to the old one, and do not save its compressed form if it turned out to be larger. (The Shannon entropy check rules out high-entropy chunks which are extremely likely to expand during compression.)
- Finally, we serialize all unique data chunks to disk along with the tree structure and hash table, concluding our program's operations.

## Limitations 
Currently, `cadabby` cannot do the following things:
- Decompress an archive
- Handle special files and symlinks
- Compile and run on Windows

With extra work, the above things would be possible; I ran out of time to complete them within the bounds of the project, although I did not plan to implement them.

## Future Work
Because I couldn't decide on the best way to do it, `cadabby` does not use `rayon` for iterating over the file tree. Instead, it uses `rayon` for looping while processing a file. It turned out that there was worse performance when jobs were scheduled both for within-a-file and multi-file work at the same time, because `rayon` would get lots of parts of many files done without ever finishing any of them, paradoxically reducing throughput. There is a way to order jobs in `rayon` so that this doesn't happen, but I couldn't implement it without a major refactor and substantial added complexity.

`cadabby` does make substantially large amounts of syscalls, and I think it would benefit from using something like `io_uring` on Linux to overcome these. Testing on various SSD and NVMe devices, I noticed that we were going so fast the OS couldn't keep up, and lots of CPU time was being spent on copying from the kernel to userland, preventing us from fully saturating the I/O capacity of the device. This would have required a rewrite to use asynchronous I/O to issue requests faster than the OS can handle them, which is much harder to implement safely than the purely-synchronous approach taken here.

Deserializing data and recreating the full tree, especially with reasonable performance, is difficult. Although [`serde`](https://docs.rs/serde/latest/serde/) makes it easy to convert a Rust struct to an on-disk object and back again, actually creating the directory back from its contents is no easy feat, since it requires mutating every single entry in the file tree to store the associated recipe metadata. Since it's not technically relevant to the question I'm investigating (if content-addressed data has enough dupes to meaningfully reduce size), I chose to punt on implementing this and save myself much pain.
