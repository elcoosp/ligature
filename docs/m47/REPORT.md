# M47 milestone report — the html lift for branch-fill content (the value channel carries html)

Date: 2026-11-30 · Toolchain: 1.99.1 (MSRV 1.97, ADR-012) · Runner: Linux x86_64

## Scope delivered (the M46 report's carried bullet, the html half)

A raw-html bind in a branch-mount fill crosses from fail-closed to
delivered: `innerHTML={expr}` (Solid) and `v-html` (Vue) on fill content
compile everywhere the text/attr/class/style-prop/whole-style fills
compile, and the delivered html applies through the fill hole's own
`set_html` host commit. The M46 report carried the gap first in its list
("Refs and html in branch-mount fills keep the precise denial — the
callback cannot capture parent refs (ADR-0024 §4) and html is a host
capability the record channel does not carry; their protocols stay real
designs, unstarted"); the html half is now:

- **The value IS the html text — the `Str` spelling, no new delivered
  kind.** `FillBind` grows one variant (`Html`) produced by the same
  `fill_deliver_binds` walk; the parent's prop-pass arm evaluates the
  bind on its own reaction surface and packs it as `FillVal::Str` — the
  ADR-0049 whole-style spelling verbatim ("a bind whose value IS text
  rides the existing `Str` kind — one static position, the walk-derived
  hole carries the semantics"). The child's per-outlet mirrors, value
  tick and setter were already generic over the delivered slice; they
  are untouched.
- **The application spelling is `Fragment::set_html` — the commit the
  host already carries.** The M40-era blocker ("html is a host
  capability the record channel does not carry") conflated the two
  channels: the record channel is the ATTACH path, and html was never an
  attach — it is a bind, and its host capability rides the `Host` trait,
  which has carried `set_html` (and `Fragment::set_html`) since M0 for
  the direct path. The generated callback's application arm writes the
  delivered string through the same spelling the html run arm writes,
  on the mounted fill's own fragment, per branch mount. `set_html`
  overwrites, so the value tick re-running the callback without a
  remount stays idempotent in effect.
- **The profile tier was decided at admission; the channel never moves
  it.** Raw html is tiered by host profile at admission (§6.2/§8.2):
  web-capable profiles lint LIG-W105 and lower; layout-only profiles
  deny LIG-E117. The decision is upstream of codegen, so
  `subtree_fill_admits` admits `DynamicKind::Html` unconditionally — a
  layout-profile module never reaches codegen carrying html, and a
  web-profile module's fill applies it through the host's own `set_html`
  (hosts that cannot honor it keep the trait's documented error path —
  fail-closed mirrors the compiler). No profile plumbing crosses the
  channel.
- **The boundary moves, it does not disappear.** A raw-html bind whose
  value does NOT lower to a string keeps the precise codegen denial
  ("html binds must lower to strings in v1 (format with a template
  literal) — the html spelling renders html text") — the whole-style
  boundary's twin, and the delivered slice carries strings. Refs keep
  the fail-closed denial (the coordination carries no parent state,
  ADR-0024 §4), with the backstop's reason redrawn for the protocol
  ("the branch-fill callback mounts parent statics, applies delivered
  values, attaches parent-owned event records and applies delivered html
  only — parent-authored refs keep the fail-closed denial"). No
  frontend change: `innerHTML`/`v-html` lower everywhere already; the
  boundary lived in the codegen backstop alone.

## Design decisions (ADR-0061)

- The `Str` spelling over a new delivered kind: the values channel
  (ADR-0045) delivers EVALUATED data, and an html bind's evaluated value
  is a string — exactly the shape the whole-style protocol (ADR-0049)
  proved. A dedicated `FillVal::Html` kind would grow the mirrors,
  setters and tick arms for zero information: the kind IS the string.
  No channel growth keeps every pre-existing callback spelling and
  every pre-existing unit byte-identical (D-8).
- The host commit over a callback-local spelling: applying html through
  anything other than `Host::set_html` would fork the tiered dynamic's
  contract (two spellings for one dynamic — the profile decision could
  then disagree between the direct path and the fill path). One
  spelling, one tier decision, made once at admission.
- Refs stay denied: a ref capture writes a parent `Ctx` field, and the
  callback runs inside the child's flip reaction where no parent state
  exists (ADR-0024 §4) — the carried bullet's other half needs a
  parent-state channel the plan has not designed. The boundary message
  names it precisely; the html half did not wait on it.

## Evidence

- Tests (`cargo test -p lig-codegen --test codegen`): 60 green (58 at
  M46) — the new
  `child_branch_outlet_fill_with_html_bind_compiles_and_delivers`
  pins the plan's acceptance (quoting the M46 report's carried
  line): the fill compiles, the parent registers the callback, the
  prop-pass arm delivers `FillVal::Str`, the callback arm applies
  `set_html` on the fill hole, and the value tick re-applies on
  re-delivery. The boundary twin
  `child_branch_outlet_fill_with_non_string_html_bind_stays_denied`
  pins the non-string denial, and the redrawn backstop message is pinned
  by the ref boundary test.
- Frontends (`cargo test -p lig-parse-solid -p lig-parse-vue`): 27 + 37
  green, unchanged — `innerHTML`/`v-html` lowered everywhere already.
- Fixture: `branch-fill-html` (both frontend legs, 59 × 2 legs now) —
  the whole-style shape with `innerHTML={rich()}`/`v-html="rich"` in the
  fill (`keyed on nothing` — the fill carries the delivered value); `lig
  fixtures verify` matches the committed canonical IR on both legs, and
  every pre-existing committed contract regenerated byte-identical
  through `lig fixtures parity-gen` (D-8) — the html triple is new,
  nothing else moved.
- Demo (`cargo test -p compile-clean --test demo`): 46 tests (45 at
  M46) — the new
  `html_branch_fill_delivers_and_reapplies_the_delivered_html`
  drives the whole lifecycle on the mock host: build-time mount of
  the fill with the delivered html on the hole, re-delivery through the
  value tick with zero rebuilds, the child-driven branch cycle tearing
  the fill down with the branch and re-applying the current mirrors on
  the fresh skeleton, and the unfilled twin keeping its fallback.
- Example: `cargo run -p compile-clean --example branch_fill_html` —
  the mount → re-delivery → branch cycle → twin walk printed step by
  step (the apply rides `Fragment::set_html` on the fill hole).
- Bench: `codegen/branch-fill-html` joins `cargo test --benches` and the
  release gate; `lig budgets` enforces the new row like the other 51
  (52 rows now; reference median and ceiling recorded in
  [budgets.toml](../benchmarks/budgets.toml), ≥5× headroom).

## Remaining gaps / risks

- Refs in branch-mount fills keep the precise denial — the callback
  cannot capture parent refs (ADR-0024 §4); the parent-state channel
  stays a real design, unstarted (carried, unchanged).
- Per-item¹⁴ lists (a list on the L13 body) keep the precise E118 denial —
  the boundary stays fail-closed (carried, unchanged; no further level is
  scheduled).
- State-reading per-item conditions/binds/sources (the state→per-item
  fan-out) keeps its boundaries (carried, unchanged).
- `lig-taffy-profile` stays parked and `cargo vet` stays deferred
  (carried, unchanged).
- The Unreleased CHANGELOG rows stay hand-added in the M36–M43 format
  (carried, unchanged — a release-time `git cliff` run covers the rest of
  history).
