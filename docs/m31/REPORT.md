# M31 milestone report — the state-carrying branch-fill protocol (reactive content in branch-mount fills)

Date: 2026-11-28 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (ADR-0043 §3's carried gap — the coordination's own next protocol)

The reactive branch-fill gap closes for the text-bind family: a fill for an
outlet inside the CHILD's own branches admits its own BINDS, and the M29
mechanism grows a values channel instead of changing shape:

- **The state-carrying mount callback.** `BranchFill` grows the delivered
  slice — `Box<dyn FnMut(&mut dyn Host, &mut Fragment, &[FillVal])>` — and
  `FillVal` (`Int(i64)` / `Str(String)`) is one parent-authored bind's
  evaluated value. The closure stays state-free beyond the slice (parent
  statics + the values), so the ADR-0024 §4 constraint holds verbatim: the
  parent evaluates its own binds and the RESULTS cross the boundary as
  values through the existing props channel, into per-outlet mirrors on the
  child (`fill_vals_f{owner}_d{dyn}_l{leg}_o{outlet}` — one `BranchOutlet`
  record derives the name both sides use).
- **The delivery is the prop-pass arm; the re-apply is a value tick.** The
  use site's Component reaction evaluates every fill bind in
  `fill_text_binds` order (one walk both ends share) and delivers through
  the generated `set_fill_vals_f{...}` (the only write path); the
  delivered expressions' state reads join the Component reaction's reader
  masks so the setters mark the delivery. One synthesized value tick per
  branch-internal outlet (`R{id}_BFILL_D{dyn}_L{leg}_O{outlet}`) resolves
  the outlet's branch and hands the mirrors to the callback — marked by the
  flip arm on mount (low word and spill word alike) and by the setter on
  delivery. The child-driven flip case re-applies SYNCHRONOUSLY, inside the
  child's own flush: the one case a purely parent-driven mount arm cannot
  close (a self-marking parent reaction would cycle to `CycleError`).
- **The boundary moves, it does not disappear.** The backstop admits
  static OR text-bind-only subtrees (`subtree_binds_only`); events, refs
  and attribute/class/style binds keep one precise denial, redrawn for the
  protocol. Zero runtime behavior changed for shapes the boundary still
  denies.
- **The fill binds leave the parent's run dispatch.** Their reactions get
  no parent run arms (the M15 armless precedent: scheduled, never
  dispatched) — the parent's arms address the child's mirrors, not the
  fill's holes.

## Design decisions (ADR-0045)

- State-carrying callbacks over a parent-driven mount arm: the
  parent-driven drain could not close the child-internal flip case (nothing
  marks a parent reaction inside a child flush), while the props channel
  already exists (ADR-0043 §2), already crosses the boundary, and keeps the
  callback's state-free contract — one mechanism, both callbacks share it.
- Per-outlet mirrors and ticks exist for EVERY branch-internal outlet (the
  M29 callback-field symmetry: `None`/empty when unfilled, the twin) — the
  tick no-ops on an unfilled outlet, and a unit without branch outlets
  emits none of it.
- The delivered slice (not one callback per bind): the per-use variation
  lives entirely in the parent-authored closure (hole mapping, formats),
  the child's shared codegen never sees a use site's bind count — the
  multi-use problem the mirror-per-bind design would have hit.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_reactive_fill_compiles_and_delivers_values` pins the
  plan's acceptance — the reactive fill compiles, the prop-pass arm
  delivers `FillVal::Int`, the child exposes the per-outlet setter, the
  flip arm passes the mirrors, and the value-tick reaction exists;
  `child_branch_outlet_fill_with_events_stays_denied` pins the redrawn
  boundary (an event in the fill keeps the precise denial). 43 tests in the
  file, all green.
- Runtime (`cargo test -p lig-runtime`): 57 green, including
  `branch_fill_applies_delivered_values_into_the_mounted_fill` — the whole
  protocol at the runtime level (mount + apply + idempotent re-delivery).
- Frontends: `cargo test -p lig-parse-solid -p lig-parse-vue` green (27 +
  37). Fixture: `branch-fill-reactive` (both frontend legs, 43 × 2 legs
  now) — the M29 branch-fill shape with `{count()}` in the fill;
  `lig fixtures verify` matches the committed canonical IR on both legs,
  and every pre-existing gen module stayed byte-identical through
  `lig fixtures gen` (D-8) — only `branch_fill_child.rs` regenerated (the
  callback signature grew the values parameter).
- Demo (`cargo test -p compile-clean --test demo`): 30 tests — the new
  `reactive_branch_fill_mounts_and_applies_delivered_values` drives the
  whole cycle on the mock host: build-time mount + initial delivery (7),
  the untouched twin's fallback, re-delivery without a flip (42, 0
  rebuilds/disposals), the child-driven branch cycle re-applying the
  CURRENT mirrors synchronously (the remount re-applied 42 with no parent
  flush), exact surface-rebuild accounting, and the twin untouched.
- Example: `cargo run -p compile-clean --example branch_fill_reactive` —
  the mount → delivery → re-delivery → branch-cycle → twin walk printed
  step by step.
- Bench: `codegen/branch-fill-reactive` joins `cargo test --benches` and
  the release gate; `lig budgets` enforces the new row like the other 35.

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted.
- Attribute/class/style binds in branch-fill content keep the denial (the
  `FillVal` family does not carry their kinds; each is its own admission
  lift).
- Per-item⁴ lists (a list on the L3 body) keep the precise E118 denial —
  the depth-N generalization stays unstarted (carried, unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- `docs/m24/REPORT.md`'s "deliberately not the library's policy" nearest-hit
  note stays stale (the promotion shipped as `resolve_nearest`, commit
  `c1d065c`) — reported since M28, left as-is: the report is a historical
  record.
