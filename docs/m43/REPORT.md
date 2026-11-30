# M43 milestone report — per-item¹⁰ lists (the decuply-nested zone of the E118 discipline)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L9 (nonuply-nested) body crosses from fail-closed to
delivered: per-item¹⁰ lists compile everywhere the per-item⁹ family
compiles, and an event on the L10 body dispatches through the
index-DEC-addressed fire fns. The M42 report carried the shape ("the next
level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L10 arm is the M42 arm one level deeper.** The L10 list mounts per
  nono item inside the nono replay, and the dec reconcile addresses the
  NONO ITEM fragment's own list table (`ensure_list` resolves the L10
  For's branch anchor on the nono body's numbering; each nono item is
  its own `Fragment`) — the per-item-dec state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one hepta index, one octo
  index, one nono index, one inner-inner-inner-inner-inner-inner-inner-
  inner-inner index, no parallel store, recursive teardown. The replay
  call site is ONE commit in the nono apply, so the four replay contexts
  (keyed, unkeyed, composed) cannot drift — the
  M27/M28/M30/M36/M37/M38/M39/M41/M42 single-mechanism discipline.
- **A tenth expression scope.** `ExprCtx` grows `nono_scope`/
  `clone_nono`: in the dec fns' context the L9 bindings render as
  `nono_item`/`nono_index` (the codebase's established name for the ninth
  level), the ten scopes resolving innermost first (item → nono → octo →
  hepta → hexa → penta → quad → cube → inner → outer). `nono_scope` is
  `None` in every pre-M43 context, so no pre-existing rendering moves
  (D-8) — and the M15→M42 innermost-first scope walk (one row per level
  since the M37 refactor) gains the tenth row, byte-identical on every
  pre-existing context. The dec trio
  (`apply_item_f{dec}`/`reconcile_item_f{dec}`/`key_of_f{dec}`) and the
  dec fire fns join the free-fn set like the nono trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 9`; the L10 body's own events and
  scalar binds admit; legs of any nested level, decuply-nested lists, the
  nested bodies' own branches and slot fallbacks keep the precise E118
  denial at the event's own span. The frontend item-surface machine grows
  the matching `DecuplyNestedBody` level in both frontends — one state
  per frontend, no second code path can disagree with the admission.
- **The L11 boundary stays fail-closed.** A list on the L10 body
  (per-item¹¹) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0057)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M42 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M43 arm for zero behavior change. The dec arm reuses the
  nono arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `nono_item`/`nono_index` for the L9 bindings in dec context: "nono" is
  the codebase's established ninth-level vocabulary, and the dec fns need
  a name distinct from the L10's own `item`/`index` without renaming any
  pre-existing param (D-8).
- The commit rides the NONO apply (not a parallel call site): the nono
  replay's fan-out re-runs it per nono item per pass — the M42 commit
  discipline, one list deeper, one mechanism. The nono apply's own
  `item`/`index` params ARE the nono level's bindings, feeding the dec
  reconcile's `nono_item`/`nono_index` params — the compile-clean gate
  (the generated unit must compile, not just shape-match) pins the
  binding names exactly.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 56 green — the new
  `for_event_dec_nested_list_compiles_per_item_dec` pins the plan's
  acceptance (quoting the M42 report's carried line): the For on the L9
  body compiles, the dec reconcile rides the nono apply, the L10 list
  mounts on the nono item fragment's own list table, the L10 handler
  attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner-
  inner item, and the fire fn stays index-dec-addressed.
- Admission (`cargo test -p lig-admission --lib`): 30 green — the redrawn
  `for_handler_in_decuply_nested_list_admits` pins the lifted zone
  (quoting the M42 report's carried line), and the new
  `for_handler_in_undecuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `DecuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-dec` (both frontend legs, 55 × 2 legs now) — the
  M42 nono shape one level deeper (`keyed on every level`); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_dec.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 42 tests — the new
  `dec_list_events_mount_and_dispatch_per_item_dec` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, dec dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L10 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_dec` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-dec` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 47
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item¹¹ lists (a list on the L10 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M42 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
