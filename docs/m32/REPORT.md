# M32 milestone report — the attribute lift for branch-fill content (attribute binds in branch-mount fills)

Date: 2026-11-28 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M31 report's carried gap — the attribute lift of the values channel)

The attribute-bind family crosses the branch-fill boundary: a fill for an
outlet inside the CHILD's own branches admits its own ATTRIBUTE binds, and
the M31 mechanism grows one delivered kind instead of changing shape:

- **The delivered family grows `Num`.** `FillVal` grows
  `Num(f64)` — one parent-authored attribute bind's evaluated value,
  delivered as the host's `AttrVal::Num` spelling (the same numeric kind
  the element-attribute run arm writes). String-valued attribute binds
  deliver through the existing `Str` variant. The attribute KEY never
  crosses the channel: one walk (`fill_deliver_binds`, the M31
  `fill_text_binds` generalized) derives the layout both ends use, so the
  delivery vec and the callback's application arms cannot disagree.
- **The delivery is the prop-pass arm; the re-apply is the value tick —
  unchanged shapes.** The use site's Component reaction evaluates every
  fill bind in `fill_deliver_binds` order and delivers through the
  generated `set_fill_vals_f{...}` (the only write path); the delivered
  expressions' state reads join the Component reaction's reader masks
  (the M31 join, now covering attribute binds). One synthesized value
  tick per branch-internal outlet (`R{id}_BFILL_D{dyn}_L{leg}_O{outlet}`)
  hands the mirrors to the callback; the callback's new arm writes
  `f.set_attr(h, hole, key, ...)` through the fill accessor. The
  child-driven flip case re-applies SYNCHRONOUSLY, inside the child's own
  flush — the M31 discipline, byte-for-behavior.
- **The boundary moves, it does not disappear.** The backstop admits
  static, text-bind-only, or attribute-bind-only subtrees
  (`subtree_binds_only` admits `Text | Attr`); events, refs and
  class/style binds keep one precise denial, redrawn for the lift. Zero
  runtime behavior changed for shapes the boundary still denies.
- **The fill binds still leave the parent's run dispatch.** Their
  reactions keep no parent run arms (the M31 discipline: scheduled, never
  dispatched) — the delivery rides the use site's Component reaction, and
  the value tick re-applies it.

## Design decisions (ADR-0046)

- One delivered variant over a keyed record: the per-use variation lives
  entirely in the parent-authored closure and the walk-derived positions
  (hole, key), the child's shared codegen never sees a use site's bind
  count — the M31 multi-use discipline, preserved.
- The numeric spelling mirrors the existing element-attribute run arm
  (`AttrVal::Num((expr) as f64)`), so the delivered attribute is exactly
  the attribute the same bind would write on non-fill content — no new
  widening, one kind contract.
- The admission grows in place (`subtree_binds_only` admits
  `Text | Attr`): the reader-mask join, the armless exclusion and the
  backstop all key off that one predicate, so no second code path can
  disagree with the admission.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_fill_with_attribute_bind_compiles_and_delivers`
  pins the plan's acceptance — the attribute fill compiles, the prop-pass
  arm delivers `FillVal::Num`, the child exposes the per-outlet setter,
  the callback arm writes `set_attr` under the bind's key, and the
  value-tick reaction exists;
  `child_branch_outlet_fill_with_class_bind_stays_denied` pins the
  redrawn boundary (a class bind keeps the precise denial until its own
  lift); the M31 pins (`…reactive_fill_compiles_and_delivers_values`,
  `…with_events_stays_denied`, `…fills_coordinate_at_branch_mount`) all
  stayed green. 45 tests in the file, all green.
- Runtime (`cargo test -p lig-runtime`): 58 green, including
  `branch_fill_applies_delivered_attribute_values_into_the_mounted_fill` —
  the whole attribute protocol at the runtime level (mount + apply +
  idempotent re-delivery under the key).
- Frontends: no frontend change — both frontends already lower dynamic
  attributes; the fixture exercises the existing lowering through the new
  admission. Fixture: `branch-fill-attr` (both frontend legs, 44 × 2 legs
  now) — the M31 branch-fill shape with `data-count={count()}` /
  `:data-count="count"` in the fill; `lig fixtures verify` matches the
  committed canonical IR on both legs, and every pre-existing gen module
  stayed byte-identical through `lig fixtures gen` (D-8) — only
  `branch_fill_attr.rs` is new.
- Demo (`cargo test -p compile-clean --test demo`): 31 tests — the new
  `attribute_branch_fill_delivers_and_reapplies_the_delivered_value`
  drives the whole cycle on the mock host: build-time mount + initial
  delivery (`data-count="7"`), the untouched twin's fallback, re-delivery
  without a flip (`"42"`, 0 rebuilds/disposals), the child-driven branch
  cycle re-applying the CURRENT mirrors synchronously, exact
  surface-rebuild accounting, and the twin untouched.
- Example: `cargo run -p compile-clean --example branch_fill_attr` — the
  mount → delivery → re-delivery → branch-cycle → twin walk printed step
  by step.
- Bench: `codegen/branch-fill-attr` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 36
  (reference median 959.4 µs, ceiling 5000 µs, ≈5.2× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Class/style binds in branch-fill content keep the denial — each is its
  own admission lift (the class bind writes `set_class`; the style
  families write `set_style`/`set_style_dyn`) (carried, redrawn for this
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
