# M46 milestone report — per-item¹³ lists (the tredecuply-nested zone of the E118 discipline)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the depth lineage's next level — one level per mechanism milestone)

A For on the L12 (dodecuply-nested) body crosses from fail-closed to
delivered: per-item¹³ lists compile everywhere the per-item¹² family
compiles, and an event on the L13 body dispatches through the
index-TREDEC-addressed fire fns. The M45 report carried the shape ("the
next level keeps the one-level-per-milestone recipe"); the protocol is now:

- **The L13 arm is the M45 arm one level deeper.** The L13 list mounts per
  dodec item inside the dodec replay, and the tredec reconcile addresses
  the DODEC ITEM fragment's own list table (`ensure_list` resolves the
  L13 For's branch anchor on the dodec body's numbering; each dodec item
  is its own `Fragment`) — the per-item-tredec state is the
  fragment-per-item itself: one outer index, one inner index, one cube
  index, one quad index, one penta index, one hexa index, one hepta
  index, one octo index, one nono index, one dec index, one undec index,
  one dodec index, one inner-inner-inner-inner-inner-inner-inner-inner-
  inner-inner-inner index, no parallel store, recursive teardown. The
  replay call site is ONE commit in the dodec apply, so the four replay
  contexts (keyed, unkeyed, composed) cannot drift — the
  M27/M28/M30/M36/M37/M38/M39/M41/M42/M43/M44/M45 single-mechanism
  discipline.
- **A thirteenth expression scope.** `ExprCtx` grows `dodec_scope`/
  `clone_dodec`: in the tredec fns' context the L12 bindings render as
  `dodec_item`/`dodec_index` (the codebase's established name for the
  twelfth level), the thirteen scopes resolving innermost first (item →
  dodec → undec → dec → nono → octo → hepta → hexa → penta → quad → cube
  → inner → outer). `dodec_scope` is `None` in every pre-M46 context, so
  no pre-existing rendering moves (D-8) — and the M15→M45 innermost-first
  scope walk (one row per level since the M37 refactor) gains the
  thirteenth row, byte-identical on every pre-existing context. The
  tredec trio (`apply_item_f{tredec}`/`reconcile_item_f{tredec}`/
  `key_of_f{tredec}`) and the tredec fire fns join the free-fn set like
  the dodec trio did.
- **The admission predicate grows in place.** `walk_item_body_events`
  admits the chain to `nested_depth <= 12`; the L13 body's own events and
  scalar binds admit; legs of any nested level, tredecuply-nested lists,
  the nested bodies' own branches and slot fallbacks keep the precise
  E118 denial at the event's own span. The frontend item-surface machine
  grows the matching `TredecuplyNestedBody` level in both frontends — one
  state per frontend, no second code path can disagree with the admission.
- **The L14 boundary stays fail-closed.** A list on the L13 body
  (per-item¹⁴) keeps the precise denial — the boundary moves, it does not
  disappear; the state→per-item fan-out is untouched.

## Design decisions (ADR-0060)

- One more hardcoded level over a depth-N parameterization: the plan's own
  prescription is "one level per mechanism milestone", the M30→M45 arms
  are the proven mechanism, and a level-descriptor refactor would touch
  every pre-M46 arm for zero behavior change. The tredec arm reuses the
  dodec arm's structure verbatim (validation order, commit folding, attach
  placement), so the next level — if ever wanted — has the same one-level
  recipe.
- `dodec_item`/`dodec_index` for the L12 bindings in tredec context:
  "dodec" is the codebase's established twelfth-level vocabulary, and the
  tredec fns need a name distinct from the L13's own `item`/`index`
  without renaming any pre-existing param (D-8).
- The commit rides the DODEC apply (not a parallel call site): the dodec
  replay's fan-out re-runs it per dodec item per pass — the M45 commit
  discipline, one list deeper, one mechanism. The dodec apply's own
  `item`/`index` params ARE the dodec level's bindings, feeding the
  tredec reconcile's `dodec_item`/`dodec_index` params — the
  compile-clean gate (the generated unit must compile, not just
  shape-match) pins the binding names exactly.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 58 green (57 at
  M45) — the new `for_event_tredec_nested_list_compiles_per_item_tredec`
  pins the plan's acceptance (quoting the M45 report's carried line): the
  For on the L12 body compiles, the tredec reconcile rides the dodec
  apply, the L13 list mounts on the dodec item fragment's own list table,
  the L13 handler attaches per fresh inner-inner-inner-inner-inner-inner-
  inner-inner-inner-inner-inner item, and the fire fn stays
  index-tredec-addressed.
- Admission (`cargo test -p lig-admission --lib`): 33 green (32 at M45) —
  the redrawn `for_handler_in_tredecuply_nested_list_admits` pins the
  lifted zone (quoting the M45 report's carried line).
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — the `TredecuplyNestedBody` surface level lifts the composed
  contract on both legs, no other frontend change.
- Fixture: `for-event-tredec` (both frontend legs, 58 × 2 legs now) — the
  M45 dodec shape one level deeper (`keyed on every level`); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing committed contract regenerated byte-identical
  through `lig fixtures parity-gen` (D-8) — the tredec triple is new,
  nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 45 tests (44 at M45) —
  the new `tredec_list_events_mount_and_dispatch_per_item_tredec` drives
  the whole lifecycle on the mock host: build-time mount of every level,
  one attach per fresh span, tredec dispatch with stale no-ops at every
  level, the fresh group's per-level mounts, the keyed L13 move
  repositioning the SAME fragment, the recursive teardown, and the fresh
  remount attaching exactly once.
- Example: `cargo run -p compile-clean --example for_event_tredec` — the
  mount → dispatch → fan-out → move + teardown → remount walk printed
  step by step (dispatch rides `fire_f13`, the thirteen-index fire fn).
- Bench: `codegen/for-event-tredec` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 50
  (51 rows now; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs and html in branch-mount fills keep the precise denial — the
  callback cannot capture parent refs (ADR-0024 §4) and html is a host
  capability the record channel does not carry; their protocols stay real
  designs, unstarted (carried, unchanged).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
