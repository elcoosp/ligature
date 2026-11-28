# M35 milestone report — the whole-style delivery protocol (whole-object style binds, everywhere the per-property family compiles)

Date: 2026-11-28 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M31 bullet's last carried kind — the family's own delivery protocol)

The whole-object style family crosses from fail-closed to delivered: a
whole-object style bind (`style={expr}` / `:style="expr"` — ONE
string-typed expression carrying the whole style) compiles everywhere the
per-property family compiles, and a fill for an outlet inside the CHILD's
own branches admits its own whole-style binds. The M33/M34 reports carried
it as "its delivery spelling is its own protocol"; the protocol is now:

- **No new delivered kind — the value IS the style text.** §8.1's contract
  says CSS values are strings; a whole style's value is the style text
  itself, and the model lattice (§5.5) has no object type. So the family
  needs no `FillVal` growth: the whole style crosses the M31 values channel
  as the existing `FillVal::Str` — one static position per bind. The M34
  report's "the key set is not walk-derivable" objection dissolves because
  no keys cross: the delivered slice carries the text, the walk-derived
  hole carries the semantics, and the host applies the text wholesale.
- **One new host spelling: `set_style_str`.** The Host trait grows
  `set_style_str(node, css)` — the whole-object analogue of `set_text`/
  `set_html` — REQUIRED on every host (hosts mirror state; a no-op default
  would break the observable-commit discipline). The mock host records
  `SetStyleStr` commits and exposes `style_str_of` — the ADR-0048 accessor
  precedent, one kind over. Generated code prev-diffs it like every bind
  commit (C5): the `p_f{}_d{}` prev-slot discipline, one shared collector
  (`collect_style_prevdiff_dynamics` — style-prop and whole-style
  dynamics keyed per (fragment, dynamic), so two fragments' dynamics at
  the same index never collide, M7).
- **One spelling, every surface the per-property family compiles on.** The
  main-build run arm (prev-diffed `set_style_str`), the branch-fill
  delivery (`FillVal::Str` in walk order, the §7.6 pre-clone discipline)
  and the fill callback's application arm (`f.set_style_str(h, hole, s)`
  through the fill accessor), the per-item body bind commits, the
  item-branch leg commits, and the nested-body/cube bind commits
  (item-bound binds re-apply per replay pass; state-reading binds keep the
  state→per-item fan-out denial). A bind whose expression does not lower
  to a string keeps the precise codegen denial — there is no numeric
  whole-style spelling to lift into.
- **The boundary moves, it does not disappear.** `subtree_binds_only`
  admits `Text | Attr | Class | StyleProp | Style`; events and html keep
  one precise codegen denial, redrawn to name the kinds the backstop
  actually denies. The frontend slot-content contract drops its whole-style
  denial (Children/PropPass keep the M2 rule) — the M34-era
  "whole-style dynamics inside slot content" boundary test is redrawn to
  pin the new boundary (a non-string whole-style bind denies at codegen
  with the precise reason). Zero runtime behavior changed for shapes the
  boundary still denies.
- **The fill binds still leave the parent's run dispatch.** Their
  reactions keep no parent run arms (the M31 discipline: scheduled, never
  dispatched).

## Design decisions (ADR-0049)

- `set_style_str` on the Host trait over a `FillVal::Style` map: the value
  crosses as data (ADR-0024 §4), the child never inspects keys, and the
  host commit stream stays observable — a `Vec<(String, String)>` delivered
  kind would either re-split keys across the channel (the exact
  const-layout problem the plan carried) or hide the commit behind an
  opaque map.
- A required trait method over a default body: ten hosts implement it (the
  mock host records, the patch/bench/test hosts stub `()`), and the
  accessor assertions prove the delivered text at the host boundary.
- The per-item surfaces join the lift: the whole-style family now works
  exactly where its siblings work (item bodies, legs, nested/cube bodies'
  own binds), so no kind-denial turns arbitrary once the spelling exists —
  the denial messages redraw to name what actually denies.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): the new
  `child_branch_outlet_fill_with_whole_style_bind_compiles_and_delivers`
  pins the plan's acceptance — the whole-style fill compiles, the prop-pass
  arm delivers `FillVal::Str`, the child exposes the per-outlet setter, the
  callback arm writes `set_style_str` on the fill hole, and the value-tick
  reaction exists; the redrawn
  `child_branch_outlet_fill_with_non_string_whole_style_bind_stays_denied`
  pins the moved boundary (a non-string whole-style bind keeps the precise
  codegen denial). 48 tests in the file, all green.
- Runtime (`cargo test -p lig-runtime`): 59 green — the new
  `branch_fill_applies_delivered_whole_style_into_the_mounted_fill` pins
  the whole protocol at the runtime level (mount + wholesale apply +
  idempotent re-delivery) through the generated closure spelling.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green — no frontend change beyond the slot-content contract redraw.
- Fixture: `branch-fill-whole-style` (both frontend legs, 47 × 2 legs now)
  — the M34 branch-fill shape with `style={theme()}` / `:style="theme"` in
  the fill; `lig fixtures verify` matches the committed canonical IR on
  both legs, and every pre-existing gen module stayed byte-identical
  through `lig fixtures gen` (D-8) — `branch_fill_whole_style.rs` is new,
  nothing else regenerated.
- Demo (`cargo test -p compile-clean --test demo`): 34 tests — the new
  `whole_style_branch_fill_delivers_and_reapplies_the_delivered_text`
  drives the whole cycle on the mock host: build-time mount + initial
  delivery (`color: crimson`), the untouched twin's fallback, re-delivery
  without a flip (`color: navy`, 0 rebuilds/disposals), the child-driven
  branch cycle re-applying the CURRENT mirrors synchronously, exact
  surface-rebuild accounting, and the twin untouched.
- Example: `cargo run -p compile-clean --example branch_fill_whole_style`
  — the mount → delivery → re-delivery → branch-cycle → twin walk printed
  step by step.
- Bench: `codegen/branch-fill-whole-style` joins `cargo test --benches`
  and the release gate; `lig budgets` enforces the new row like the other
  39 (reference median 967.0 µs, ceiling 5000 µs, ≈5.2× headroom).

## Remaining gaps / risks

- Events and refs in branch-mount fills keep the precise denial — the
  callback cannot attach parent-owned records or capture parent refs
  (ADR-0024 §4); their protocol (a record channel keyed per branch mount)
  stays a real design, unstarted (carried, unchanged).
- Per-item⁴ lists (a list on the L3 body) keep the precise E118 denial —
  the depth-N generalization stays unstarted (carried, unchanged).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- `CHANGELOG.md` stays pinned at the M25-era entries (last touched commit
  `bb85881`, 2026-11-26): the git-cliff regeneration never ran over the
  M26–M34 conventional commits, so the Unreleased section has no rows for
  nine milestones — reported; the M35 rows are added by hand in the
  established format and a release-time `git cliff` run reconciles the
  rest from history.
