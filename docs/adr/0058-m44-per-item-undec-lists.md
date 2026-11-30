# ADR-0058: M44 — per-item¹¹ lists (the undecuply-nested zone of the E118 discipline)

- Status: accepted (M44)
- Deciders: compiler team
- Date: 2026-11-30

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶),
M39's hepta lists (per-item⁷), M41's octo lists (per-item⁸), M42's nono
lists (per-item⁹) and M43's dec lists (per-item¹⁰): a For on the L10
(decuply-nested) body — per-item¹¹ — kept the fail-closed denial
everywhere. The M43 report carried it: "Per-item¹¹ lists (a list on the L10
body) keep the precise E118 denial — the next level keeps the
one-level-per-milestone recipe (carried, unchanged)". ADR-0057
§Consequences carried the same row, the codegen backstop denied the shape
precisely ("a list on the decuply-nested body (per-item¹¹) keeps the
fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 9`. Every mechanism the lift needs shipped with the M43
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M43 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L11 arm

The `emit_item_undec_list_arm` clones the M43 arm one level deeper: the L11
list mounts per dec item inside the dec replay, and the undec reconcile
addresses the DEC ITEM fragment's own list table (`ensure_list` resolves
the L11 For's branch anchor on the dec body's numbering; each dec item is
its own `Fragment`) — the per-item-undec state is the fragment-per-item
itself: one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one hepta index, one octo index, one nono
index, one dec index, one inner-inner-inner-inner-inner-inner-inner-inner-
inner-inner index, no parallel store, recursive teardown. The replay call
site is ONE commit in the dec apply, so the four replay contexts (keyed,
unkeyed, composed) cannot drift — the
M27/M28/M30/M36/M37/M38/M39/M41/M42/M43 single-mechanism discipline.

### 2. An eleventh expression scope

`ExprCtx` grows `dec_scope`/`clone_dec`: in the undec fns' context the L10
bindings render as `dec_item`/`dec_index` (the codebase's established name
for the tenth level), the eleven scopes resolving innermost first (item →
dec → nono → octo → hepta → hexa → penta → quad → cube → inner → outer).
`dec_scope` is `None` in every pre-M44 context, so no pre-existing
rendering moves (D-8) — and the M15→M43 innermost-first scope walk (one
row per level since the M37 refactor) gains the eleventh row, byte-identical
on every pre-existing context. The undec trio
(`apply_item_f{undec}`/`reconcile_item_f{undec}`/`key_of_f{undec}`) and the
undec fire fns join the free-fn set like the dec trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 10`; the L11
body's own events and scalar binds admit; legs of any nested level,
undecuply-nested lists, the nested bodies' own branches and slot fallbacks
keep the precise E118 denial at the event's own span. The frontend
item-surface machine grows the matching `UndecuplyNestedBody` level in
both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L12 boundary stays fail-closed

A list on the L11 body (per-item¹²) keeps the precise denial — the
boundary moves, it does not disappear; the state→per-item fan-out is
untouched.

## Trade-offs accepted

- One more hardcoded level over a depth-N parameterization: the plan's
  own prescription is "one level per mechanism milestone", the
  M30→M43 arms are the proven mechanism, and a level-descriptor refactor
  would touch every pre-M44 arm for zero behavior change. The undec arm
  reuses the dec arm's structure verbatim (validation order, commit
  folding, attach placement), so the next level — if ever wanted — has
  the same one-level recipe.
- `dec_item`/`dec_index` for the L10 bindings in undec context:
  "dec" is the codebase's established tenth-level vocabulary, and the
  undec fns need a name distinct from the L11's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the DEC apply (not a parallel call site): the dec
  replay's fan-out re-runs it per dec item per pass — the M43 commit
  discipline, one list deeper, one mechanism. The dec apply's own
  `item`/`index` params ARE the dec level's bindings, feeding the undec
  reconcile's `dec_item`/`dec_index` params.

## Consequences

- The two-leg `for-event-undec` fixture pins the
  generated shape: the undec reconcile + apply + key trio, the dec
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, and the
  index-undec fire fn; `lig fixtures verify` matches the committed canonical
  IR on both legs.
- The demo (`undec_list_events_mount_and_dispatch_per_item_undec`) and the
  `for_event_undec` walkthrough pin the runtime story: undec fan-out, stale
  no-ops at every level, the keyed L11 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_undec` row (49 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item¹² list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
