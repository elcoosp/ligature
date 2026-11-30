# M44 milestone report — per-item¹¹ lists (the undecuply-nested zone of the E118 discipline)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L10 (decuply-nested) body crosses from fail-closed to
delivered: per-item¹¹ lists compile everywhere the per-item¹⁰ family
compiles, and an event on the L11 body dispatches through the
index-UNDEC-addressed fire fns. The M43 report carried the shape ("the next
level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L11 arm is the M43 arm one level deeper.** The L11 list mounts per
  dec item inside the dec replay, and the undec reconcile addresses the
  DEC ITEM fragment's own list table (`ensure_list` resolves the L11
  For's branch anchor on the dec body's numbering; each dec item is
  its own `Fragment`) — the per-item-undec state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one hepta index, one octo
  index, one nono index, one dec index, one inner-inner-inner-inner-
  inner-inner-inner-inner-inner-inner index, no parallel store, recursive
  teardown. The replay call site is ONE commit in the dec apply, so the
  four replay contexts (keyed, unkeyed, composed) cannot drift — the
  M27/M28/M30/M36/M37/M38/M39/M41/M42/M43 single-mechanism discipline.
- **An eleventh expression scope.** `ExprCtx` grows `dec_scope`/
  `clone_dec`: in the undec fns' context the L10 bindings render as
  `dec_item`/`dec_index` (the codebase's established name for the tenth
  level), the eleven scopes resolving innermost first (item → dec → nono →
  octo → hepta → hexa → penta → quad → cube → inner → outer). `dec_scope`
  is `None` in every pre-M44 context, so no pre-existing rendering moves
  (D-8) — and the M15→M43 innermost-first scope walk (one row per level
  since the M37 refactor) gains the eleventh row, byte-identical on every
  pre-existing context. The undec trio
  (`apply_item_f{undec}`/`reconcile_item_f{undec}`/`key_of_f{undec}`) and
  the undec fire fns join the free-fn set like the dec trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 10`; the L11 body's own events and
  scalar binds admit; legs of any nested level, undecuply-nested lists, the
  nested bodies' own branches and slot fallbacks keep the precise E118
  denial at the event's own span. The frontend item-surface machine grows
  the matching `UndecuplyNestedBody` level in both frontends — one state
  per frontend, no second code path can disagree with the admission.
- **The L12 boundary stays fail-closed.** A list on the L11 body
  (per-item¹²) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0058)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M43 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M44 arm for zero behavior change. The undec arm reuses the
  dec arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `dec_item`/`dec_index` for the L10 bindings in undec context: "dec" is
  the codebase's established tenth-level vocabulary, and the undec fns
  need a name distinct from the L11's own `item`/`index` without renaming
  any pre-existing param (D-8).
- The commit rides the DEC apply (not a parallel call site): the dec
  replay's fan-out re-runs it per dec item per pass — the M43 commit
  discipline, one list deeper, one mechanism. The dec apply's own
  `item`/`index` params ARE the dec level's bindings, feeding the undec
  reconcile's `dec_item`/`dec_index` params — the compile-clean gate
  (the generated unit must compile, not just shape-match) pins the
  binding names exactly.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 57 green — the new
  `for_event_undec_nested_list_compiles_per_item_undec` pins the plan's
  acceptance (quoting the M43 report's carried line): the For on the L10
  body compiles, the undec reconcile rides the dec apply, the L11 list
  mounts on the dec item fragment's own list table, the L11 handler
  attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner-
  inner-inner item, and the fire fn stays index-undec-addressed.
- Admission (`cargo test -p lig-admission --lib`): 31 green — the redrawn
  `for_handler_in_undecuply_nested_list_admits` pins the lifted zone
  (quoting the M43 report's carried line), and the new
  `for_handler_in_dodecuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `UndecuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-undec` (both frontend legs, 56 × 2 legs now) — the
  M43 dec shape one level deeper (`keyed on every level`); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_undec.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 43 tests — the new
  `undec_list_events_mount_and_dispatch_per_item_undec` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, undec dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L11 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_undec` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-undec` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 48
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item¹² lists (a list on the L11 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
