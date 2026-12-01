# M53 milestone report — the branch-in-item leg's fill-ref receiver

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M52 report's carried bullet, the receiver half)

A `ref={local}` in the branch-mount fill of a component use on a DIRECT If
leg of a For body crosses from fail-closed to delivered: the M52 report's
remaining-gaps bullet named "The branch-in-item leg's fill-ref receiver keeps
the precise denial — the M52 lift admits the uses, the per-item × per-mount
store does not deliver fill refs yet (the receiver is the next mechanism)",
and ADR-0066 §4 named the same line ("a fill ref on a leg use keeps the
receiver denial … the receiver is the next mechanism"). M53 is that
receiver — the oldest named follow-up after the M52 frontend lift, and the
last parent-state channel receiver the direct item-branch surface names.

- **The per-item × per-mount ref store mirrors the M52 instance store.** A
  use on a DIRECT If leg of a For body whose branch-fill carries a `ref`
  declares `ref_{name}_f{leg}_d{di}: Vec<Option<NodeId>>` (the M13 element
  shape, one slot per item — the leg mounts at most once per item; keyed per
  use site by the `legs_f{body}_d{di}` discipline, the same field-naming the
  M52 instance store and the M50 item-slot receiver follow). The keyed plan
  mirrors it WITHOUT pulling: insert slots `None` (the instance mounts only
  when the item's flip is on), remove drops the entry with the item, move
  repositions it (the capture rides the instance's own fragment, M13-stable
  moves reposition the same instance, zero rebuilds).
- **The flip pulls at the build moment; the replay re-pulls per pass.** The
  pull is the flip's moment, not the reconcile's: the instance builds at the
  `branch_use_build_f{leg}_d{di}` helper (the M52 per-use trio), not at the
  reconcile insert. So the reconcile inserts `None`, and the build helper —
  after the child built + attached + stored — resolves the recorded capture
  through the child's fill container (`inst.frag → branch(path) →
  slot_fill(outlet) → captured_ref(slot)`) and lands the node in the per-item
  ref slot. The `branch_use_replay_f{leg}_d{di}` helper re-pulls per replay
  pass (the ADR-0062 staleness discipline, per item × per mount: a
  child-driven branch cycle re-records the capture on the fresh skeleton, and
  the re-pull lands the fresh node after the children fn flush).
- **The capture rides the existing fill callback unchanged.** The fill
  callback (`Fragment::capture_ref` on the mounted fill, ADR-0062) records the
  ref-mark hole's node on the child's fragment — the same machinery M48–M51
  spelled; M53 adds only the parent-side pull + store + mirror. The leg
  surface widens by exactly the receiver's reach: a leg-use fill whose only
  non-static dynamics are `ref` captures admits (`subtree_admits_ref_fill`),
  atop the M52 static-only surface; reactive binds (text/attr/class/style/
  event/html) stay denied (the state→per-item fan-out).
- **No runtime change, no frontend change.** `Fragment::capture_ref` /
  `captured_ref` carry the mirror unchanged; the `branch_use_{build,dispose,
  replay}` helpers ride the existing `mount_branch` / `unmount_branch` /
  `teardown` seam; the boundary lived in the codegen alone.

## Design decisions (ADR-0067)

- One `Vec<Option<NodeId>>` per leg use site (not one per ref name): the
  store mirrors the use's per-item identity — the M13 element shape keyed per
  `(owner, dynamic)`, the same discipline the M52 instance store and the M50
  item-slot receiver follow.
- The pull is the flip's moment, not the reconcile's: the instance builds at
  the `branch_use_build` helper (per item × per mount), so the reconcile
  inserts `None` and the helper pulls after the build stored the instance
  (reading `field[ix].as_ref()`, the M50 insert-arm pattern lifted into the
  flip). The replay's re-pull rides the same mounted guard.
- The leg-surface admission widens by exactly the ref receiver's reach
  (`subtree_is_static || subtree_admits_ref_fill`): a `ref`-only fill atop
  otherwise static content admits; reactive binds stay denied. The lift moves
  the boundary; it does not disappear.
- A no-prop leg use still owns its `branch_use_replay` helper (the re-pull
  rides the same mounted guard): `emit_item_children_fn` returns `None` for a
  no-prop use, so the arm emits an empty children fn — the props re-apply is
  a no-op, the fill-ref re-pull is the helper's only effect.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 73 green (71 at M52)
  — the new `item_branch_use_branch_fill_ref_compiles_and_pulls_per_item_per_
  mount` (the acceptance, quoting ADR-0066 §4: "a fill ref on a leg use keeps
  the receiver denial … the receiver is the next mechanism") pins the
  per-item × per-mount ref store, the keyed plan's no-pull mirrors (insert
  `None`, remove, move), the flip helpers, the fill callback's `capture_ref`,
  and the apply's pull writing `ref_field[ix] = Some(n)`. The deeper-subtree
  boundary pin redrawn
  (`ref_on_a_deeper_item_subtree_fill_stays_denied` — the message now names
  only the cube-deeper shape that remains, since the branch-in-item leg
  admits).
- Fixture: `item-branch-fill-ref` (both frontend legs, 65 × 2 legs now) — a
  `ref="mark"`/`ref={mark}` in the `#body` fill of the then leg's `Panel`
  use on a keyed `v-for`/`For` body (the else leg's `Badge` carries no fill
  ref); `lig fixtures verify` matches the committed canonical IR on both
  legs, and every pre-existing committed contract regenerated byte-identical
  through `lig fixtures gen` + `lig fixtures parity-gen` (D-8) — the fixture
  is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 52 tests (51 at M52) —
  the new `item_branch_fill_ref_pulls_per_item_per_mount_through_the_flip`
  drives the whole lifecycle on the mock host: build pulls per item × per
  mount (alpha's then leg's Panel captures its body-fill node into
  `ref_mark_f3_d0[0]`; b's else-leg flip leaves `ref_mark_f3_d0[1] = None`),
  the keyed move repositions the entry with the instance (zero rebuilds, the
  node rides along), and remove + insert drop the outgoing entry and pull the
  fresh item's own capture.
- Example: `cargo run -p compile-clean --example item_branch_fill_ref` — the
  mount → keyed move → remove + insert → boundary walk printed step by step.
- Bench: `codegen/item-branch-fill-ref` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row (58 rows now; reference
  median 2449.6 µs and ceiling 13000 µs recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≈5.3× headroom).

## Remaining gaps / risks

- A `ref` in a branch-in-item leg's branch-fill on a COMPOSED list body keeps
  the precise denial — the receiver rides the DIRECT item replay's branch
  arm (the `branch_use_build`/`replay` helpers `emit_item_method` emits); a
  composed list body's reconcile owns its own apply fn (the
  receiver-parameterized shape), so the pull's moment is the composed
  apply's flip arm — a follow-up of its own (no committed composed fixture
  carries the shape, so the gate stays green; the codegen denies it
  outright with a precise reason).
- Branch-in-item slot composition keeps the sticky `LIG-E001` denial — the
  slot-outlet follow-up is its own mechanism.
- Reactive/item-bound fill content on leg uses keeps the fan-out denial
  (the `subtree_admits_ref_fill` surface admits `ref`-only fills atop
  statics; reactive binds stay denied) — the state→per-item fan-out stays
  carried (unchanged).
- The cube-deeper item subtree's receiver keeps the precise denial (the
  per-item² store does not reach it; carried, unchanged).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred (carried,
  unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
