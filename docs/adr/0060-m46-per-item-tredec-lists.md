# ADR-0060: M46 — per-item¹³ lists (the tredecuply-nested zone of the E118 discipline)

- Status: accepted (M46)
- Deciders: compiler team
- Date: 2026-11-30

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶),
M39's hepta lists (per-item⁷), M41's octo lists (per-item⁸), M42's nono
lists (per-item⁹), M43's dec lists (per-item¹⁰), M44's undec lists (per-item¹¹) and M45's
dodec lists (per-item¹²): a For on the L12 (dodecuply-nested) body —
per-item¹³ — kept the fail-closed denial everywhere. The M45 report carried it: "Per-item¹³
lists (a list on the L12 body) keep the precise E118 denial — the next
level keeps the one-level-per-milestone recipe (carried, unchanged)".
ADR-0059 §Consequences carried the same row, the codegen backstop denied
the shape precisely ("a list on the dodecuply-nested body (per-item¹³)
keeps the fail-closed discipline"), and the admission walker kept the
chain at `nested_depth <= 11`. Every mechanism the lift needs shipped
with the M45 arm: the E118 walk's `nested_depth` chain, the per-item
replay's list-table addressing, the index-addressed fire fns, and the
M15 attach discipline — the arm is the M45 mechanism one level deeper,
which is exactly what the plan's "one level per mechanism milestone"
prescription names.

## Decision

### 1. One level per mechanism milestone — the L13 arm

The `emit_item_tredec_list_arm` clones the M45 arm one level deeper: the L13
list mounts per dodec item inside the dodec replay, and the tredec reconcile
addresses the DODEC ITEM fragment's own list table (`ensure_list` resolves
the L13 For's branch anchor on the dodec body's numbering; each dodec item
is its own `Fragment`) — the per-item-tredec state is the fragment-per-item
itself: one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one hepta index, one octo index, one nono
index, one dec index, one undec index, one dodec index, one inner-inner-
inner-inner-inner-inner-inner-inner-inner-inner-inner-inner index, no
parallel store, recursive teardown. The replay call site is ONE commit in the undec apply, so the
four replay contexts (keyed, unkeyed, composed) cannot drift — the
M27/M28/M30/M36/M37/M38/M39/M41/M42/M43/M44/M45 single-mechanism discipline.

### 2. A thirteenth expression scope

`ExprCtx` grows `tredec_scope`/`clone_tredec`: in the tredec fns' context
the L12 bindings render as `dodec_item`/`dodec_index` (the codebase's
established name for the twelfth level), the thirteen scopes resolving
innermost first (item → dodec → undec → dec → nono → octo → hepta → hexa →
penta → quad → cube → inner → outer). `tredec_scope` is `None` in every
pre-M46 context, so no pre-existing rendering moves (D-8) — and the
M15→M45 innermost-first scope walk (one row per level since the M37
refactor) gains the thirteenth row, byte-identical on every pre-existing
context. The tredec trio
(`apply_item_f{tredec}`/`reconcile_item_f{tredec}`/`key_of_f{tredec}`)
and the tredec fire fns join the free-fn set like the dodec trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 12`; the L13
body's own events and scalar binds admit; legs of any nested level,
tredecuply-nested lists, the nested bodies' own branches and slot
fallbacks keep the precise E118 denial at the event's own span. The
frontend item-surface machine grows the matching `TredecuplyNestedBody`
level in both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L14 boundary stays fail-closed

A list on the L13 body (per-item¹⁴) keeps the precise denial — the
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
- `dodec_item`/`dodec_index` for the L12 bindings in tredec context:
  "dodec" is the codebase's established twelfth-level vocabulary, and the
  tredec fns need a name distinct from the L13's own `item`/`index`
  without renaming any pre-existing param (D-8).
- The commit rides the DODEC apply (not a parallel call site): the dodec
  replay's fan-out re-runs it per dodec item per pass — the M45 commit
  discipline, one list deeper, one mechanism. The dodec apply's own
  `item`/`index` params ARE the dodec level's bindings, feeding the
  tredec reconcile's `dodec_item`/`dodec_index` params.

## Consequences

- The two-leg `for-event-tredec` fixture pins the
  generated shape: the tredec reconcile + apply + key trio, the dodec
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
  item, and the index-tredec fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`tredec_list_events_mount_and_dispatch_per_item_tredec`) and
  the `for_event_tredec` walkthrough pin the runtime story: tredec
  fan-out, stale no-ops at every level, the keyed L13 move repositioning
  the SAME fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_tredec` row (51 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item¹⁴ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
