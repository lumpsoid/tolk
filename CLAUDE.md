# tolk

Offline dictionary: a Rust core with a Flutter head (linux and android first). Dictionary data is
imported from kaikki.org (Wiktionary extracts) into Tolk's own pack format; the UI renders the
core's structured entries, never source HTML. Languages: English, Serbian, Russian.

## Repo overrides

- Tasks live in git-task (`git task`, stored under `refs/tasks/index`), not in
  `agent-store`; this replaces the kit's **Tasks** storage and commands. The
  meta task and task templates, the `<track>-meta` / `<track>-<NN>-<slug>`
  naming (as the task title) and the start/finish steps still apply. A meta
  task links its tasks by git-task id. Tasks are pushed only by
  `git task sync`, never by `git push`.

<!-- agent-kit:rules begin. Written by /repo-rules from agent-kit/conventions/agent-rules.md; edit it there, not here. Put repo-specific exceptions under "## Repo overrides" outside this block. -->
## Agent rules

These rules apply to every agent working in this repo. A rule under
**Repo overrides** elsewhere in this file wins over this block.

### Code

Follow @CODE-PRINCIPLES.md. Project-specific rules (stack, layout, gates)
live in this file, outside this block.

### Commits

[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):
`<type>(<scope>): <subject>`.

- **type**: `feat`, `fix`, `refactor`, `perf`, `test`, `docs`, `build`, `ci`,
  `chore`, `revert`.
- **scope**: the module or feature touched, lower-case. Leave it out when the
  change has no single home.
- **subject**: imperative, lower-case, no trailing period, 72 characters at
  most.
- **body**: why, not what. Rationale, design decisions and gotchas go here,
  where they travel with the code.
- **breaking**: `!` after the scope and a `BREAKING CHANGE: <what>` footer.
- One logical change per commit, with its gate green.

### Branches

- Never commit to `main` directly. Start each piece of work on a new
  branch cut from an up-to-date `main`, named `<type>/<slug>`
  (`feat/offline-sync`, `fix/empty-queue`).
- To land, rebase first, re-run the full gate on the rebased branch, then
  merge with a merge commit:

  ```sh
  git rebase main
  # full gate, green
  git switch main && git merge --no-ff <branch> && git branch -d <branch>
  ```

- No squash merges, no fast-forward merges. Never push or force-push unless
  asked.

### Scratch

Logs, drafts, commit-message files and throwaway scripts go in
`$(agent-store --scratch)`: a directory per worktree, outside the repo.
Never in the repo (no `.scratch/`) and never in `/tmp`. It is swept daily,
so anything worth keeping belongs in a commit, a plan or this file.

### Tasks

Tasks live in the `agent-store` store, outside the repo, so they can't be
committed by mistake. Never put a plan, task list or handoff in the repo.

- A track of work is one **meta task** `<track>-meta`, plus one **task** per
  unit of work, `<track>-<NN>-<slug>` (`sync-03-conflict-ui`).
- `agent-store <name>` prints a plan's path, `agent-store --list --name-prefix
  <track>-` lists a track, and `agent-store <name> --append` adds stdin to the
  end of a plan.
- Read the meta task first. It is an index: open a task only when its
  "Open it for:" line says it holds what you need.
- **Starting a task:** set its Status to `in progress` and point the meta's
  **Active task** at it.
- **Finishing a task:** tick its acceptance criteria, add a Log line with
  the commit shas, set Status to `done (<date>)`. In the meta, update its
  Tasks entry with a one-line result and "Open it for:", copy leftovers into
  **Follow-ups** tagged `(<NN>)`, and move **Active task** on.
- A decision that crosses tasks goes in the meta's **Cross-task decisions**.
  A decision local to one task stays in that task.
- Durable facts (rationale, gotchas, API shape) go in commit bodies or this
  file, not only in a plan. When the track is finished, archive every task
  and then the meta: `agent-store --archive <name>`.

Meta task (`<track>-meta`):

```markdown
# Meta: <track title>

**Context:** <why this track exists, in a paragraph>

Index only. Each task lives in its own plan (`agent-store <name>`).
Only decisions that cross tasks are kept here.

**Active task:** <NN-slug, or none and why>

## References
- <design plan, fixture, external repo, doc> - <path or plan name>

## Cross-task decisions
- <decision> - <why> (<who decided, date> if the user did)

## Tasks
1. `<track>-01-<slug>` - **todo | in progress | done (<date>) | deferred (<why>)**.
   <one-line result once done>
   Open it for: <what only that plan holds>

## Not planned yet
<work the track will need later; add a task when it starts>

## Follow-ups
Open items left by finished tasks. Each names its source task.
- (<NN>) <item>
```

Task (`<track>-<NN>-<slug>`):

```markdown
# Task <NN>: <title>
Meta: `<track>-meta` · Status: **todo | in progress | done (<date>)** · Commits: <shas>

