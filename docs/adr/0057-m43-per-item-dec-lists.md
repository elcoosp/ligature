# ADR-0057: M43 — per-item¹⁰ lists (the decuply-nested zone of the E118 discipline)

- Status: accepted (M43)
- Deciders: compiler team
- Date: 2026-11-30

## Context

The depth lineage's next level, after M27's branch-in-item legs, M28's
nested lists (per-item²), M30's cube lists (per-item³), M36's quad lists
(per-item⁴), M37's penta lists (per-item⁵), M38's hexa lists (per-item⁶),
M39's hepta lists (per-item⁷), M41's octo lists (per-item⁸) and M42's nono
lists (per-item⁹): a For on the L9 (nonuply-nested) body — per-item¹⁰ —
kept the fail-closed denial everywhere. The M42 report carried it: "Per-item¹⁰
lists (a list on the L9 body) keep the precise E118 denial — the next level
keeps the one-level-per-milestone recipe (carried, unchanged)". ADR-0056
§Consequences carried the same row, the codegen backstop denied the shape
precisely ("a list on the nonuply-nested body (per-item¹⁰) keeps the
fail-closed discipline"), and the admission walker kept the chain at
`nested_depth <= 8`. Every mechanism the lift needs shipped with the M42
arm: the E118 walk's `nested_depth` chain, the per-item replay's
list-table addressing, the index-addressed fire fns, and the M15 attach
discipline — the arm is the M42 mechanism one level deeper, which is
exactly what the plan's "one level per mechanism milestone" prescription
names.

## Decision

### 1. One level per mechanism milestone — the L10 arm

The `emit_item_dec_list_arm` clones the M42 arm one level deeper: the L10
list mounts per nono item inside the nono replay, and the dec reconcile
addresses the NONO ITEM fragment's own list table (`ensure_list` resolves
the L10 For's branch anchor on the nono body's numbering; each nono item is
its own `Fragment`) — the per-item-dec state is the fragment-per-item
itself: one outer index, one inner index, one cube index, one quad index,
one penta index, one hexa index, one hepta index, one octo index, one nono
index, one inner-inner-inner-inner-inner-inner-inner-inner-inner index, no
parallel store, recursive teardown. The replay call site is ONE commit in
the nono apply, so the four replay contexts (keyed, unkeyed, composed)
cannot drift — the M27/M28/M30/M36/M37/M38/M39/M41/M42 single-mechanism
discipline.

### 2. A tenth expression scope

`ExprCtx` grows `nono_scope`/`clone_nono`: in the dec fns' context the
L9 bindings render as `nono_item`/`nono_index` (the codebase's
established name for the ninth level), the ten scopes resolving
innermost first (item → nono → octo → hepta → hexa → penta → quad → cube
→ inner → outer). `nono_scope` is `None` in every pre-M43 context, so no
pre-existing rendering moves (D-8) — and the M15→M42 innermost-first
scope walk (one row per level since the M37 refactor) gains the tenth
row, byte-identical on every pre-existing context. The dec trio
(`apply_item_f{dec}`/`reconcile_item_f{dec}`/`key_of_f{dec}`) and the
dec fire fns join the free-fn set like the nono trio did.

### 3. The admission predicate grows in place

`walk_item_body_events` admits the chain to `nested_depth <= 9`; the L10
body's own events and scalar binds admit; legs of any nested level,
decuply-nested lists, the nested bodies' own branches and slot fallbacks
keep the precise E118 denial at the event's own span. The frontend
item-surface machine grows the matching `DecuplyNestedBody` level in
both frontends — one state per frontend, no second code path can disagree
with the admission.

### 4. The L11 boundary stays fail-closed

A list on the L10 body (per-item¹¹) keeps the precise denial — the
boundary moves, it does not disappear; the state→per-item fan-out is
untouched.

## Trade-offs accepted

- One more hardcoded level over a depth-N parameterization: the plan's
  own prescription is "one level per mechanism milestone", the
  M30→M42 arms are the proven mechanism, and a level-descriptor refactor
  would touch every pre-M43 arm for zero behavior change. The dec arm
  reuses the nono arm's structure verbatim (validation order, commit
  folding, attach placement), so the next level — if ever wanted — has
  the same one-level recipe.
- `nono_item`/`nono_index` for the L9 bindings in dec context:
  "nono" is the codebase's established ninth-level vocabulary, and the
  dec fns need a name distinct from the L10's own `item`/`index` without
  renaming any pre-existing param (D-8).
- The commit rides the NONO apply (not a parallel call site): the nono
  replay's fan-out re-runs it per nono item per pass — the M42 commit
  discipline, one list deeper, one mechanism. The nono apply's own
  `item`/`index` params ARE the nono level's bindings, feeding the dec
  reconcile's `nono_item`/`nono_index` params.

## Consequences

- The two-leg `for-event-dec` fixture pins the
  generated shape: the dec reconcile + apply + key trio, the nono
  apply's replay commit, the attach per fresh
  inner-inner-inner-inner-inner-inner-inner-inner-inner item, and the
  index-dec fire fn; `lig fixtures verify` matches the committed canonical
  IR on both legs.
- The demo (`dec_list_events_mount_and_dispatch_per_item_dec`) and the
  `for_event_dec` walkthrough pin the runtime story: dec fan-out, stale
  no-ops at every level, the keyed L10 move repositioning the SAME
  fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_dec` row (48 rows), all
  enforced in release (reference median and ceiling recorded in
  budgets.toml, ≥5× headroom).
- No runtime behavior changed for shapes the boundary still denies: the
  per-item¹¹ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: refs and html in branch-mount fills (their
  protocols stay real designs, unstarted), state-reading per-item
  conditions/binds and sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
