# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added
- `init` — make a directory a project, named after the directory unless
  `--ns` says otherwise.
- `remember` — capture a single file into the store as a content-addressed
  blob, bound to a name in a namespace. Path-specific metadata (original
  path, mode, mtime) is recorded on the binding, not the object.
- `show` — inspect a remembered object by name or by exact object id.
- `resurrect` — materialize a remembered object back to disk, defaulting
  the destination to the binding's own original path.
- `remember -r` / `resurrect` for directories: every nested file and
  subdirectory is also bound under `<name>/<child>`, so any of them can be
  shown or resurrected on its own.
- `graft` — compose existing objects into a new `Composed` object without
  touching disk; `--into` builds a new object from an existing composed one
  rather than mutating it.
- `ungraft` — remove an entry from a composed object (new object, same rule).
- `derive` — edit a tree's shape with `--drop`, `--rename`, `--replace`.
- `splice` — bind a nested entry of a tree to a name of its own.
- `project` — keep only the named top-level entries of a tree.
- Trees remember which files are executable, so scripts still run after
  `graft`, `derive`, `splice` and the rest.
- `project:name` refers to something another project remembered.
- Content-addressed `Object` model (`File`, `Directory`, `Composed` kinds) with
  structural-id tests covering dedup, non-collision, and directory
  entry-order independence.
- CI: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` on every push.

### Changed
- There is now one store, with each project a namespace inside it, instead
  of a store per project. Stores and workspaces from before this are not
  read: delete the old `.odd` and run `odd init` again.
- `init` refuses a project name that is already taken; pass `--ns <name>` to
  rejoin that project on purpose.

### Fixed
- `remember` records absolute original paths, so `resurrect` works from any
  directory. Bindings made earlier keep the relative path they were given;
  remember those files again to update them.
- `remember -r` skips symlinks instead of following them, leaves `.odd` out,
  and refuses names that are not valid UTF-8 instead of merging them.
- `graft` and `derive --replace` refuse an object id that is not in the store.
- The store is readable by its owner only.
- `resurrect` restores the recorded file mode.
- Storing content that already exists no longer resets its created time.
- Project names, tree entry names and binding names that would escape their
  directory or could never be looked up are refused.