## Why
<what made this task necessary: the finding, bug or decision behind it>

## Goal
<the outcome, not steps>

## Decided
- <decision local to this task> - <why>

## Open (decide first)
- <question to settle before coding; move it to Decided once answered>

## Acceptance criteria
- [ ] <a concrete check: a test, a command and its output, an observed behaviour>

## Non-goals
<what this task leaves to which other task>

## Log
- <date>: <sha> <subject>; <what was learned>
```
<!-- agent-kit:rules end -->

## Layout
- Cargo workspace (edition 2024, resolver 3). Core crates under `crates/`. No crates are shared
  with other projects.
- `crates/keys` (`tolk-keys`): `key(text, language)`, the one rule that turns text into a search
  key. Importers use it for the keys they write, the lookup for what the user typed, so the two
  agree. Lower case, no diacritics, whitespace collapsed; Serbo-Croatian (`sh`, `sr`, `hr`, `bs`)
  keys are in Latin whatever the script. Changing it changes every pack's keys: bump
  `FORMAT_VERSION`.
- `crates/import` (`tolk-import`): the CLI that turns a source's dump into a pack, run on a
  desktop or in CI, never in the app. `src/kaikki/`: `record.rs` is the part of a kaikki line
  it reads (kaikki's field names), `convert.rs` maps a record into the model and its keys.
  `tolk-import kaikki --input <jsonl> --output <pack> --language <ru|sh|en> --id <id> --title
  <title> --source-version <date>` makes a pack glossed in English. `tolk-import
  kaikki-translations --input <English jsonl> --target <ru|sh> ...` makes an English-to-target
  pack from the translation tables (`translations.rs`): one sense per table, its heading as the
  sense's `context`, main meaning (largest table across all languages) first.
  `tolk-import publish --output <dir> --base-url <url> <pack>...` readies finished packs for
  download (`publish.rs`): each as `<id>.pack.zst` (zstd level 19) plus `catalog.json`, a
  `tolk_pack::Catalog` (format version; per pack its `PackInfo`, URL, download size and sha256,
  unpacked size). The data repo lumpsoid/tolk-data runs it monthly and releases the result;
  the app reads `releases/latest/download/catalog.json` there.
- `fixtures/kaikki/`: a few unedited kaikki lines per language for the importer's tests. Their
  content is CC BY-SA / GFDL (see `fixtures/README.md`), not 0BSD. Tests read them via
  `concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/kaikki/<file>")`.
- `crates/pack` (`tolk-pack`): Tolk's dictionary format. `src/model/` is the entry model the app
  shows (one file per model), designed from the app's side, not from any source: each source's
  importer maps into it. A pack is one direction (headword language -> gloss language) in one
  SQLite file: an `info` row, `entries` (postcard body, zstd-compressed with a dictionary trained
  on the pack's own bodies, plus the columns a result list shows), `keys` (normalized text ->
  entry, headword or form) and a `derived` row the writer makes in `finish` (the zstd dictionary
  and an fst set of every distinct key). The pack stores keys as given and never normalizes;
  `Pack::keys_matching` takes any fst `Automaton`, so what counts as near a query is the
  lookup's to decide. `FORMAT_VERSION` is `PRAGMA user_version`, set only when the writer finishes;
  any change to the tables or the entry encoding bumps it, and packs are rebuilt, never migrated.
- `crates/lookup` (`tolk-lookup`): the lookup engine. `Lookup::new(packs)` and
  `search(query, limit) -> Vec<Hit>` (pack id and languages, entry id, `EntryPreview`,
  `MatchKind`), keyed per pack with its headword language and ranked exact > folded > form >
  prefix > fuzzy. Exact ignores only stress marks. Typos (`typos.rs`): none up to 3 characters, one up to 7, two past
  that, never in the first letter (which keeps the fst walk to tens of microseconds).
- `crates/library` (`tolk-library`): the packs on the device, one `<id>.pack` per pack in one
  directory. `Library::install(offer, download, cancel, progress)` streams a `CatalogPack`'s
  download through zstd into a hidden `.<random>.part` file, checks its size, sha256 and unpacked
  size and that it opens as that pack, then renames it into place; anything else leaves the
  library as it was. `Library::open` deletes `.part` files left by an exit mid-install;
  `installed()` reads only each pack's info row (`Pack::read_info`); `open_packs()` opens the
  readable ones for searching. The download itself (network) is the caller's.
- `crates/history` (`tolk-history`): user data, apart from the packs: the entries opened on the
  device, in one SQLite file. Schema by migrations (`schema.rs`, append-only, counted by `PRAGMA
  user_version`; a newer store is refused). No clock: callers pass the time. One row per pack,
  headword and part of speech; a repeat visit moves it to the top. A row keeps the entry id
  and the headword, part of speech, summary and languages, as ids change when a pack is rebuilt.
