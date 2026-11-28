# M33 milestone report — the class lift for branch-fill content (class binds in branch-mount fills)

Date: 2026-11-28 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M31 report's carried gap — the class lift of the values channel)

The class-bind family crosses the branch-fill boundary: a fill for an
outlet inside the CHILD's own branches admits its own CLASS binds. The M32
mechanism carries it without growing shape at all:

- **No new delivered kind.** A class bind's value is the class name — a
  string — and `FillVal::Str` already carries it. The lift is admission +
  spelling: the class bind rides the exact M31 values channel the text
  binds ride, the cheapest of the M31 bullet's kinds (M32's attribute lift
  needed `Num`; the style families need deliveries of their own).
- **The delivery is the prop-pass arm; the re-apply is the value tick —
  unchanged shapes.** The use site's Component reaction evaluates every
  fill bind in `fill_deliver_binds` order and delivers through the
  generated `set_fill_vals_f{...}`; the delivered expressions' state reads
  join the Component reaction's reader masks (the M31 join, now covering
  class binds). The callback's new arm writes
  `f.set_class(h, hole, Some(s))` through the fill accessor — the same
  spelling the class run arm writes. The child-driven flip case re-applies
  SYNCHRONOUSLY, inside the child's own flush — the M31/M32 discipline,
  byte-for-behavior.
- **The delivery follows the §7.6 pre-clone discipline.** A string literal
  interns (`String::from`), everything else clones — the delivery must not
  move out of the reaction surface. (The same fix hardened the M31 Str
  text-bind delivery, whose `String::from` spelling would have moved a
  string state read — a latent compile-time failure no committed fixture
  had exercised.)
- **The boundary moves, it does not disappear.** The backstop admits
  static, text-, attribute-, or class-bind-only subtrees
  (`subtree_binds_only` admits `Text | Attr | Class`); events, refs and
  style binds keep one precise denial, redrawn for the lift. Zero runtime
  behavior changed for shapes the boundary still denies.
- **The fill binds still leave the parent's run dispatch.** Their
  reactions keep no parent run arms (the M31 discipline: scheduled, never
  dispatched).

## Design decisions (ADR-0047)

- No `Class` variant on `FillVal`: the delivered slice carries values, the
  walk-derived positions carry the semantics (hole, kind) — one more
  application arm, not one more type.
- The admission grows in place (`subtree_binds_only` admits
  `Text | Attr | Class`): the reader-mask join, the armless exclusion and
  the backstop all key off that one predicate — no second code path can
  disagree with the admission.
- The pre-clone discipline is applied at the delivery spelling (literal →
  `String::from`, else → `.clone()`), matching the prop-pass arm's setter
  convention instead of special-casing class binds.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_fill_with_class_bind_compiles_and_delivers` pins
  the plan's acceptance — the class fill compiles, the prop-pass arm
  delivers `FillVal::Str`, the child exposes the per-outlet setter, the
  callback arm writes `set_class`, and the value-tick reaction exists;
  `child_branch_outlet_fill_with_style_bind_stays_denied` pins the
  redrawn boundary (a style bind keeps the precise denial until its own
  lift); every M29/M31/M32 pin stayed green. 46 tests in the file, all
  green.
- Runtime (`cargo test -p lig-runtime`): 58 green — the runtime is
  untouched by this lift (the `Str` path was already pinned by
  `branch_fill_applies_delivered_values_into_the_mounted_fill` and the
  M32 attribute test).
- Frontends: no frontend change — both frontends already lower dynamic
  classes. Fixture: `branch-fill-class` (both frontend legs, 45 × 2 legs
  now) — the M31 branch-fill shape with `class={cls()}` /
  `:class="cls"` in the fill; `lig fixtures verify` matches the committed
  canonical IR on both legs, and every pre-existing gen module stayed
  byte-identical through `lig fixtures gen` (D-8) — `branch_fill_class.rs`
  is new, nothing else regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 32 tests — the new
  `class_branch_fill_delivers_and_reapplies_the_delivered_name` drives the
  whole cycle on the mock host: build-time mount + initial delivery
  (`hot`), the untouched twin's fallback, re-delivery without a flip
  (`cold`, 0 rebuilds/disposals), the child-driven branch cycle
  re-applying the CURRENT mirrors synchronously, exact surface-rebuild
  accounting, and the twin untouched.
- Example: `cargo run -p compile-clean --example branch_fill_class` — the
  mount → delivery → re-delivery → branch-cycle → twin walk printed step
  by step.
- Bench: `codegen/branch-fill-class` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 37
  (reference median 961.9 µs, ceiling 5000 µs, ≈5.2× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Style binds in branch-fill content keep the denial — the
  `StyleProp`/`Style` families write `set_style`/`set_style_dyn` against
  const-layout tables; their delivery spelling is its own protocol
  (carried, the M31 bullet's last kind).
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
