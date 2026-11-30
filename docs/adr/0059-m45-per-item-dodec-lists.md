# ADR-0059: M45 — per-item¹² lists (the dodecuply-nested zone of the E118 discipline)

- Status: accepted (M45)
- Deciders: compiler team
- Date: 2026-11-30

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶),
M39's hepta lists (per-item⁷), M41's octo lists (per-item⁸), M42's nono
lists (per-item⁹), M43's dec lists (per-item¹⁰) and M44's undec lists
(per-item¹¹): a For on the L11 (undecuply-nested) body — per-item¹² —
kept the fail-closed denial everywhere. The M44 report carried it: "Per-item¹²
lists (a list on the L11 body) keep the precise E118 denial — the next level
keeps the one-level-per-milestone recipe (carried, unchanged)". ADR-0058
§Consequences carried the same row, the codegen backstop denied the shape
precisely ("a list on the undecuply-nested body (per-item¹²) keeps the
fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 10`. Every mechanism the lift needs shipped with the M44
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M44 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L12 arm

The `emit_item_dodec_list_arm` clones the M44 arm one level deeper: the L12
list mounts per undec item inside the undec replay, and the dodec reconcile
addresses the UNDEC ITEM fragment's own list table (`ensure_list` resolves
the L12 For's branch anchor on the undec body's numbering; each undec item is
its own `Fragment`) — the per-item-dodec state is the fragment-per-item
itself: one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one hepta index, one octo index, one nono
index, one dec index, one undec index, one inner-inner-inner-inner-inner-
inner-inner-inner-inner-inner-inner index, no parallel store, recursive
teardown. The replay call site is ONE commit in the undec apply, so the
four replay contexts (keyed, unkeyed, composed) cannot drift — the
M27/M28/M30/M36/M37/M38/M39/M41/M42/M43/M44 single-mechanism discipline.

### 2. A twelfth expression scope

`ExprCtx` grows `undec_scope`/`clone_undec`: in the dodec fns' context the
L11 bindings render as `undec_item`/`undec_index` (the codebase's
established name for the eleventh level), the twelve scopes resolving
innermost first (item → undec → dec → nono → octo → hepta → hexa → penta →
quad → cube → inner → outer). `undec_scope` is `None` in every pre-M45
context, so no pre-existing rendering moves (D-8) — and the M15→M44
innermost-first scope walk (one row per level since the M37 refactor) gains
the twelfth row, byte-identical on every pre-existing context. The dodec
trio (`apply_item_f{dodec}`/`reconcile_item_f{dodec}`/`key_of_f{dodec}`)
and the dodec fire fns join the free-fn set like the undec trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 11`; the L12
body's own events and scalar binds admit; legs of any nested level,
dodecuply-nested lists, the nested bodies' own branches and slot fallbacks
keep the precise E118 denial at the event's own span. The frontend
item-surface machine grows the matching `DodecuplyNestedBody` level in
both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L13 boundary stays fail-closed

A list on the L12 body (per-item¹³) keeps the precise denial — the
boundary moves, it does not disappear; the state→per-item fan-out is
untouched.

## Trade-offs accepted

- One more hardcoded level over a depth-N parameterization: the plan's
  own prescription is "one level per mechanism milestone", the
  M30→M44 arms are the proven mechanism, and a level-descriptor refactor
  would touch every pre-M45 arm for zero behavior change. The dodec arm
  reuses the undec arm's structure verbatim (validation order, commit
  folding, attach placement), so the next level — if ever wanted — has
  the same one-level recipe.
- `undec_item`/`undec_index` for the L11 bindings in dodec context:
  "undec" is the codebase's established eleventh-level vocabulary, and the
  dodec fns need a name distinct from the L12's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the UNDEC apply (not a parallel call site): the undec
  replay's fan-out re-runs it per undec item per pass — the M44 commit
  discipline, one list deeper, one mechanism. The undec apply's own
  `item`/`index` params ARE the undec level's bindings, feeding the dodec
  reconcile's `undec_item`/`undec_index` params.

## Consequences

- The two-leg `for-event-dodec` fixture pins the
  generated shape: the dodec reconcile + apply + key trio, the undec
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item,
  and the index-dodec fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`dodec_list_events_mount_and_dispatch_per_item_dodec`) and the
  `for_event_dodec` walkthrough pin the runtime story: dodec fan-out,
  stale no-ops at every level, the keyed L12 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_dodec` row (50 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item¹³ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