- `gui/`: the Flutter head, platforms linux and android only. App id `io.github.lumpsoid.tolk`.
- `gui/native/bridge` (crate `bridge`, a member of the root workspace) is the one Rust bridge,
  flutter_rust_bridge 2.13.0, built by the native-assets hook `gui/hook/build.dart` with the
  toolchain pinned in its `rust-toolchain.toml`.
- Packs screen (`api/packs.rs`, machine in `packs.rs`, HTTP port in `network.rs`): Dart calls
  `open_library(<support dir>)` once at startup (packs live in `<support dir>/packs`); the
  library, its catalog and downloads are process-wide, so a download outlives the screen, and
  each `PacksController` is a view onto them. Catalog from
  `lumpsoid/tolk-data/releases/latest/download/catalog.json`; one std thread per fetch or
  install; progress pings once per whole percent. HTTP is ureq over rustls with the ring
  provider (deprecated in rustls for lacking post-quantum; kept for easy android cross-builds).
  `cargo test -p bridge -- --ignored` installs the real en-sh pack and searches it.
- Search screen (`api/search.rs`, state in `search.rs`), the app's home: `submit(query)` runs
  the lookup inline (sync, up to 50 hits). The packs are opened on a thread, at start and again
  whenever the packs state's watchers hear of an install or removal (`PacksInner::watch`), and
  `changes()` ticks when they are in. A hit carries pack id and entry id: tapping it opens
  the entry screen.
- Process text (android): "Tolk" in other apps' text selection menu. `MainActivity` (singleTask,
  the app's own affinity, so a running app is brought forward rather than started again in the
  caller's task) and `lib/process_text.dart` talk over channel `io.github.lumpsoid.tolk/process_text`:
  Dart asks `pending` for the text the app started with, the activity sends `lookup` for later
  ones. `SearchPage(lookups:)` pops back to itself, types the text in and searches it.
- Entry screen (`api/entry.rs`, view built in `entry.rs`): `EntryController::new(pack, entry)`
  opens the pack (`Library::open_pack`, ~2 ms), reads the entry and resolves each `see` and
  related headword to an entry of the same pack (first headword match, `None` if the pack has
  none), so the view never changes: Dart pulls it once and disposes the controller, which has
  no `close()` as nothing runs in its background. A link with an entry pushes another entry
  screen. `Missing` when the pack or entry is gone.
- History screen (`api/history.rs`, finding a visit again in `history.rs`): Dart calls
  `open_history(<support dir>)` at startup (`<support dir>/history.sqlite`); without it entries
  show but are not remembered. Every entry the entry screen shows is recorded, from search, a
  link or the history. `EntryController::visited(visit)` opens a history row: the stored entry
  id while it is still the same headword and part of speech, else the first headword match
  (the pack was updated), else `Missing`. `refresh()` after coming back from an entry, as it
  moved to the top.
- Bridge shape: Rust owns state; Dart holds no business logic. Each screen has one opaque
  controller, created with the screen and `close()`d before `dispose()`. Intents are
  `#[frb(sync)]` methods that return whether the view changed; Dart pulls `view()`. A controller
  with async work (downloads, imports) also exposes `changes()`, a `Stream<void>` that ticks when
  that work lands. Async lives only inside the core.
- `.github/workflows/`: `ci.yml` runs the Rust and Flutter gates, including the live integration
  test under xvfb; `gui.yml` builds the android APK (debug key) and linux x64/arm64 tarballs.
  Toolchain pins (`RUST_VERSION`, `FLUTTER_VERSION`) sit at the top of both files and move
  together with the channel in `gui/native/bridge/rust-toolchain.toml`.

## Commands (repo root)
- `cargo fmt --check`
- `agent-gated cargo clippy --workspace --all-targets -- -D warnings`
- `agent-gated cargo test --workspace`
- GUI (in `gui/`): `flutter_rust_bridge_codegen generate` after changing `native/bridge/src/api/`.
  Its output is committed (`lib/src/rust/` and `native/bridge/src/frb_generated.rs`), so
  regenerate and commit it with the API change. The codegen is pinned to 2.13.0, like the
  `bridge` crate and `pubspec.yaml`, and installs with
  `cargo binstall flutter_rust_bridge_codegen@2.13.0`.
- Then `dart format lib test integration_test`, `agent-gated flutter analyze` and
  `agent-gated flutter test`. Heavy commands go through `agent-gated` on this machine.
- Lookup bench on real packs (not in the repo; see task 04 to rebuild them):
  `agent-gated cargo run --release -p tolk-lookup --example bench -- <pack>... [-- <query>...]`.
- Live (real bridge): `agent-gated xvfb-run -a flutter test integration_test -d linux`.
- Android builds are checked in CI, not locally.
