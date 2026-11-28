# ADR-0044: M30 — the per-item cube lists (doubly-nested list events)

- Status: accepted (M30)
- Deciders: compiler team
- Date: 2026-11-28

## Context

The first carried gap of the M29 report's "Remaining gaps / risks":
"Per-item³ lists (doubly-nested — the next level of the M28 mechanism)"
kept the fail-closed discipline since the E118 foundation (ADR-0042 §3:
"another list level" inside the nested body stays denied). The M28
mechanism shipped exactly one level — the inner reconcile addresses the
ITEM fragment's own list table, each item is its own `Fragment`, and the
fragment-per-item state carries one outer index and one inner index. What
the cube needs is the same mechanism one level deeper, and the runtime
already provides every primitive: a list entry is a `Fragment` whose own
`lists` vec holds nested tables (`ensure_list` resolves the slot off the
fragment's OWN branch-anchor table), and the recursive teardown disposes
mounted lists LIFO with their fragment. The admission walk keyed on
`nested_ok` (a single level flag); the flush-scope exclusion keys on "is
this fragment a For body" — depth-agnostic, already covering the L3
body's reactions.

## Decision

### 1. The L3 list mounts per inner item, inside the inner replay

`emit_item_nested_list_arm` grows the For arm: the cube reconcile is ONE
commit in the inner apply (`reconcile_item_f{body}(g, h, outer_item.clone(),
outer_index, item.clone(), index)` — the L2 item fragment is `g`), so the
three replay call sites (keyed, unkeyed, composed) cannot drift — the
M27/M28 single-mechanism discipline. The cube reconcile addresses the
INNER ITEM fragment's own list table (`let slot: usize = <literal>` binds
the L3 For's branch anchor on the inner body's numbering), runs the same
keyed/unkeyed plans as every other level (`plan_keyed`/Index diff), and
its replay loop re-applies the L3 binds per pass with ALL THREE items
substituted. No new schedule, no run arms, no build-time addressing: the
L3 body's reactions join the flush-scope exclusion (one reaction, N×M×K
live items — the M14 discipline cubed).

### 2. The per-item-cube state is the fragment-per-item itself

The L3 list's keys, items and anchors live on the inner item fragment's
`lists` vec — no parallel store on the component, no `Vec<Vec<Vec<…>>>`
bookkeeping. Teardown is recursive (`Fragment::teardown` walks list items
per fragment), so removing an outer item disposes its inner table AND the
inner items' L3 tables with it. The inner item fragment's L3 slot is
resolved by `branch_slot_of_dynamic` on the INNER body (the same numbering
the M28 arms share), and `collect_frag_infos` already collects the L3
For's branch-anchor path into the inner body's `BRANCH_ANCHORS` table —
zero runtime changes.

### 3. The L3 surface is the cube replay's reach

The L3 body's OWN scalar binds (text/class/attr/style-prop — bound to any
of the three items or indices; state-reading binds keep the M14
state→per-item fan-out boundary) and its OWN events admit; the binds
re-apply per replay pass through the cube apply, and the L3 events attach
ONCE at the cube insert arm (the record disposes with the span; a stale
triple stays inert). Anything structural inside the L3 body keeps the
fail-closed denial: a list on the L3 body is the per-item⁴ boundary ("the
boundary moves, it does not disappear"), branches, components, slots,
refs and html keep the M28 structural backstop. The L3 source must read
the inner item binding directly (`each={s}`; the backend lattice types
the item's element list), and L3 sources/keys never read state. The
expression substitution grows its third scope (`ExprCtx::inner_scope` —
`inner_item`/`inner_index` between the item and outer scopes); every
pre-existing context leaves it `None`, so the M28 rendering stays
byte-for-byte (D-8).

### 4. Dispatch rides the M15 fire fns, cubed

One index-TRIPLE-addressed fire fn per L3 event dynamic
(`fire_f{body}_d{di}(&mut self, h, outer_index, inner_index, index, ev)` —
the outer source re-evaluated through `self`, the inner source through the
live outer item, the L3 source through the live inner item, all three
items substituted into the handler body, the checked `CycleError` front; a
stale triple is a no-op). The mounts and the fire fns agree on the same
canonical fragment ids.

### 5. Admission walks the For chain two levels deep

The E118 walk replaces `nested_ok` with `nested_depth`: the chain's
admitted surface is `owner_direct && (in_leg || nested_depth <= 2)` — the
body (0), the M28 nested body (1), the M30 doubly-nested body (2) admit
their own events; depth ≥ 3 denies. The leg surface is unchanged
(`leg_direct = owner_direct && !in_leg && nested_depth == 0` — the TOP
body's direct legs admit, every nested body's legs stay denied), and a
For on a leg or fallback carries no chain surface of its own. The
composed content contract lifts the same surface on both frontends
(`ItemSurface::DoublyNestedBody` — the M18/M28 precedent: one milestone
moves own-tree and composed together).

## Consequences

- The two-leg `for-event-cube` fixture (42 × 2 legs now) pins the
  generated shape: the cube reconcile + apply + key trio, the inner
  apply's replay commit, the attach per fresh inner-inner item, and the
  index-triple fire fn; `lig fixtures verify` matches the committed
  canonical IR on both legs.
- The demo (`cube_list_events_mount_and_dispatch_per_item_cube`) and the
  `for_event_cube` walkthrough pin the runtime story: cube fan-out, triple
  dispatch with stale no-ops at every level, the keyed L3 move
  repositioning the SAME fragment, recursive teardown, fresh remount.
- The budget ledger grows the `codegen_for_event_cube` row (35 rows), all
  enforced in release.
- No runtime behavior changed for shapes the boundary still denies: the
  per-item⁴ list and the state→per-item fan-out keep their precise
  denials, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen`.
- Carried gaps unchanged: reactive content in branch-mount fills (the
  coordination's own next protocol), state-reading per-item
  conditions/binds/sources (the state→per-item fan-out),
  `lig-taffy-profile` parked, `cargo vet` deferred.
