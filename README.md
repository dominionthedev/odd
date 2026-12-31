# odd

A weird way to deal with the filesystem.

Odd is a content-addressed object store for anything you `remember` — files
and directories — kept in a durable store outside your project, so
deleting the project never destroys what you captured. There is one store,
and each project is a namespace inside it. It is not a file
explorer, not a VFS, and not trying to replace Git.

## Status

Early. What exists today:

```
odd init [--ns <name>]                 # make this directory a project
odd remember <path> [-r] [--as <name>] # capture a file, or a directory with -r
odd show <name|id>                     # inspect a remembered object
odd resurrect <name|id> [--dest <p>]   # materialize it back to disk

odd graft <name> <entry>=<src>...      # compose objects without touching disk
odd ungraft <name> <entry>             # drop an entry from a composed object
odd derive <src> --as <name> ...       # --drop / --rename / --replace
odd splice <src> <path> --as <name>    # pull a nested entry out as its own
odd project <src> --include a,b ...    # keep only the named entries
```

A name from another project is written `project:name`, so
`odd graft kit config=web:config` builds on what `web` remembered.

Everything from `graft` down builds new objects in the store and never
touches your files; sources are never modified. The operation log, the
watcher-driven commands (`haunt`/`mirror`/`shadow`), `fossil`, `snapshot`
and `diff` are designed but not yet built.

## Building

```
cargo build
cargo test
```

`scripts/check.sh` runs the same checks CI does: `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings`, `cargo test`.

## Design principles this codebase holds itself to

- **Structural identity only.** An object's id is derived from its content
  or structure — never from a path, an mtime, or any other filesystem fact.
  The one exception: a tree records which of its files are executable.
- **Path-specific metadata lives on the binding, not the object.** Two
  names that dedupe to the same content each keep their own original path,
  mode, and mtime — deduping content must never mean losing one binding's
  facts to the other's.
- **Exact-length id resolution.** A reference is treated as an object id
  only when it is exactly the length of a content hash. Everything else
  resolves as a name. No length-threshold guessing.
- **Nothing ships ahead of its consumer.** No command, config field, or
  public function exists in this codebase without something that actually
  calls it. If you find one, that's a bug in the process, not just the code.

See `CONTRIBUTING.md` for how changes to this repo are expected to look.
