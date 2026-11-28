# M34 milestone report — the style lift for branch-fill content (style-prop binds in branch-mount fills)

Date: 2026-11-28 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M31 bullet's last kind — the style-prop lift of the values channel)

The style-prop bind family crosses the branch-fill boundary: a fill for an
outlet inside the CHILD's own branches admits its own STYLE-PROP binds.
The M33 mechanism carries it without growing shape at all:

- **No new delivered kind.** A style prop's value is a string (the §8.1
  longhand value) — `FillVal::Str` already carries it. The lift is
  admission + spelling: the style-prop bind rides the exact M31 values
  channel the text binds ride, the cheapest of the M31 bullet's kinds
  (M32's attribute lift needed `Num`; M33 and M34 need no new variant).
  The whole-object `Style` family stays outside: its key set is not
  walk-derivable, so its delivery spelling is its own protocol (carried).
- **The key rides the walk, not the channel.** `fill_deliver_binds`
  collects `StyleProp { prop }` alongside text, attribute and class
  dynamics; the prop id crosses exactly like the attribute lift's key —
  the walk-derived positions carry it, the delivered slice carries only
  values.
- **The delivery is the prop-pass arm; the re-apply is the value tick —
  unchanged shapes.** The use site's Component reaction evaluates every
  fill bind in `fill_deliver_binds` order and delivers through the
  generated `set_fill_vals_f{...}`; the delivered expressions' state reads
  join the Component reaction's reader masks (the M31 join, now covering
  style-prop binds). The callback's new arm writes
  `f.set_style_dyn(h, hole, &[(prop_id, PropVal::Raw(s))])` through the
  fill accessor — the same spelling the style run arm and the per-item leg
  bind commit write. The child-driven flip case re-applies SYNCHRONOUSLY,
  inside the child's own flush — the M31/M32/M33 discipline,
  byte-for-behavior.
- **The delivery follows the §7.6 pre-clone discipline.** A string literal
  interns (`String::from`), everything else clones — the delivery must not
  move out of the reaction surface (the M33 discipline, applied to the
  style spelling).
- **The boundary moves, it does not disappear.** The backstop admits
  static, text-, attribute-, class-, or style-prop-bind-only subtrees
  (`subtree_binds_only` admits `Text | Attr | Class | StyleProp`); events
  and html keep one precise codegen denial, redrawn for the lift (and the
  M29-era "refs" wording dropped — refs in branch-fill content have been
  admitted since M25/M26). Whole-object style slot content keeps ITS
  precise denial at the frontend's slot-content contract (LIG-E001, the M2
  rule) — one layer earlier than the codegen backstop, and the redrawn
  boundary test now pins it there. Zero runtime behavior changed for
  shapes the boundary still denies.
- **The fill binds still leave the parent's run dispatch.** Their
  reactions keep no parent run arms (the M31 discipline: scheduled, never
  dispatched).

## Design decisions (ADR-0048)

- No `Style`/`StyleLen` variant on `FillVal`: the delivered slice carries
  values, the walk-derived positions carry the semantics (hole, key, prop
  id) — one more application arm, not one more type.
- The whole-object family stays denied: the object's key set is not
  statically derivable, so the delivered-slice layout both ends share
  cannot address it — its delivery spelling is its own protocol (carried,
  unstarted).
- The admission grows in place (`subtree_binds_only` admits
  `Text | Attr | Class | StyleProp`): the reader-mask join, the armless
  exclusion and the backstop all key off that one predicate — no second
  code path can disagree with the admission.
- The mock host records `SetStyleDyn` commits as (prop id, value) pairs
  and exposes `style_dyn_of` — the M32 attribute-accessor precedent, one
  kind over; the delivered values are assertable at the host boundary.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_fill_with_style_prop_bind_compiles_and_delivers`
  pins the plan's acceptance — the style fill compiles, the prop-pass arm
  delivers `FillVal::Str`, the child exposes the per-outlet setter, the
  callback arm writes `set_style_dyn` under the walk-derived prop id, and
  the value-tick reaction exists;
  `child_branch_outlet_fill_with_style_object_bind_stays_denied` pins the
  redrawn boundary (a whole-object style bind keeps its precise frontend
  denial, LIG-E001 — one layer earlier than the codegen backstop the M33
  test pinned); every M29/M31/M32/M33 pin stayed green. 47 tests in the
  file, all green.
- Runtime (`cargo test -p lig-runtime`): 58 green — the runtime is
  untouched by this lift (the `Str` path was already pinned by
  `branch_fill_applies_delivered_values_into_the_mounted_fill` and the
  M32/M33 attribute and class tests).
- Frontends: no frontend change — both frontends already lower dynamic
  style objects into per-property `StyleProp` dynamics. Fixture:
  `branch-fill-style` (both frontend legs, 46 × 2 legs now) — the M31
  branch-fill shape with `style={{ color: color() }}` /
  `:style="{ color: color }"` in the fill; `lig fixtures verify` matches
  the committed canonical IR on both legs, and every pre-existing gen
  module stayed byte-identical through `lig fixtures gen` (D-8) —
  `branch_fill_style.rs` is new, nothing else regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 33 tests — the new
  `style_branch_fill_delivers_and_reapplies_the_delivered_value` drives
  the whole cycle on the mock host: build-time mount + initial delivery
  (`crimson`), the untouched twin's fallback, re-delivery without a flip
  (`navy`, 0 rebuilds/disposals), the child-driven branch cycle re-applying
  the CURRENT mirrors synchronously, exact surface-rebuild accounting, and
  the twin untouched.
- Example: `cargo run -p compile-clean --example branch_fill_style` — the
  mount → delivery → re-delivery → branch-cycle → twin walk printed step
  by step.
- Bench: `codegen/branch-fill-style` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 38
  (reference median 985.4 µs, ceiling 5000 µs, ≈5.1× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Whole-object style binds in branch-fill content keep the frontend's
  precise denial (LIG-E001) — the object key set is not walk-derivable;
  their delivery spelling is its own protocol (carried, the M31 bullet's
  kinds are now all lifted except the whole-object family's protocol).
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
