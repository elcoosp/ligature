# M39 milestone report — per-item⁷ lists (the septuply-nested zone of the E118 discipline)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L6 (sextuply-nested) body crosses from fail-closed to
delivered: per-item⁷ lists compile everywhere the per-item⁶ family
compiles, and an event on the L7 body dispatches through the
index-HEPTA-addressed fire fns. The M38 report carried the shape ("the
next level keeps the one-level-per-milestone recipe"); the protocol is
now:

- **The L7 arm is the M38 arm one level deeper.** The L7 list mounts per
  hexa item inside the hexa replay, and the hepta reconcile addresses the
  HEXA ITEM fragment's own list table (`ensure_list` resolves the L7
  For's branch anchor on the hexa body's numbering; each hexa item is
  its own `Fragment`) — the per-item-hepta state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one inner-inner-inner-inner-inner-inner index, no
  parallel store, recursive teardown. The replay call site is ONE commit
  in the hexa apply, so the four replay contexts (keyed, unkeyed,
  composed) cannot drift — the M27/M28/M30/M36/M37/M38 single-mechanism
  discipline.
- **A seventh expression scope.** `ExprCtx` grows `hexa_scope`/`clone_hexa`:
  in the hepta fns' context the L6 bindings render as
  `hexa_item`/`hexa_index` (the codebase's established name for the
  sixth level), the seven scopes resolving innermost first (item → hexa → penta → quad → cube → inner → outer). `hexa_scope` is `None` in every pre-M39
  context, so no pre-existing rendering moves (D-8) — and the M15→M38
  innermost-first scope walk (one row per level since the M37 refactor)
  gains the seventh row, byte-identical on every pre-existing context. The
  hepta trio (`apply_item_f{hepta}`/`reconcile_item_f{hepta}`/`key_of_f{hepta}`)
  and the hepta fire fns join the free-fn set like the hexa trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 6`; the L7 body's own events and
  scalar binds admit; legs of any nested level, septuply-nested lists,
  the nested bodies' own branches and slot fallbacks keep the precise
  E118 denial at the event's own span. The frontend item-surface machine
  grows the matching `SextuplyNestedBody` level in both frontends — one
  state per frontend, no second code path can disagree with the admission.
- **The L8 boundary stays fail-closed.** A list on the L7 body (per-item⁸)
  keeps the precise denial — the boundary moves, it does not disappear;
  the state→per-item fan-out is untouched.

## Design decisions (ADR-0053)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M38 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M39 arm for zero behavior change. The hepta arm reuses the
  hexa arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `hexa_item`/`hexa_index` for the L6 bindings in hepta context: "hexa"
  is the codebase's established sixth-level vocabulary, and the hepta fns
  need a name distinct from the L7's own `item`/`index` without renaming
  any pre-existing param (D-8).
- The commit rides the HEXA apply (not a parallel call site): the hexa
  replay's fan-out re-runs it per hexa item per pass — the M38 commit
  discipline, one list deeper, one mechanism.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `for_event_hepta_nested_list_compiles_per_item_hepta` pins the plan's
  acceptance — the For on the L6 body compiles, the hepta reconcile rides
  the hexa apply, the L7 list mounts on the hexa item fragment's own
  list table, the L7 handler attaches per fresh
  inner-inner-inner-inner-inner-inner item, and the fire fn stays
  index-hepta-addressed. 52 tests in the file, all green.
- Admission (`cargo test -p lig-admission --lib`): 27 green — the redrawn
  `for_handler_in_septuply_nested_list_admits` pins the lifted zone
  (quoting the M38 report's carried line), and the new
  `for_handler_in_octuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `SextuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-hepta` (both frontend legs, 51 × 2 legs now) — the
  M38 hexa shape one level deeper (`style`-free, keyed on every level);
  `lig fixtures verify` matches the committed canonical IR on both legs,
  and every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_hepta.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 38 tests — the new
  `hepta_list_events_mount_and_dispatch_per_item_hepta` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, hepta dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L7 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_hepta` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-hepta` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 43
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Per-item⁸ lists (a list on the L7 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- Pre-M39 CHANGELOG drift (the Unreleased section carried no rows for the
  M26–M35 milestones; the M36–M38 rows were hand-added at HEAD) is
  reconciled additively this milestone: the M39 rows join the hand-added
  format, with a release-time `git cliff` run covering the rest of
  history.
