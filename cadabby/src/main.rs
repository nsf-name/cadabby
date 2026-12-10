//! This is the top-level source for `cadabby`, the binary crate that you run
//! in order to actually invoke the library code on anything. You probably
//! want to read the source for [`cadabby_core`] instead of this.
//!
//! For further information on how to use `cadabby`, invoke it at the command
//! line with no arguments. Alternatively, run `cadabby --help`.

use cadabby_core::{SkippedEntry, abspath, chunkhash, walker, EntryKind};
use clap::{Parser, ValueHint};
use anyhow::{Context, Result};
use indextree::NodeId;
use indicatif::{ProgressBar, ProgressStyle};
use colored::Colorize;
use tabwriter::TabWriter;
use dashmap::DashMap;
use rayon::prelude::*;
use std::{
    path::PathBuf,
    fs::File,
    process,
    io::{Write, stdout},
};

#[doc(hidden)]
#[derive(Parser)]
#[command(name = "cadabby")]
#[command(about = "Deduplication and compression tool.")]
#[command(author = "Nathaniel S. Flores (2026)")]
struct Cli {
    #[arg(value_hint = ValueHint::DirPath)]
    path: String,
    #[arg(short, long, help = "Increase verbosity")]
    verbose: bool,
}

#[doc(hidden)]
fn main() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();
    let path = PathBuf::from(cli.path);
    
    println!("{} {}", "==>".blue(), "Starting Cadabby... 🪄".bright_white().bold());
    // SAFETY: only directories can pass. we can't pattern match because this is
    // actually just using the metadata bits from stat()
    if !path.is_dir() {
	eprintln!("{} {}", "error:".red().bold(), "the directory you have entered does not exist.");
	process::exit(1);
    } else if path.is_file() {
	eprintln!("{} {}", "error:".red().bold(), "expected directory, not a file.");
	process::exit(1);
    } else if path.is_symlink() {
	eprintln!("{} {}", "error:".red().bold(), "unsupported symlink.");
	process::exit(1);
    }

    let mut skips: Vec<SkippedEntry> = Vec::new();
    let (root, tree) = walker(&path, &mut skips).context("failed to create tree")?;

    let files: Vec<NodeId> = root.leaves(&tree)
	.filter(|e| {
	    let thing = tree.get_data(*e);
	    // SAFETY: never fails because we never remove elements from the tree
	    match thing.unwrap() {
		EntryKind::File(_) => true,
		EntryKind::Dir(_) => false,
	    }
	})
	.collect();

    let status = format!("({} paths, {} files)", tree.len(), files.len()).white().dimmed();
    println!("Successfully initiated {}", status);

    if cli.verbose {
	for entry in skips {
	    // TODO: split this out into its own function, since we will
	    // keep making more skipped entries later on.
	    let path = match entry.path {
		// SAFETY: these paths are all descendants, and we don't follow
		// symlinks, so therefore this should always be valid.
		Some(p) => p.strip_prefix(&path)
		    .context("prefix path strip failed")?
		    .to_string_lossy()
		    .into_owned(),
		None => String::from("(No path)"),
	    };
	    eprintln!("{} {}: {}", "warning:".red().bold(), path, entry.error);
	}
    }

    let hashes = DashMap::new();
    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(ProgressStyle::with_template("[{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} (ETA: {eta})").unwrap());

    files.par_iter().try_for_each(|leaf| -> anyhow::Result<()> {
	// SAFETY: this is always valid UTF-8, or else it would have been skipped
	let path = abspath(*leaf, &tree).into_string().unwrap();
	// TODO: handle errors here better.
	let f = File::open(&path).context("opening file failed")?;
	let ch = chunkhash(f).context("chunkhashing failed")?;
	for hash in ch {
	    let mut entry = hashes.entry(hash.hash).or_insert(0);
	    *entry += 1;
	}
	pb.inc(1);
	Ok(())
    })?;
    pb.finish();

    // f64 is what we need since our ints and our decimals can be quite long
    let values: Vec<f64> = hashes.iter().map(|entry| *entry.value() as f64).collect();
    let n = values.len() as f64;
    
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();
    
    // cast back since these are always ints
    let min = values.iter().cloned().fold(f64::INFINITY, f64::min) as u64;
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max) as u64;

    println!("{} {}", "==>".blue(), "Statistics:".bright_white().bold());
    // burntsushi the goat as always
    let mut tw = TabWriter::new(stdout());
    let dim = |s: String| format!("{}", s.dimmed());
    // column names
    writeln!(tw, "Metric\tValue").unwrap();    
    // rows of data
    writeln!(tw, "{}", dim(format!("Mean\t{:.3}\t\t", mean))).unwrap();
    writeln!(tw, "{}", dim(format!("Var\t{:.3}\t\t", variance))).unwrap();
    writeln!(tw, "{}", dim(format!("Std. Dev\t{:.3}\t\t", std_dev))).unwrap();
    writeln!(tw, "{}", dim(format!("Min/Max\t{} / {}\t\t", min, max))).unwrap();
    writeln!(tw, "{}", dim(format!("Hash Count\t{}\t\t", hashes.len()))).unwrap();
    // flush
    tw.flush().unwrap();
    println!("(Rounded to nearest decimal).");
    println!("{} {}", "==>".blue(), "Success! ✨".bright_white().bold());
    Ok(())
}
