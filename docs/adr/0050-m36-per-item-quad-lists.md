# ADR-0050: M36 — per-item⁴ lists (the quadruply-nested zone of the E118 discipline)

- Status: accepted (M36)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²) and M30's cube lists (per-item³): a For on the
L3 (doubly-nested) body — per-item⁴ — kept the fail-closed denial
everywhere. The M30 report carried it: "Per-item⁴ lists (a list on the L3
body) keep the precise E118 denial — the depth-N generalization stays
unstarted (the M27→M28→M30 precedent suggests one level per mechanism
milestone if it is ever wanted)". ADR-0044 §Consequences carried the same
row, and the codegen backstop denied the shape precisely ("a list on the
doubly-nested body (per-item × per-item × per-item × per-item) keeps the
fail-closed discipline"). Every mechanism the lift needs shipped with the
M30 arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M30 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L4 arm

The `emit_item_quad_list_arm` clones the M30 arm one level deeper: the L4
list mounts per CUBE item inside the cube replay, and the quad reconcile
addresses the CUBE ITEM fragment's own list table (`ensure_list` resolves
the L4 For's branch anchor on the cube body's numbering; each cube item is
its own `Fragment`). The per-item-quad state is the fragment-per-item
itself — one outer index, one inner index, one cube index, one
inner-inner-inner index, no parallel store, and the recursive teardown
disposes the L4 table with the cube item. The replay call site is ONE
commit in the cube apply (`apply_item_f{cube_body}`), so the replay
contexts (keyed, unkeyed, composed) cannot drift — the M27/M28/M30
single-mechanism discipline.

### 2. A fourth expression scope, named for the level it encloses

`ExprCtx` grows `cube_scope`/`clone_cube`: in the quad fns' context the
L3 item/index bindings render as `cube_item`/`cube_index` — "cube" is the
codebase's established name for the third list level (the M30 arm, its
expr helpers and its fns all say cube). The four scopes resolve innermost
first (item → cube → inner → outer); `cube_scope` is `None` in every
pre-M36 context, so the cube/nested/body rendering stays byte-for-byte
(D-8). The quad trio (`apply_item_f{quad}` with ten params,
`reconcile_item_f{quad}` addressing the cube item's table, `key_of_f{quad}`)
and the index-QUAD fire fns (`fire_f{quad}_d{n}`: outer, inner, cube,
inner-inner-inner) complete the level.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 3`: the L4
body's own events and binds admit, a leg of any nested level stays denied,
and everything deeper (quadruply-nested lists, legs' own branches, nested
bodies' own branches, slot fallbacks) keeps the precise E118 denial at its
own span. The frontend item-surface machine grows the matching
`TriplyNestedBody` level in both frontends — one state, no second code
path can disagree with the admission.

### 4. Byte-stability holds

Every pre-existing gen module stays byte-identical through `lig fixtures
gen` (D-8): the quad arm only exists for shapes that carry a For on the
L3 body, `cube_scope` is `None` outside the quad context, and no committed
fixture carries the shape (the quad fns are new, nothing else
regenerated).

## Consequences

- The two-leg `for-event-quad` fixture (48 × 2 legs now) pins the
  generated shape: the quad reconcile + apply + key trio, the cube apply's
  replay commit, the attach per fresh inner-inner-inner item, and the
  index-quad fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`quad_list_events_mount_and_dispatch_per_item_quad`) and the
  `for_event_quad` walkthrough pin the runtime story: quad fan-out, stale
  no-ops at every level, the keyed L4 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_quad` row (41 rows), all
  enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁵ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical through
  `lig fixtures gen`.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
