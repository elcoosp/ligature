# ADR-0056: M42 — per-item⁹ lists (the nonuply-nested zone of the E118 discipline)

- Status: accepted (M42)
- Deciders: compiler team
- Date: 2026-11-29

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶),
M39's hepta lists (per-item⁷) and M41's octo lists (per-item⁸): a For on
the L8 (octuply-nested) body — per-item⁹ — kept the fail-closed denial
everywhere. The M41 report carried it: "Per-item⁹ lists (a list on the L8
body) keep the precise E118 denial — the next level keeps the
one-level-per-milestone recipe (carried, unchanged)". ADR-0055
§Consequences carried the same row, the codegen backstop denied the shape
precisely ("a list on the octuply-nested body (per-item⁹) keeps the
fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 7`. Every mechanism the lift needs shipped with the M41
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M41 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L9 arm

The `emit_item_nono_list_arm` clones the M41 arm one level deeper: the L9
list mounts per octo item inside the octo replay, and the nono reconcile
addresses the OCTO ITEM fragment's own list table (`ensure_list` resolves
the L9 For's branch anchor on the octo body's numbering; each octo item is
its own `Fragment`) — the per-item-nono state is the fragment-per-item
itself: one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one hepta index, one octo index, one
inner-inner-inner-inner-inner-inner-inner-inner index, no parallel store,
recursive teardown. The replay call site is ONE commit in the octo apply,
so the four replay contexts (keyed, unkeyed, composed) cannot drift — the
M27/M28/M30/M36/M37/M38/M39/M41 single-mechanism discipline.

### 2. A ninth expression scope

`ExprCtx` grows `octo_scope`/`clone_octo`: in the nono fns' context the
L8 bindings render as `octo_item`/`octo_index` (the codebase's
established name for the eighth level), the nine scopes resolving
innermost first (item → octo → hepta → hexa → penta → quad → cube → inner
→ outer). `octo_scope` is `None` in every pre-M42 context, so no
pre-existing rendering moves (D-8) — and the M15→M41 innermost-first
scope walk (one row per level since the M37 refactor) gains the ninth
row, byte-identical on every pre-existing context. The nono trio
(`apply_item_f{nono}`/`reconcile_item_f{nono}`/`key_of_f{nono}`) and the
nono fire fns join the free-fn set like the octo trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 8`; the L9
body's own events and scalar binds admit; legs of any nested level,
nonuply-nested lists, the nested bodies' own branches and slot fallbacks
keep the precise E118 denial at the event's own span. The frontend
item-surface machine grows the matching `OctuplyNestedBody` level in
both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L10 boundary stays fail-closed

A list on the L9 body (per-item¹⁰) keeps the precise denial — the
boundary moves, it does not disappear; the state→per-item fan-out is
untouched.

## Trade-offs accepted

- One more hardcoded level over a depth-N parameterization: the plan's
  own prescription is "one level per mechanism milestone", the
  M30→M41 arms are the proven mechanism, and a level-descriptor refactor
  would touch every pre-M42 arm for zero behavior change. The nono arm
  reuses the octo arm's structure verbatim (validation order, commit
  folding, attach placement), so the next level — if ever wanted — has
  the same one-level recipe.
- `octo_item`/`octo_index` for the L8 bindings in nono context:
  "octo" is the codebase's established eighth-level vocabulary, and the
  nono fns need a name distinct from the L9's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the OCTO apply (not a parallel call site): the octo
  replay's fan-out re-runs it per octo item per pass — the M41 commit
  discipline, one list deeper, one mechanism. The octo apply's own
  `item`/`index` params ARE the octo level's bindings, feeding the nono
  reconcile's `octo_item`/`octo_index` params.

## Consequences

- The two-leg `for-event-nono` fixture pins the
  generated shape: the nono reconcile + apply + key trio, the octo
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner-inner item, and the index-non
  fire fn; `lig fixtures verify` matches the committed canonical IR on
  both legs.
- The demo (`nono_list_events_mount_and_dispatch_per_item_nono`) and the
  `for_event_nono` walkthrough pin the runtime story: nono fan-out, stale
  no-ops at every level, the keyed L9 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_nono` row (47 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item¹⁰ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
