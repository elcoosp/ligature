# M36 milestone report — per-item⁴ lists (the quadruply-nested zone of the E118 discipline)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L3 (doubly-nested) body crosses from fail-closed to
delivered: per-item⁴ lists compile everywhere the per-item³ family
compiles, and an event on the L4 body dispatches through the
index-QUAD-addressed fire fns. The M30 report carried the shape ("the
M27→M28→M30 precedent suggests one level per mechanism milestone"); the
protocol is now:

- **The L4 arm is the M30 arm one level deeper.** The L4 list mounts per
  cube item inside the cube replay, and the quad reconcile addresses the
  CUBE ITEM fragment's own list table (`ensure_list` resolves the L4
  For's branch anchor on the cube body's numbering; each cube item is its
  own `Fragment`) — the per-item-quad state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one
  inner-inner-inner index, no parallel store, recursive teardown. The
  replay call site is ONE commit in the cube apply, so the three replay
  contexts (keyed, unkeyed, composed) cannot drift — the M27/M28/M30
  single-mechanism discipline.
- **A fourth expression scope.** `ExprCtx` grows `cube_scope`/`clone_cube`:
  in the quad fns' context the L3 bindings render as
  `cube_item`/`cube_index` (the codebase's established name for the third
  level), the four scopes resolving innermost first (item → cube → inner
  → outer). `cube_scope` is `None` in every pre-M36 context, so no
  pre-existing rendering moves (D-8). The quad trio
  (`apply_item_f{quad}`/`reconcile_item_f{quad}`/`key_of_f{quad}`) and the
  quad fire fns join the free-fn set like the cube trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 3`; the L4 body's own events and
  scalar binds admit; legs of any nested level, quadruply-nested lists,
  the nested bodies' own branches and slot fallbacks keep the precise
  E118 denial at the event's own span. The frontend item-surface machine
  grows the matching `TriplyNestedBody` level in both frontends — one
  state per frontend, no second code path can disagree with the
  admission.
- **The L5 boundary stays fail-closed.** A list on the L4 body (per-item⁵)
  keeps the precise denial — the boundary moves, it does not disappear;
  the state→per-item fan-out is untouched.

## Design decisions (ADR-0050)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M28→M30 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M36 arm for zero behavior change. The quad arm reuses the cube
  arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `cube_item`/`cube_index` for the L3 bindings in quad context: "cube" is
  the codebase's established third-level vocabulary, and the quad fns need
  a name distinct from the L4's own `item`/`index` without renaming any
  pre-existing param (D-8).
- The commit rides the CUBE apply (not a parallel call site): the cube
  replay's fan-out re-runs it per cube item per pass — the M30 commit
  discipline, one list deeper, one mechanism.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `for_event_quad_nested_list_compiles_per_item_quad` pins the plan's
  acceptance — the For on the L3 body compiles, the quad reconcile rides
  the cube apply, the L4 list mounts on the cube item fragment's own list
  table, the L4 handler attaches per fresh inner-inner-inner item, and the
  fire fn stays index-quad-addressed. 49 tests in the file, all green.
- Admission (`cargo test -p lig-admission --lib`): 24 green — the redrawn
  `for_handler_in_quadruply_nested_list_admits` pins the lifted zone
  (quoting the M30 report's carried line), and the new
  `for_handler_in_quintuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `TriplyNestedBody` surface level lifts the composed contract
  on both legs, no other frontend change.
- Fixture: `for-event-quad` (both frontend legs, 48 × 2 legs now) — the
  M30 cube shape one level deeper (`style`-free, keyed on every level);
  `lig fixtures verify` matches the committed canonical IR on both legs,
  and every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_quad.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 35 tests — the new
  `quad_list_events_mount_and_dispatch_per_item_quad` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, quad dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L4 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_quad` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-quad` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 40
  (reference median 1855.8 µs, ceiling 9300 µs, ≈5.0× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Per-item⁵ lists (a list on the L4 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- `CHANGELOG.md` stays pinned at the M25-era entries (last touched commit
  `bb85881`, 2026-11-26): the git-cliff regeneration never ran over the
  M26–M34 conventional commits, so the Unreleased section has no rows for
  nine milestones — reported; the M36 rows are added by hand in the
  established format and a release-time `git cliff` run reconciles the
  rest from history.
