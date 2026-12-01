# ADR-0069: M55 — the branch-in-item slot outlet

- Status: accepted (M55)
- Deciders: compiler team
- Date: 2026-12-01

## Context

M14 delivered per-item slot assembly for an outlet DIRECTLY on a For body
fragment (`emit_item_slot_arm` mounts the outlet's own fallback into every
live item's outlet hole through the per-item replay, `mount_slot` idempotent,
the fallback's item-bound scalar binds re-applied per pass). The M14 report
redrew the boundary honestly: "Outlets inside list-item BRANCHES stay denied
(the sticky `in_for` discipline, both legs, one precise reason — per-item ×
per-mount composition is the follow-up)." Every milestone report since
carried the same line (M52/M53/M54's "Remaining gaps / risks" first bullet:
"Branch-in-item slot composition keeps the sticky `LIG-E001` denial — the
slot-outlet follow-up is its own mechanism"). M55 is that follow-up — the
oldest named follow-up in the tree, carried since M13.

The denial lived in two places. The frontends' `own_tree_contract` walk
emitted `LIG-E001` for a `Slot` dynamic under `(in_for, item_branch)` — a
slot outlet inside a list-item branch. The codegen's `emit_item_branch_arm`
listed `DynamicKind::Slot` among the structural dynamics it rejects with
`CodegenError::Unsupported("structural dynamics inside item-branch legs …")`,
so even a lowered outlet never reached the per-item × per-mount assembly.
The content list body's branch-in-item outlet is a separate boundary (M18's
"an outlet inside a BRANCH hanging on a content list body" denial), carried
unchanged — M55 lifts the OWN-tree shape only.

## Decision

### 1. The frontend lift (own-tree only)

The `own_tree_contract` walk's `(Slot, in_for, item_branch)` arm is removed
entirely — an outlet inside a list-item branch of a component's OWN template
lowers onto the leg fragment with its own fallback, ready for the per-item ×
per-mount assembly. With the last own-tree denial gone, `own_tree_contract`
itself is removed (the M52 precedent dropped the Component arm; M55 drops
the Slot arm — no own-tree denial remains). The content list body's
branch-in-item outlet stays denied: the `content_contract` walk's Slot arm
is tightened to fire on `ItemSurface::Leg` (a content list body's branch
leg), so a `<Slot>` inside a fill-carried For's branch leg keeps its precise
`LIG-E001` reason. Both legs mirror the lift verbatim.

### 2. The codegen arm (per-item × per-mount slot assembly on the leg)

`emit_item_branch_arm` handles `DynamicKind::Slot { fallback, .. }` on the
leg fragment. The fallback's surface is exactly M14's — scalar binds
(Text/Class/Attr/StyleProp) reading the item/index only; events, refs,
structural content, and state reads keep the codegen backstop (the precise
reasons fire before any expression generation). The outlet's fallback
mounts onto the leg's branch fragment per item × per mount:

- **The flip builds the leg, then mounts the fallback onto it.** The
  transition's `mount_branch` already mounts the leg fragment at the body's
  branch anchor; a new `branch_slot_build_f{leg}_d{ldi}` helper (module-level,
  mirroring the M52 `branch_use_build` trio) calls
  `f.branch_mut(#slot).mount_slot(h, #ldi, SlotOrigin::Fallback, …)` then
  applies the fallback's item-bound binds through `slot_fallback_mut`.
  `mount_slot` is idempotent, so a re-flip onto the same leg skips the
  remount. The helper takes `(f, h, item, index)` — the initial binds
  substitute the item/index, same as the per-item replay.
- **The per-replay re-application rides the leg's binds block.** A
  `branch_slot_replay_f{leg}_d{ldi}` helper re-applies the fallback's
  item-bound binds every pass through `b.slot_fallback_mut(#ldi)`, called
  from the transition's per-leg `binds` block (where `b = f.branch_mut(#slot)`
  is already in scope). The helper emits only when the fallback carries
  binds (a static-only fallback mounts once and never re-applies), so no
  unused-param scaffolding leaks into the generated code.
- **The cyclomatic budget stays untouched.** Both helpers are module-level
  fns called unconditionally inside the transition guards — the shared
  `apply_item_f{body}`'s branch count does not grow (the §9.3 budget, the
  same discipline the M52 trio introduced).
- **No new dispose site.** The branch unmount's `unmount_branch` calls
  `branch.frag.teardown(h)`, and `teardown` already recurses into slots
  (LIFO) — the mounted fallback tears down with the leg. No dispose helper,
  no `takes` entry.

### 3. The reaction filter (schedule-inert fallback)

The fallback fragment's reactions must leave the general `run()` arms (one
reaction, N live items × M mounts — the flush scope has no item addressing),
exactly as M14 filtered the direct-body outlet's fallback. The
`for_body_slot_fallbacks` reaction-exclusion set is extended to also collect
the slot fallbacks of the DIRECT If legs of For bodies (the
`for_body_item_legs` set M27 introduced), so a leg outlet's fallback bind
reaction stays schedule-inert and rides the per-item replay alone.

## Consequences

- The own-tree `LIG-E001` slot-in-branch denial is gone; the
  `own_tree_contract` function is removed (no own-tree denial remains).
- The content list body's branch-in-item outlet keeps its precise denial
  (the `content_contract` Leg-surface arm) — a separate follow-up.
- The `branch_slot_{build,replay}` helpers join the M52
  `branch_use_{build,dispose,replay}` trio as the per-item × per-mount
  assembly surface for leg dynamics; the shared `apply_item_f` is unchanged
  in shape (the helpers keep its cyclomatic budget untouched).
- The runtime is unchanged — `mount_slot`/`slot_fallback_mut`/`teardown` are
  pre-existing machinery; the leg outlet rides them through the branch
  fragment accessor.
- Reactive/item-bound fill content on leg uses, the cube-deeper item
  subtree's receiver, and the branch-unmount drain of the leg ref store
  stay carried (unchanged — one mechanism per milestone).
