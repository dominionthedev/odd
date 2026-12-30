mod commands;
mod model;
mod names;
mod resolve;
mod storage;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Odd — a weird way to deal with the filesystem.
///
/// This binary intentionally exposes only the first vertical slice:
/// init, remember, show, resurrect. Everything else in the design notes
/// gets added once this slice is solid, one command at a time.
#[derive(Parser)]
#[command(name = "odd", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a workspace here, bound to a store.
    Init {
        /// Store to create, or attach to if it exists. Defaults to a new
        /// store named after this directory.
        #[arg(long)]
        store: Option<String>,
    },
    /// Capture a file or directory into the store.
    Remember {
        path: PathBuf,
        #[arg(long = "as")]
        as_name: Option<String>,
        #[arg(long = "ns")]
        namespace: Option<String>,
        /// Required for a directory; recurses and binds every child too.
        #[arg(short = 'r', long = "recursive")]
        recursive: bool,
    },
    /// Show a remembered object's detail.
    Show {
        target: String,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Materialize a remembered object back to disk.
    Resurrect {
        target: String,
        #[arg(long)]
        dest: Option<PathBuf>,
        #[arg(long)]
        force: bool,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Compose existing objects into a new one, without touching disk.
    Graft {
        target_name: String,
        /// One or more "entry=source" pairs.
        entries: Vec<String>,
        #[arg(long)]
        into: Option<String>,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Edit a tree's shape as data, producing a new composed object.
    Derive {
        source: String,
        #[arg(long = "as")]
        as_name: String,
        /// Remove an entry. Repeatable.
        #[arg(long = "drop")]
        drops: Vec<String>,
        /// Rename an entry, as old=new. Repeatable.
        #[arg(long = "rename")]
        renames: Vec<String>,
        /// Point an existing entry at a different source, as entry=source. Repeatable.
        #[arg(long = "replace")]
        replaces: Vec<String>,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Pull a nested entry out of a tree as its own named object.
    Splice {
        source: String,
        /// Slash-separated path to the entry inside the source.
        entry_path: String,
        #[arg(long = "as")]
        as_name: String,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Keep only the named top-level entries of a tree, as a new object.
    Project {
        source: String,
        /// Entries to keep. Comma-separated and/or repeated.
        #[arg(long, value_delimiter = ',', required = true)]
        include: Vec<String>,
        #[arg(long = "as")]
        as_name: String,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
    /// Remove an entry from a composed object, producing a new one.
    Ungraft {
        composed_name: String,
        entry: String,
        #[arg(long = "as")]
        as_name: Option<String>,
        #[arg(long = "ns")]
        namespace: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init { store } => commands::init::run(None, store),
        Commands::Remember {
            path,
            as_name,
            namespace,
            recursive,
        } => commands::remember::run(path, as_name, namespace, recursive),
        Commands::Show { target, namespace } => commands::show::run(target, namespace),
        Commands::Resurrect {
            target,
            dest,
            force,
            namespace,
        } => commands::resurrect::run(target, dest, force, namespace),
        Commands::Graft {
            target_name,
            entries,
            into,
            namespace,
        } => commands::graft::run(target_name, entries, into, namespace),
        Commands::Derive {
            source,
            as_name,
            drops,
            renames,
            replaces,
            namespace,
        } => commands::derive::run(source, as_name, drops, renames, replaces, namespace),
        Commands::Splice {
            source,
            entry_path,
            as_name,
            namespace,
        } => commands::splice::run(source, entry_path, as_name, namespace),
        Commands::Project {
            source,
            include,
            as_name,
            namespace,
        } => commands::project::run(source, include, as_name, namespace),
        Commands::Ungraft {
            composed_name,
            entry,
            as_name,
            namespace,
        } => commands::ungraft::run(composed_name, entry, as_name, namespace),
    }
}
