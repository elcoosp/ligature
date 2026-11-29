# M42 milestone report — per-item⁹ lists (the nonuply-nested zone of the E118 discipline)

Date: 2026-11-29 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L8 (octuply-nested) body crosses from fail-closed to
delivered: per-item⁹ lists compile everywhere the per-item⁸ family
compiles, and an event on the L9 body dispatches through the
index-NON-addressed fire fns. The M41 report carried the shape ("the next
level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L9 arm is the M41 arm one level deeper.** The L9 list mounts per
  octo item inside the octo replay, and the nono reconcile addresses the
  OCTO ITEM fragment's own list table (`ensure_list` resolves the L9
  For's branch anchor on the octo body's numbering; each octo item is
  its own `Fragment`) — the per-item-nono state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one hepta index, one octo
  index, one inner-inner-inner-inner-inner-inner-inner-inner index, no
  parallel store, recursive teardown. The replay call site is ONE commit
  in the octo apply, so the four replay contexts (keyed, unkeyed,
  composed) cannot drift — the M27/M28/M30/M36/M37/M38/M39/M41
  single-mechanism discipline.
- **A ninth expression scope.** `ExprCtx` grows `octo_scope`/
  `clone_octo`: in the nono fns' context the L8 bindings render as
  `octo_item`/`octo_index` (the codebase's established name for the
  eighth level), the nine scopes resolving innermost first (item → octo →
  hepta → hexa → penta → quad → cube → inner → outer). `octo_scope` is
  `None` in every pre-M42 context, so no pre-existing rendering moves
  (D-8) — and the M15→M41 innermost-first scope walk (one row per level
  since the M37 refactor) gains the ninth row, byte-identical on every
  pre-existing context. The nono trio
  (`apply_item_f{nono}`/`reconcile_item_f{nono}`/`key_of_f{nono}`) and the
  nono fire fns join the free-fn set like the octo trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 8`; the L9 body's own events and
  scalar binds admit; legs of any nested level, nonuply-nested lists, the
  nested bodies' own branches and slot fallbacks keep the precise E118
  denial at the event's own span. The frontend item-surface machine grows
  the matching `OctuplyNestedBody` level in both frontends — one state
  per frontend, no second code path can disagree with the admission.
- **The L10 boundary stays fail-closed.** A list on the L9 body
  (per-item¹⁰) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0056)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M41 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M42 arm for zero behavior change. The nono arm reuses the
  octo arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `octo_item`/`octo_index` for the L8 bindings in nono context: "octo"
  is the codebase's established eighth-level vocabulary, and the nono
  fns need a name distinct from the L9's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the OCTO apply (not a parallel call site): the octo
  replay's fan-out re-runs it per octo item per pass — the M41 commit
  discipline, one list deeper, one mechanism. The octo apply's own
  `item`/`index` params ARE the octo level's bindings, feeding the nono
  reconcile's `octo_item`/`octo_index` params — the compile-clean gate
  (the generated unit must compile, not just shape-match) pins the
  binding names exactly.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 55 green — the new
  `for_event_nono_nested_list_compiles_per_item_nono` pins the plan's
  acceptance (quoting the M41 report's carried line): the For on the L8
  body compiles, the nono reconcile rides the octo apply, the L9 list
  mounts on the octo item fragment's own list table, the L9 handler
  attaches per fresh inner-inner-inner-inner-inner-inner-inner-inner
  item, and the fire fn stays index-non-addressed.
- Admission (`cargo test -p lig-admission --lib`): 29 green — the redrawn
  `for_handler_in_nonuply_nested_list_admits` pins the lifted zone
  (quoting the M41 report's carried line), and the new
  `for_handler_in_decuply_nested_list_is_e118` pins the moved boundary.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `OctuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-nono` (both frontend legs, 54 × 2 legs now) — the
  M41 octo shape one level deeper (`keyed on every level`); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing gen module stayed byte-identical through `lig
  fixtures gen` (D-8) — `for_event_nono.rs` is new, nothing else
  regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 41 tests — the new
  `nono_list_events_mount_and_dispatch_per_item_nono` drives the whole
  lifecycle on the mock host: build-time mount of every level, one attach
  per fresh span, nono dispatch with stale no-ops at every level, the
  fresh group's per-level mounts, the keyed L9 move repositioning the
  SAME fragment, the recursive teardown, and the fresh remount attaching
  exactly once.
- Example: `cargo run -p compile-clean --example for_event_nono` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step.
- Bench: `codegen/for-event-nono` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 46
  (reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item¹⁰ lists (a list on the L9 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M41 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
