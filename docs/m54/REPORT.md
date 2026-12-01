# M54 milestone report — the branch-in-item leg's fill-ref receiver on a COMPOSED list body

Date: 2026-12-01 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M53 report's carried bullet, the composed half)

A `ref={local}` in the branch-mount fill of a component use on a DIRECT If
leg of a For body that lives on a COMPOSED list body (the M8 list-in-branch
shape — a For on the mounted then-leg of an outer `Show when={on}`) crosses
from fail-closed to delivered: the M53 report's "Remaining gaps / risks"
first bullet named "A `ref` in a branch-in-item leg's branch-fill on a
COMPOSED list body keeps the precise denial — the receiver rides the DIRECT
item replay's branch arm (the `branch_use_build`/`replay` helpers the direct
`emit_item_method` emits); a composed list body's reconcile owns its own
apply fn (the receiver-parameterized shape), so the pull's moment is the
composed apply's flip arm — a follow-up of its own", and ADR-0067 §5 named
the same line ("a COMPOSED list body's reconcile owns its own apply fn … the
pull's moment is the composed apply's flip arm — a follow-up of its own").
The CHANGELOG M53 entry closed on it: "the composed reconcile's own apply
fn wires the pull in a follow-up." M54 is that follow-up.

- **The composed denial lifts; the receiver rides the shared `apply_item_f`.**
  `emit_list_method_composed`'s guard that returned `CodegenError::Unsupported`
  when `leg_refs` was non-empty is removed. The per-item × per-mount ref store
  flows through the composed reconcile's already-emitted plan-arm mirrors
  (insert `None`, move repositions, remove drops — the keyed plan's no-pull
  discipline, scaffolded for parity in M53) and the composed apply call
  threads the ref store to the shared `apply_item_f{body}`, whose flip arm
  pulls the capture at the build moment and whose replay re-pulls per pass —
  exactly the direct M53 path, reached through the composed reconcile's
  receiver-parameterized apply call. The pull's moment stays the flip; no new
  pull site.
- **The leg ref store threads as a `&mut Vec` param.** The composed associated
  fn takes no `self`, so the per-item × per-mount ref store rides the call as
  `#fname: &mut Vec<Option<NodeId>>` per leg-use ref site (`legref_params`),
  the run arm passing `&mut self.#fname` per ref (`legref_call_args`). The
  plan-arm mirrors call `Vec::remove`/`Vec::insert` on the param, and the
  apply arg reborrow `&mut *#fname` deref-coerces to the shared
  `apply_item_f`'s `&mut [Option<NodeId>]` slice param — the same shape the
  direct reconcile's `&mut self.#fname` produces (the body ref params of
  ADR-0064 already rode this shape).
- **The composed leg instance store param is fixed (the M52 drift).** The
  composed `legstore_params` was a `&mut [Option<Child>]` slice, but the
  plan-arm mirrors called `Vec::remove`/`Vec::insert` on it — uncompilable.
  M54 changes the param to `&mut Vec<Option<Child>>` (the keyed plan owns the
  insert/remove/move of the per-item × per-mount instance store), and the
  apply arg reborrow `&mut *#field` deref-coerces to the shared
  `apply_item_f`'s `&mut [Option<Child>]` slice param. The M52 "direct AND
  composed" claim is now backed by a compiling composed fixture for the first
  time — no committed composed fixture carried a branch-in-item leg use
  before M54.
- **The branch-unmount drain joins the flatten discipline.** The leg dispose
  emitter's non-nested arm wrote `for inst in self.#field.drain(..) { if let
  Some(c) = inst { … } }` — a `manual_flatten` the nested arm already
  avoided. M54 rewrites it to `for c in self.#field.drain(..).flatten() { … }`,
  matching the nested arm.
- **No runtime change, no frontend change.** `Fragment::capture_ref` /
  `captured_ref` carry the mirror unchanged; the `branch_use_{build,dispose,
  replay}` helpers ride the existing `mount_branch` / `unmount_branch` /
  `teardown` seam; the boundary lived in the codegen alone.

## Design decisions (ADR-0068)

- The pull is the shared `apply_item_f`'s flip arm, not a composed-specific
  pull site: `emit_item_method` emits `apply_item_f{body}` once for BOTH
  reconciles (the direct `emit_list_method` and the composed
  `emit_list_method_composed` call it with the same argument shape), so the
  composed receiver only threads the ref store through its plan-arm mirrors
  + apply args — the very plumbing ADR-0067 emitted for parity while the
  guard still denied the shape.
