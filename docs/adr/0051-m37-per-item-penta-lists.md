# ADR-0051: M37 — per-item⁵ lists (the quintuply-nested zone of the E118 discipline)

- Status: accepted (M37)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³) and M36's quad
lists (per-item⁴): a For on the L4 (quadruply-nested) body — per-item⁵ —
kept the fail-closed denial everywhere. The M36 report carried it:
"Per-item⁵ lists (a list on the L4 body) keep the precise E118 denial —
the next level keeps the one-level-per-milestone recipe (carried,
unchanged)". ADR-0050 §Consequences carried the same row, the codegen
backstop denied the shape precisely ("a list on the quadruply-nested body
(per-item⁵) keeps the fail-closed discipline"), and the admission walker
kept the chain at `nested_depth <= 3`. Every mechanism the lift needs
shipped with the M36 arm: the E118 walk's `nested_depth` chain, the
per-item replay's list-table addressing, the index-addressed fire fns, and
the M15 attach discipline — the arm is the M36 mechanism one level deeper,
which is exactly what the plan's "one level per mechanism milestone"
prescription names.

## Decision

### 1. One level per mechanism milestone — the L5 arm

The `emit_item_penta_list_arm` clones the M36 arm one level deeper: the L5
list mounts per QUAD item inside the quad replay, and the penta reconcile
addresses the QUAD ITEM fragment's own list table (`ensure_list` resolves
the L5 For's branch anchor on the quad body's numbering; each quad item is
its own `Fragment`). The per-item-penta state is the fragment-per-item
itself — one outer index, one inner index, one cube index, one quad index,
one inner-inner-inner-inner index, no parallel store, and the recursive
teardown disposes the L5 table with the quad item. The replay call site is
ONE commit in the quad apply (`apply_item_f{quad_body}`), so the replay
contexts (keyed, unkeyed, composed) cannot drift — the
M27/M28/M30/M36 single-mechanism discipline.

### 2. A fifth expression scope, named for the level it encloses

`ExprCtx` grows `quad_scope`/`clone_quad`: in the penta fns' context the
L4 item/index bindings render as `quad_item`/`quad_index` — "quad" is the
codebase's established name for the fourth list level (the M36 arm, its
expr helpers and its fns all say quad). The five scopes resolve innermost
first (item → quad → cube → inner → outer); `quad_scope` is `None` in
every pre-M37 context, so no pre-existing rendering moves (D-8). The
penta trio (`apply_item_f{penta}` with twelve params,
`reconcile_item_f{penta}` addressing the quad item's table,
`key_of_f{penta}`) and the index-QUINT fire fns (`fire_f{penta}_d{n}`:
outer, inner, cube, quad, inner-inner-inner-inner) complete the level. The
M15→M36 scope resolution — four nested match levels with the enclosing
levels repeated inside each arm — becomes one innermost-first scope walk
(the substitution contract is one row per level), byte-identical on every
pre-M37 context.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 4`: the L5
body's own events and binds admit, a leg of any nested level stays denied,
and everything deeper (quintuply-nested lists, legs' own branches, nested
bodies' own branches, slot fallbacks) keeps the precise E118 denial at its
own span. The frontend item-surface machine grows the matching
`QuadruplyNestedBody` level in both frontends — one state per frontend, no
second code path can disagree with the admission.

### 4. Byte-stability holds

Every pre-existing gen module stays byte-identical through `lig fixtures
gen` (D-8): the penta arm only exists for shapes that carry a For on the
L4 body, `quad_scope` is `None` outside the penta context, and no committed
fixture carries the shape (the penta fns are new, nothing else
regenerated).

## Consequences

- The two-leg `for-event-penta` fixture (49 × 2 legs now) pins the
  generated shape: the penta reconcile + apply + key trio, the quad apply's
  replay commit, the attach per fresh inner-inner-inner-inner item, and the
  index-quint fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`penta_list_events_mount_and_dispatch_per_item_penta`) and the
  `for_event_penta` walkthrough pin the runtime story: penta fan-out, stale
  no-ops at every level, the keyed L5 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_penta` row (42 rows), all
  enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁶ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical through
  `lig fixtures gen`.
- Carried gaps unchanged: events/refs in branch-mount fills (the record
  channel stays a real design, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
