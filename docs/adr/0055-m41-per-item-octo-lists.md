# ADR-0055: M41 — per-item⁸ lists (the octuply-nested zone of the E118 discipline)

- Status: accepted (M41)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶)
and M39's hepta lists (per-item⁷): a For on the L7 (septuply-nested)
body — per-item⁸ — kept the fail-closed denial everywhere. The M40 report
carried it: "Per-item⁸ lists (a list on the L7 body) keep the precise
E118 denial — the next level keeps the one-level-per-milestone recipe
(carried, unchanged)". ADR-0054 §Consequences carried the same row, the
codegen backstop denied the shape precisely ("a list on the septuply-
nested body (per-item⁸) keeps the fail-closed discipline"), and the
admission walker kept the chain at `nested_depth <= 6`. Every mechanism
the lift needs shipped with the M39 arm: the E118 walk's `nested_depth`
chain, the per-item replay's list-table addressing, the index-addressed
fire fns, and the M15 attach discipline — the arm is the M39 mechanism
one level deeper, which is exactly what the plan's "one level per
mechanism milestone" prescription names.

## Decision

### 1. One level per mechanism milestone — the L8 arm

The `emit_item_octo_list_arm` clones the M39 arm one level deeper: the L8
list mounts per hepta item inside the hepta replay, and the octo
reconcile addresses the HEPTA ITEM fragment's own list table
(`ensure_list` resolves the L8 For's branch anchor on the hepta body's
numbering; each hepta item is its own `Fragment`) — the per-item-octo
state is the fragment-per-item itself: one outer index, one inner index,
one cube index, one quad index, one penta index, one hexa index, one
hepta index, one inner-inner-inner-inner-inner-inner-inner index, no
parallel store, recursive teardown. The replay call site is ONE commit in
the hepta apply, so the four replay contexts (keyed, unkeyed, composed)
cannot drift — the M27/M28/M30/M36/M37/M38/M39 single-mechanism
discipline.

### 2. An eighth expression scope

`ExprCtx` grows `hepta_scope`/`clone_hepta`: in the octo fns' context the
L7 bindings render as `hepta_item`/`hepta_index` (the codebase's
established name for the seventh level), the eight scopes resolving
innermost first (item → hepta → hexa → penta → quad → cube → inner →
outer). `hepta_scope` is `None` in every pre-M41 context, so no
pre-existing rendering moves (D-8) — and the M15→M39 innermost-first
scope walk (one row per level since the M37 refactor) gains the eighth
row, byte-identical on every pre-existing context. The octo trio
(`apply_item_f{octo}`/`reconcile_item_f{octo}`/`key_of_f{octo}`) and the
octo fire fns join the free-fn set like the hepta trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 7`; the L8
body's own events and scalar binds admit; legs of any nested level,
octuply-nested lists, the nested bodies' own branches and slot fallbacks
keep the precise E118 denial at the event's own span. The frontend
item-surface machine grows the matching `SeptuplyNestedBody` level in
both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L9 boundary stays fail-closed

A list on the L8 body (per-item⁹) keeps the precise denial — the
boundary moves, it does not disappear; the state→per-item fan-out is
untouched.

## Trade-offs accepted

- One more hardcoded level over a depth-N parameterization: the plan's
  own prescription is "one level per mechanism milestone", the
  M30→M39 arms are the proven mechanism, and a level-descriptor refactor
  would touch every pre-M41 arm for zero behavior change. The octo arm
  reuses the hepta arm's structure verbatim (validation order, commit
  folding, attach placement), so the next level — if ever wanted — has
  the same one-level recipe.
- `hepta_item`/`hepta_index` for the L7 bindings in octo context:
  "hepta" is the codebase's established seventh-level vocabulary, and the
  octo fns need a name distinct from the L8's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the HEPTA apply (not a parallel call site): the hepta
  replay's fan-out re-runs it per hepta item per pass — the M39 commit
  discipline, one list deeper, one mechanism. The hepta apply's own
  `item`/`index` params ARE the hepta level's bindings, feeding the octo
  reconcile's `hepta_item`/`hepta_index` params.

## Consequences

- The two-leg `for-event-octo` fixture pins the
  generated shape: the octo reconcile + apply + key trio, the hepta
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner item, and the index-oct fire
  fn; `lig fixtures verify` matches the committed canonical IR on both
  legs.
- The demo (`octo_list_events_mount_and_dispatch_per_item_octo`) and the
  `for_event_octo` walkthrough pin the runtime story: octo fan-out, stale
  no-ops at every level, the keyed L8 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_octo` row (46 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁹ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
