# M50 milestone report — the item-slot receiver of the parent-state channel

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M49 report's carried bullet, the list-body half)

A `ref={local}` in a branch-mount fill of a use that IS a list body (the
M13 per-item instance store) crosses from fail-closed to delivered: the M49
report's remaining-gaps bullet named "The item-slot half of the protocol
(refs in a list-body use's branch-fill, a branch-in-item leg's, or a deeper
item subtree's) keeps the precise denial — the per-item parent-state
protocol stays unstarted", and the LIST-BODY half — the use whose instances
live in the parent's `Vec<Option<Child>>` store — is the half whose
receiver the existing machinery already spells (the M27 leg trackers are
the per-item parent-state precedent; the M29 fill callbacks already wire
per item).

- **The M13 store gains its ref contract, per use site.** The parent
  declares `ref_<name>_f<owner>_d<dyn>: Vec<Option<NodeId>>` — keyed per
  use site (the `legs_f{body}_d{di}` identity discipline) — and the
  reconcile's plan-op mirrors keep it in lockstep with the instance store:
  insert sizes the slot and pulls through the fresh instance's fill
  container (the build's branch mount already ran the registered callback),
  move repositions with the LIS-stable instance (zero rebuilds — the
  capture rides the instance's own fragment), remove drops the entry with
  the item. The pull reads through `branch_fill_read_expr_from` rooted at
  `inst.frag` — the same branch-slot path and fill-slot steps as the direct
  and branch-leg paths, so capture and pull can never disagree.
- **The replay re-pull is the per-item delivery moment.** The reconcile's
  replay loop re-pulls after the children fn flushed the child; a
  child-driven branch cycle's fresh capture lands on the next reconcile
  (zero structural ops suffice — the pull is a read of the mirror). The
  ADR-0062 staleness discipline carries over per item and is pinned both
  ways by the demo.
- **The composed reconcile rides the same receiver.** A list on a mounted
  branch or slot content (M8) reconciles through the associated fn — the
  per-item ref fields ride the call as `&mut Vec` params (the M13 store /
  M27 leg-tracker plumbing) and the replay re-pulls through the same
  params. The M48-era composed shape (`ref_on_a_per_item_use_branch_fill_
  stays_denied`) flips with the boundary.
- **The pre-collect splits the per-item family, and the split is the
  boundary.** The item-slot receiver covers owners that ARE a For body
  whose host fragment sits outside every For subtree; a nested list's body
  (its host is another For's body — the reconcile rides the item replay
  with no component store to mirror) and a branch-in-item leg (whose
  component uses the frontends deny outright) keep ONE precise denial of
  their own. One mechanism per milestone (the M27→M28→M30 recipe).
- **No runtime change, no frontend change.** `Fragment::capture_ref` /
  `captured_ref` (ADR-0062) carry the mirror unchanged; `ref={mark}` /
  `ref="mark"` lower everywhere already; the boundary lived in the codegen
  alone.

## Design decisions (ADR-0064)

- One `Vec` per use site, not one per ref name: the store mirrors the use's
  M13 instance store (`self.<field>`), so two list-body uses pulling the
  same local keep distinct stores; the direct path's shared-field
  discipline (ADR-0062) stays untouched for the single-instance shapes.
- The pull rides the reconcile's own mirrors instead of a new reaction: the
  plan ops are the moments the instances change, and the replay is the
  delivery moment — no schedule growth, no new reaction kind, the M27
  leg-tracker discipline.
- `Option<NodeId>` per slot over the `NodeId(u32::MAX)` sentinel: the Vec
  is per-item runtime state whose length changes with the list (the
  `None`-until-pulled slot reads like the `Option<Child>` store it mirrors);
  the single-instance fields keep the sentinel contract.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 65 green (63 at
  M49) — the new `item_slot_use_branch_fill_ref_compiles_and_pulls_per_
  item` and `composed_item_slot_use_branch_fill_ref_compiles` pin the
  plan's acceptance (quoting the M49 report's carried line): the fill
  compiles, the callback records the mounted hole per item, the parent
  declares the per-item ref field (the M13 store's ref contract), the
  insert arm's pull guards on the fresh instance, and the composed
  reconcile takes the ref fields as `&mut` params. The M48-era boundary pin
  flipped with the boundary (`ref_on_a_deeper_item_subtree_fill_stays_
  denied` — the nested item subtree now pins the redrawn per-item denial;
  the branch-in-item leg's component uses stay denied at the frontends, so
  the codegen backstop's message names both shapes).
- Fixture: `item-fill-ref` (both frontend legs, 62 × 2 legs now) — the
  ref-lift shape with the `Panel` use on a keyed For body, a static text
  AND `ref={mark}`/`ref="mark"` in the fill; `lig fixtures verify` matches
  the committed canonical IR on both legs, and every pre-existing committed
  contract regenerated byte-identical through `lig fixtures gen` + `lig
  fixtures parity-gen` (D-8) — the fixture is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 49 tests (48 at M49) —
  the new `item_fill_ref_pulls_per_item_through_the_reconcile` drives the
  whole lifecycle on the mock host: insert pulls per item at build, the
  keyed move repositions the entries with the instances (zero rebuilds),
  remove + insert keep the store in lockstep, the child-driven cycle leaves
  the item's field stale until the next reconcile's replay re-pull lands
  the fresh node (asserted both ways, with the re-pull proven a pure read).
- Examples: `cargo run -p compile-clean --example item_fill_ref` — the
  mount → keyed move → remove + insert → child-driven cycle walk printed
  step by step (the pull rides the reconcile's mirrors and the replay's
  re-pull). The long-promised M29 walkthrough (`branch_fill_child`) ships
  alongside — the README, the M29 report and ADR-0043 named it, but the
  file was never committed (the docs-drift fix of this milestone).
- Bench: `codegen/item-fill-ref` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 54 (55
  rows now; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- The deeper per-item shapes keep the precise denial (the branch-in-item
  leg's receiver and the nested item subtree's — one mechanism per
  milestone; the frontends already deny the branch-in-item leg's component
  uses).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial
  — the boundary stays fail-closed (carried, unchanged; no further level
  is scheduled).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- Found at HEAD during the milestone's drift review, carried unchanged
  (pre-existing, not this milestone's mechanism): `lig build` on the
  committed `branch-leg-fill-ref` fixture fails the chained map's own
  anchor check — the module link table keys per-component template ids
  (`DYNAMIC_BASE + tid`) and two components' `TPL_T1` statics collide on
  one ordinal, so the second component's template link anchors against the
  first's offset (`IR ordinal 10001 … does not point at its own marker`).
  No CI gate runs `lig build` over the fixtures, so the committed gates
  stay green; the fix is a module-global template ordinal (a codegen +
  sourcemap change of its own — reported, not folded into this mechanism).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
