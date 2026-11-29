# M38 milestone report — per-item⁶ lists (the sextuply-nested zone of the E118 discipline)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L5 (quintuply-nested) body crosses from fail-closed to
delivered: per-item⁶ lists compile everywhere the per-item⁵ family
compiles, and an event on the L6 body dispatches through the
index-HEXA-addressed fire fns. The M37 report carried the shape ("the
next level keeps the one-level-per-milestone recipe"); the protocol is
now:

- **The L6 arm is the M37 arm one level deeper.** The L6 list mounts per
  penta item inside the penta replay, and the hexa reconcile addresses the
  PENTA ITEM fragment's own list table (`ensure_list` resolves the L6
  For's branch anchor on the penta body's numbering; each penta item is
  its own `Fragment`) — the per-item-hexa state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one inner-inner-inner-inner-inner index, no
  parallel store, recursive teardown. The replay call site is ONE commit
  in the penta apply, so the four replay contexts (keyed, unkeyed,
  composed) cannot drift — the M27/M28/M30/M36/M37 single-mechanism
  discipline.
- **A sixth expression scope.** `ExprCtx` grows `penta_scope`/`clone_penta`:
  in the hexa fns' context the L5 bindings render as
  `penta_item`/`penta_index` (the codebase's established name for the
  fifth level), the six scopes resolving innermost first (item → penta →
  quad → cube → inner → outer). `penta_scope` is `None` in every pre-M38
  context, so no pre-existing rendering moves (D-8) — and the M15→M37
  innermost-first scope walk (one row per level since the M37 refactor)
  gains the sixth row, byte-identical on every pre-existing context. The
  hexa trio (`apply_item_f{hexa}`/`reconcile_item_f{hexa}`/`key_of_f{hexa}`)
  and the hexa fire fns join the free-fn set like the penta trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 5`; the L6 body's own events and
  scalar binds admit; legs of any nested level, sextuply-nested lists,
  the nested bodies' own branches and slot fallbacks keep the precise
  E118 denial at the event's own span. The frontend item-surface machine
  grows the matching `QuintuplyNestedBody` level in both frontends — one
  state per frontend, no second code path can disagree with the admission.
- **The L7 boundary stays fail-closed.** A list on the L6 body (per-item⁷)
  keeps the precise denial — the boundary moves, it does not disappear;
  the state→per-item fan-out is untouched.

## Design decisions (ADR-0052)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M37 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M38 arm for zero behavior change. The hexa arm reuses the
  penta arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `penta_item`/`penta_index` for the L5 bindings in hexa context: "penta"
  is the codebase's established fifth-level vocabulary, and the hexa fns
  need a name distinct from the L6's own `item`/`index` without renaming
  any pre-existing param (D-8).
- The commit rides the PENTA apply (not a parallel call site): the penta
  replay's fan-out re-runs it per penta item per pass — the M37 commit
  discipline, one list deeper, one mechanism.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `for_event_hexa_nested_list_compiles_per_item_hexa` pins the plan's
  acceptance — the For on the L5 body compiles, the hexa reconcile rides
  the penta apply, the L6 list mounts on the penta item fragment's own
  list table, the L6 handler attaches per fresh
  inner-inner-inner-inner-inner item, and the fire fn stays
  index-hexa-addressed. 51 tests in the file, all green.
- Admission (`cargo test -p lig-admission --lib`): 26 green — the redrawn
  `for_handler_in_sextuply_nested_list_admits` pins the lifted zone
  (quoting the M37 report's carried line), and the new
  `for_handler_in_septuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `QuintuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-hexa` (both frontend legs, 50 × 2 legs now) — the
  M37 penta shape one level deeper (`style`-free, keyed on every level);
  `lig fixtures verify` matches the committed canonical IR on both legs,
  and every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_hexa.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 37 tests — the new
  `hexa_list_events_mount_and_dispatch_per_item_hexa` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, hexa dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L6 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_hexa` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-hexa` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 42
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Per-item⁷ lists (a list on the L6 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- Pre-M38 CHANGELOG drift (the Unreleased section carried no rows for the
  M26–M35 milestones; the M36/M37 rows were hand-added at HEAD) is
  reconciled additively this milestone: the M36 admission line's mangled
  duplicate prefix is repaired and the M38 rows join the hand-added
  format, with a release-time `git cliff` run covering the rest of
  history.
