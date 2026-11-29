# ADR-0053: M39 — per-item⁷ lists (the septuply-nested zone of the E118 discipline)

- Status: accepted (M39)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵) and M38's hexa lists
(per-item⁶): a For on the L6 (sextuply-nested) body — per-item⁷ — kept
the fail-closed denial everywhere. The M38 report carried it: "Per-item⁷
lists (a list on the L6 body) keep the precise E118 denial — the next
level keeps the one-level-per-milestone recipe (carried, unchanged)".
ADR-0052 §Consequences carried the same row, the codegen backstop denied
the shape precisely ("a list on the sextuply-nested body (per-item⁷) keeps
the fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 5`. Every mechanism the lift needs shipped with the M38
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M38 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L7 arm

The `emit_item_hepta_list_arm` clones the M38 arm one level deeper: the L7
list mounts per HEXA item inside the hexa replay, and the hepta reconcile
addresses the HEXA ITEM fragment's own list table (`ensure_list` resolves
the L7 For's branch anchor on the hexa body's numbering; each hexa item
is its own `Fragment`). The per-item-hepta state is the fragment-per-item
itself — one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one inner-inner-inner-inner-inner-inner
index, no parallel store, and the recursive teardown disposes the L7 table
with the hexa item. The replay call site is ONE commit in the hexa apply
(`apply_item_f{hexa_body}`), so the replay contexts (keyed, unkeyed,
composed) cannot drift — the M27/M28/M30/M36/M37/M38 single-mechanism
discipline.

### 2. A seventh expression scope, named for the level it encloses

`ExprCtx` grows `hexa_scope`/`clone_hexa`: in the hepta fns' context the
L6 item/index bindings render as `hexa_item`/`hexa_index` — "hexa" is
the codebase's established name for the sixth level (the M38 arm, its
expr helpers and its fns all say hexa). The seven scopes resolve innermost
first (item → hexa → penta → quad → cube → inner → outer); `hexa_scope` is
`None` in every pre-M39 context, so no pre-existing rendering moves (D-8).
The hepta trio (`apply_item_f{hepta}` with sixteen params,
`reconcile_item_f{hepta}` addressing the hexa item's table,
`key_of_f{hepta}`) and the index-HEPTA fire fns (`fire_f{hepta}_d{n}`:
outer, inner, cube, quad, penta, hexa,
inner-inner-inner-inner-inner-inner) complete the level. The M15→M38
scope resolution — one innermost-first scope walk since the M37 refactor —
gains one row, byte-identical on every pre-M39 context.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 6`: the L7
body's own events and binds admit, a leg of any nested level stays denied,
and everything deeper (septuply-nested lists, legs' own branches, nested
bodies' own branches, slot fallbacks) keeps the precise E118 denial at its
own span. The frontend item-surface machine grows the matching
`SextuplyNestedBody` level in both frontends — one state per frontend, no
second code path can disagree with the admission.

### 4. Byte-stability holds

Every pre-existing gen module stays byte-identical through `lig fixtures
gen` (D-8): the hepta arm only exists for shapes that carry a For on the L6
body, `hexa_scope` is `None` outside the hepta context, and no committed
fixture carries the shape (the hepta fns are new, nothing else
regenerated).

## Consequences

- The two-leg `for-event-hepta` fixture (51 × 2 legs now) pins the
  generated shape: the hepta reconcile + apply + key trio, the hexa apply's
  replay commit, the attach per fresh inner-inner-inner-inner-inner-inner
  item, and the index-hepta fire fn; `lig fixtures verify` matches the
  committed canonical IR on both legs.
- The demo (`hepta_list_events_mount_and_dispatch_per_item_hepta`) and the
  `for_event_hepta` walkthrough pin the runtime story: hepta fan-out,
  stale no-ops at every level, the keyed L7 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_hepta` row (44 rows), all
  enforced in release (reference median 4052.4 µs, ceiling 22000 µs,
  ≈5.4× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁸ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical through
  `lig fixtures gen`.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
