# ADR-0052: M38 — per-item⁶ lists (the sextuply-nested zone of the E118 discipline)

- Status: accepted (M38)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴) and M37's penta lists (per-item⁵): a For on the L5
(quintuply-nested) body — per-item⁶ — kept the fail-closed denial
everywhere. The M37 report carried it: "Per-item⁶ lists (a list on the L5
body) keep the precise E118 denial — the next level keeps the
one-level-per-milestone recipe (carried, unchanged)". ADR-0051
§Consequences carried the same row, the codegen backstop denied the shape
precisely ("a list on the quintuply-nested body (per-item⁶) keeps the
fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 4`. Every mechanism the lift needs shipped with the M37
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M37 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L6 arm

The `emit_item_hexa_list_arm` clones the M37 arm one level deeper: the L6
list mounts per PENTA item inside the penta replay, and the hexa reconcile
addresses the PENTA ITEM fragment's own list table (`ensure_list` resolves
the L6 For's branch anchor on the penta body's numbering; each penta item
is its own `Fragment`). The per-item-hexa state is the fragment-per-item
itself — one outer index, one inner index, one cube index, one quad index,
one penta index, one inner-inner-inner-inner-inner index, no parallel
store, and the recursive teardown disposes the L6 table with the penta
item. The replay call site is ONE commit in the penta apply
(`apply_item_f{penta_body}`), so the replay contexts (keyed, unkeyed,
composed) cannot drift — the M27/M28/M30/M36/M37 single-mechanism
discipline.

### 2. A sixth expression scope, named for the level it encloses

`ExprCtx` grows `penta_scope`/`clone_penta`: in the hexa fns' context the
L5 item/index bindings render as `penta_item`/`penta_index` — "penta" is
the codebase's established name for the fifth level (the M37 arm, its
expr helpers and its fns all say penta). The six scopes resolve innermost
first (item → penta → quad → cube → inner → outer); `penta_scope` is
`None` in every pre-M38 context, so no pre-existing rendering moves (D-8).
The hexa trio (`apply_item_f{hexa}` with fourteen params,
`reconcile_item_f{hexa}` addressing the penta item's table,
`key_of_f{hexa}`) and the index-HEXA fire fns (`fire_f{hexa}_d{n}`: outer,
inner, cube, quad, penta, inner-inner-inner-inner-inner) complete the
level. The M15→M37 scope resolution — one innermost-first scope walk since
the M37 refactor — gains one row, byte-identical on every pre-M38 context.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 5`: the L6
body's own events and binds admit, a leg of any nested level stays denied,
and everything deeper (sextuply-nested lists, legs' own branches, nested
bodies' own branches, slot fallbacks) keeps the precise E118 denial at its
own span. The frontend item-surface machine grows the matching
`QuintuplyNestedBody` level in both frontends — one state per frontend, no
second code path can disagree with the admission.

### 4. Byte-stability holds

Every pre-existing gen module stays byte-identical through `lig fixtures
gen` (D-8): the hexa arm only exists for shapes that carry a For on the L5
body, `penta_scope` is `None` outside the hexa context, and no committed
fixture carries the shape (the hexa fns are new, nothing else
regenerated).

## Consequences

- The two-leg `for-event-hexa` fixture (50 × 2 legs now) pins the
  generated shape: the hexa reconcile + apply + key trio, the penta apply's
  replay commit, the attach per fresh inner-inner-inner-inner-inner item,
  and the index-hexa fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`hexa_list_events_mount_and_dispatch_per_item_hexa`) and the
  `for_event_hexa` walkthrough pin the runtime story: hexa fan-out, stale
  no-ops at every level, the keyed L6 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_hexa` row (43 rows), all
  enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁷ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical through
  `lig fixtures gen`.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
