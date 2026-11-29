# M41 milestone report — per-item⁸ lists (the octuply-nested zone of the E118 discipline)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L7 (septuply-nested) body crosses from fail-closed to
delivered: per-item⁸ lists compile everywhere the per-item⁷ family
compiles, and an event on the L8 body dispatches through the
index-OCT-addressed fire fns. The M40 report carried the shape ("the next
level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L8 arm is the M39 arm one level deeper.** The L8 list mounts per
  hepta item inside the hepta replay, and the octo reconcile addresses the
  HEPTA ITEM fragment's own list table (`ensure_list` resolves the L8
  For's branch anchor on the hepta body's numbering; each hepta item is
  its own `Fragment`) — the per-item-octo state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one hepta index, one
  inner-inner-inner-inner-inner-inner-inner index, no parallel store,
  recursive teardown. The replay call site is ONE commit in the hepta
  apply, so the four replay contexts (keyed, unkeyed, composed) cannot
  drift — the M27/M28/M30/M36/M37/M38/M39 single-mechanism discipline.
- **An eighth expression scope.** `ExprCtx` grows `hepta_scope`/
  `clone_hepta`: in the octo fns' context the L7 bindings render as
  `hepta_item`/`hepta_index` (the codebase's established name for the
  seventh level), the eight scopes resolving innermost first (item →
  hepta → hexa → penta → quad → cube → inner → outer). `hepta_scope` is
  `None` in every pre-M41 context, so no pre-existing rendering moves
  (D-8) — and the M15→M39 innermost-first scope walk (one row per level
  since the M37 refactor) gains the eighth row, byte-identical on every
  pre-existing context. The octo trio
  (`apply_item_f{octo}`/`reconcile_item_f{octo}`/`key_of_f{octo}`) and the
  octo fire fns join the free-fn set like the hepta trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 7`; the L8 body's own events and
  scalar binds admit; legs of any nested level, octuply-nested lists, the
  nested bodies' own branches and slot fallbacks keep the precise E118
  denial at the event's own span. The frontend item-surface machine grows
  the matching `SeptuplyNestedBody` level in both frontends — one state
  per frontend, no second code path can disagree with the admission.
- **The L9 boundary stays fail-closed.** A list on the L8 body
  (per-item⁹) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0055)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M39 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M41 arm for zero behavior change. The octo arm reuses the
  hepta arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `hepta_item`/`hepta_index` for the L7 bindings in octo context: "hepta"
  is the codebase's established seventh-level vocabulary, and the octo
  fns need a name distinct from the L8's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the HEPTA apply (not a parallel call site): the hepta
  replay's fan-out re-runs it per hepta item per pass — the M39 commit
  discipline, one list deeper, one mechanism. The hepta apply's own
  `item`/`index` params ARE the hepta level's bindings, feeding the octo
  reconcile's `hepta_item`/`hepta_index` params — the compile-clean gate
  (the generated unit must compile, not just shape-match) pins the
  binding names exactly.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 54 green — the new
  `for_event_octo_nested_list_compiles_per_item_octo` pins the plan's
  acceptance (quoting the M40 report's carried line): the For on the L7
  body compiles, the octo reconcile rides the hepta apply, the L8 list
  mounts on the hepta item fragment's own list table, the L8 handler
  attaches per fresh inner-inner-inner-inner-inner-inner-inner item, and
  the fire fn stays index-oct-addressed.
- Admission (`cargo test -p lig-admission --lib`): 28 green — the redrawn
  `for_handler_in_octuply_nested_list_admits` pins the lifted zone
  (quoting the M40 report's carried line), and the new
  `for_handler_in_nonuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `SeptuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-octo` (both frontend legs, 53 × 2 legs now) — the
  M39 hepta shape one level deeper (`keyed on every level`); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_octo.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 40 tests — the new
  `octo_list_events_mount_and_dispatch_per_item_octo` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, octo dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L8 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_octo` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-octo` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 45
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item⁹ lists (a list on the L8 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M40 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
