# M45 milestone report — per-item¹² lists (the dodecuply-nested zone of the E118 discipline)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L11 (undecuply-nested) body crosses from fail-closed to
delivered: per-item¹² lists compile everywhere the per-item¹¹ family
compiles, and an event on the L12 body dispatches through the
index-DODEC-addressed fire fns. The M44 report carried the shape ("the next
level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L12 arm is the M44 arm one level deeper.** The L12 list mounts per
  undec item inside the undec replay, and the dodec reconcile addresses the
  UNDEC ITEM fragment's own list table (`ensure_list` resolves the L12
  For's branch anchor on the undec body's numbering; each undec item is
  its own `Fragment`) — the per-item-dodec state is the fragment-per-item
  itself: one outer index, one inner index, one cube index, one quad
  index, one penta index, one hexa index, one hepta index, one octo
  index, one nono index, one dec index, one undec index, one inner-inner-
  inner-inner-inner-inner-inner-inner-inner-inner-inner index, no parallel
  store, recursive teardown. The replay call site is ONE commit in the
  undec apply, so the four replay contexts (keyed, unkeyed, composed)
  cannot drift — the M27/M28/M30/M36/M37/M38/M39/M41/M42/M43/M44
  single-mechanism discipline.
- **A twelfth expression scope.** `ExprCtx` grows `undec_scope`/
  `clone_undec`: in the dodec fns' context the L11 bindings render as
  `undec_item`/`undec_index` (the codebase's established name for the
  eleventh level), the twelve scopes resolving innermost first (item →
  undec → dec → nono → octo → hepta → hexa → penta → quad → cube → inner
  → outer). `undec_scope` is `None` in every pre-M45 context, so no
  pre-existing rendering moves (D-8) — and the M15→M44 innermost-first
  scope walk (one row per level since the M37 refactor) gains the twelfth
  row, byte-identical on every pre-existing context. The dodec trio
  (`apply_item_f{dodec}`/`reconcile_item_f{dodec}`/`key_of_f{dodec}`) and
  the dodec fire fns join the free-fn set like the undec trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 11`; the L12 body's own events and
  scalar binds admit; legs of any nested level, dodecuply-nested lists,
  the nested bodies' own branches and slot fallbacks keep the precise
  E118 denial at the event's own span. The frontend item-surface machine
  grows the matching `DodecuplyNestedBody` level in both frontends — one
  state per frontend, no second code path can disagree with the admission.
- **The L13 boundary stays fail-closed.** A list on the L12 body
  (per-item¹³) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0059)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M44 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M45 arm for zero behavior change. The dodec arm reuses the
  undec arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `undec_item`/`undec_index` for the L11 bindings in dodec context:
  "undec" is the codebase's established eleventh-level vocabulary, and the
  dodec fns need a name distinct from the L12's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the UNDEC apply (not a parallel call site): the undec
  replay's fan-out re-runs it per undec item per pass — the M44 commit
  discipline, one list deeper, one mechanism. The undec apply's own
  `item`/`index` params ARE the undec level's bindings, feeding the dodec
  reconcile's `undec_item`/`undec_index` params — the compile-clean gate
  (the generated unit must compile, not just shape-match) pins the
  binding names exactly.

## Evidence

- Admission (`cargo test -p lig-admission --lib`): 32 green at M45 (31 at
  M44) — the redrawn `for_handler_in_dodecuply_nested_list_admits` pins
  the lifted zone (quoting the M44 report's carried line), and the
  `for_handler_in_tredecuply_nested_list_admits` test lands with the same
  series for the moved boundary (33 green at M46).
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `DodecuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-dodec` (both frontend legs, 57 × 2 legs after M45 —
  58 with the M46 tredec fixture) — the M44 undec shape one level deeper
  (`keyed on every level`); `lig fixtures verify` matches the committed
  canonical IR on both legs, and every pre-existing committed contract
  regenerated byte-identical through `lig fixtures parity-gen` (D-8) —
  the dodec triple is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 44 tests at M45 (43 at
  M44; 45 at M46) — the new `dodec_list_events_mount_and_dispatch_per_item_dodec`
  drives the whole lifecycle on the mock host: build-time mount of every
  level, one attach per fresh span, dodec dispatch with stale no-ops at
  every level, the fresh group's per-level mounts, the keyed L12 move
  repositioning the SAME fragment, the recursive teardown, and the fresh
  remount attaching exactly once.
- Example: `cargo run -p compile-clean --example for_event_dodec` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step (dispatch rides `fire_f12`, the twelve-index fire fn).
- Bench: `codegen/for-event-dodec` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 49
  (50 rows at M45; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item¹³ lists (a list on the L12 body) keep the precise E118 denial —
  the next level keeps the one-level-per-milestone recipe (carried,
  unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