- The leg ref store rides a `&mut Vec` param (not a slice): the keyed plan's
  mirrors call `Vec::remove`/`Vec::insert`, and the apply arg reborrow
  `&mut *#fname` coerces to the slice the shared `apply_item_f` expects —
  mirroring the body ref params (ADR-0064) and the direct reconcile's
  `&mut self.#fname`.
- The M52 `legstore_params` slice→`Vec` fix is in-scope: the composed
  leg-use path must compile to deliver the composed leg-ref receiver, and
  the slice param left the mirrors' `Vec::remove`/`Vec::insert` uncompilable
  (the M52 "direct AND composed" claim was scaffolded but never
  fixture-exercised). M54 is the first composed fixture to compile it.
- The leg-surface admission is unchanged: `subtree_is_static ||
  subtree_admits_ref_fill` (ADR-0067) admits a `ref`-only fill atop statics
  on either reconcile; reactive binds stay denied.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 74 green (73 at M53)
  — the new `composed_item_branch_use_branch_fill_ref_compiles_and_pulls_per_item_per_mount`
  (the acceptance, quoting ADR-0067 §5: "a COMPOSED list body's reconcile
  owns its own apply fn … the pull's moment is the composed apply's flip arm
  — a follow-up of its own") pins the per-item × per-mount ref store
  threaded as a `&mut Vec` param, the composed keyed plan's no-pull mirrors
  (insert `None`, remove, move), the shared `branch_use_build`/`replay`
  helpers, the fill callback's `capture_ref`, and the shared `apply_item_f`'s
  pull writing `ref_field[ix] = Some(n)`.
- Fixture: `item-branch-fill-ref-composed` (both frontend legs, 66 × 2 legs
  now) — a `ref="mark"`/`ref={mark}` in the `#body` fill of the then leg's
  `Panel` use on a keyed `v-for`/`For` body that lives on the mounted
  then-leg of an outer `Show when={on}`/`v-if="on"` (the M8 list-in-branch
  shape); `lig fixtures verify` matches the committed canonical IR on both
  legs, and every pre-existing committed contract regenerated byte-identical
  through `lig fixtures gen` + `lig fixtures parity-gen` (D-8) — the fixture
  is new, nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 53 tests (52 at M53) —
  the new `composed_item_branch_fill_ref_pulls_per_item_per_mount_through_the_composed_apply`
  drives the whole lifecycle on the mock host: build pulls per item × per
  mount (alpha's then leg's Panel captures its body-fill node into
  `ref_mark_f4_d0[0]`; b's else-leg flip leaves `ref_mark_f4_d0[1] = None`),
  the keyed move repositions the entry with the instance (zero rebuilds, the
  node rides along), and remove + insert drop the outgoing entry and pull the
  fresh item's own capture.
- Example: `cargo run -p compile-clean --example item_branch_fill_ref_composed`
  — the mount → keyed move → remove + insert → boundary walk printed step by
  step.
- Bench: `codegen/item-branch-fill-ref-composed` joins `cargo test --benches`
  and the release gate; `lig budgets` enforces the new row (59 rows now;
  reference median 2615.4 µs and ceiling 15000 µs recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≈5.7× headroom).

## Remaining gaps / risks

- Branch-in-item slot composition keeps the sticky `LIG-E001` denial — the
  slot-outlet follow-up is its own mechanism (carried, unchanged).
- Reactive/item-bound fill content on leg uses keeps the fan-out denial (the
  `subtree_admits_ref_fill` surface admits `ref`-only fills atop statics;
  reactive binds stay denied) — the state→per-item fan-out stays carried
  (unchanged).
- The cube-deeper item subtree's receiver keeps the precise denial (the
  per-item² store does not reach it; carried, unchanged).
- The branch-unmount drain of the leg ref store is a carried dispose-path
  gap: the leg dispose emitter drains the leg instance stores on a branch
  unmount but not the leg ref stores (the M53 direct demo never exercised
  the unmount either — the ref entries hold `NodeId`s for unmounted nodes
  until the host component tears down). The composed M54 demo stays scoped
  to the pull (mount → move → remove + insert), mirroring the M53 direct
  demo; the unmount-drain is its own follow-up.
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred (carried,
  unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
