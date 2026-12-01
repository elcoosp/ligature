<div align="center">
  <img src="https://cdn.jsdelivr.net/gh/elcoosp/ligature@main/docs/logo.png" alt="Ligature Logo" width="300"/>
  <p>
    <strong>A Rust UI compiler that turns Solid TSX and Vue SFCs into no_std native components.</strong><br/>
    Two frontends — Solid TSX (the dom-expressions passes ported to Rust over oxc) and Vue SFC
    (<code>&lt;script setup&gt;</code> + <code>&lt;template&gt;</code>) — lower into one canonical
    View IR: the same component spelled twice compiles to <em>byte-identical</em> IR. A
    Deny/Lint/Allow admission ladder, a const topological schedule, and a
    <code>quote!</code> → <code>syn</code> → <code>prettyplease</code> pipeline emit readable Rust
    for a <code>#![no_std]</code> slab runtime behind an object-safe <code>Host</code> trait.
    For teams that want a reactive UI layer with a known, enforced subset — embedded to web hosts.
  </p>
  <p>
    <a href="https://github.com/elcoosp/ligature/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/elcoosp/ligature/ci.yml?style=flat-square&label=CI" alt="CI status"/></a>
    <a href="docs/adr/0012-msrv-and-dependency-pins.md"><img src="https://img.shields.io/badge/MSRV-1.97%2B-informational?style=flat-square" alt="MSRV 1.97+"/></a>
    <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-informational?style=flat-square" alt="License: MIT OR Apache-2.0"/></a>
    <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-1.4.0-blue?style=flat-square" alt="Version 1.4.0"/></a>
    <a href="fixtures/README.md"><img src="https://img.shields.io/badge/conformance-64%20fixtures%20%C3%97%202%20legs-informational?style=flat-square" alt="64 conformance fixtures, both frontend legs"/></a>
  </p>
</div>

<p align="center">
  <a href="#highlights">Highlights</a> • <a href="#quickstart">Quickstart</a> • <a href="#how-it-works">How it works</a> • <a href="#what-composes">Composition</a> • <a href="#the-no_std-runtime">Runtime</a> • <a href="#embedding-the-session-api">Session API</a> • <a href="#status--milestones">Status</a> • <a href="#learn-more">Learn more</a>
</p>

---

## Highlights

|                                    |                                                                                                                                                                                                      |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 🧬 **Two frontends, one contract** | The same component in Solid TSX and Vue SFC lowers to byte-identical View IR — 64 fixtures × 2 legs, byte-compared against the committed contract on every push.                                     |
| 🚧 **Fail-closed admission**       | Every construct lands in exactly one Deny/Lint/Allow tier — 11 rules, each backed by an allow fixture _and_ a deny/lint fixture, synced 1:1 by CI. A Deny means zero output downstream.              |
| 📦 **Byte-reproducible codegen**   | `quote!` → `syn::File` → `prettyplease`; the committed counter unit (7,666 B, digest `0x85d06a5c087b3589`) is byte-diffed against fresh generation, and a syn visitor enforces a readability budget. |
| 🔩 **no_std runtime**              | `#![no_std]` + alloc, `forbid(unsafe_code)`, `Copy` node handles, LIS-stable keyed diffs, a const-scheduled flush — proven on bare-metal targets in CI.                                              |
| ♻️ **Incremental by construction** | FNV-1a digest-gated memos; snapshot diff, compile, emit and the whole watch tick as one-call session seams — the CLI drives the same API embedders get.                                              |
| 🔥 **Hot patches with a budget**   | One patch dylib, an atomically swapped jump table, never-`dlclose`; save→frame under 1 s enforced (measured ~125–140 ms on Linux and macOS).                                                         |
| 📏 **Budgets as gates, not vibes** | One ceiling per bench workload — ≥ 5× headroom over the recorded reference median — enforced in release mode by CI.                                                                                  |

**Every claim is a gate, runnable locally:**

| Gate            | What it proves                                                                          | Command               |
| --------------- | --------------------------------------------------------------------------------------- | --------------------- |
| Frontend parity | Both legs of all 64 fixtures byte-match the committed IR; a fixture missing a leg fails | `lig fixtures verify` |
| Reproducibility | Committed codegen byte-diffed against a fresh generation + the readability budget       | `lig reproducibility` |
| Budgets         | Every bench workload under its pinned ceiling (`docs/benchmarks/budgets.toml`)          | `lig budgets`         |
| no_std          | Bare-metal builds: `thumbv7em-none-eabihf`, `aarch64-unknown-none-softfloat`            | `lig no-std`          |
| Patch protocol  | Two patch generations chained through stub thunks, save→frame < 1 s                     | `lig patch-spike`     |
| Incremental     | Digest-gated reuse contracts                                                            | `lig incremental`     |

> [!IMPORTANT]
> **Fail-closed, end to end.** Constructs outside the contract deny with a precise code rather
> than mis-compile. `build` refuses to touch `dist/` unless every unit is admitted, and the
> session's emission seams share that gate (BR-1) — a denied pass never reaches a sink. The
> runtime fails the same way: `flush_checked` reports a cycle as a typed `CycleError`
> (LIG-E401, carrying the pass cap), so a `panic = "abort"` embedded host gets the failure as
> data, not a panic.

## Quickstart

Rust via rustup — `rust-toolchain.toml` pins 1.99.1 (MSRV 1.97); no other tooling required.

```sh
git clone https://github.com/elcoosp/ligature && cd ligature

# Print the canonical View IR for a fixture component
cargo run -p lig-cli -- inspect fixtures/conformance/counter/input.vue

# Admit-check both spellings of the same counter (Solid TSX and Vue SFC)
cargo run -p lig-cli -- check fixtures/conformance/counter/input.solid.tsx \
                          fixtures/conformance/counter/input.vue

# Emit Rust, IR, source maps, and a manifest — fail-closed: a denial writes nothing
cargo run -p lig-cli -- build fixtures/conformance/counter/input.solid.tsx --out dist
```

A successful build leaves this artifact set (verified by the CLI's own integration tests):

```text
dist/
├── counter.rs              # generated component (byte-reproducible)
├── ir/counter.json         # canonical View IR JSON
├── maps/counter.map.json   # chained VLQ source map, IR node names in names[]
├── manifest.toml           # the unit manifest
└── build-state.json        # per-unit digests powering incremental re-emission
```

> [!TIP]
> Run `cargo run -p lig-cli -- doctor` first: it reports the embedded error catalog, the budget
> ledger, patch-protocol availability on your platform, and which no_std proof targets are
> installed.

**The full `lig` surface:**

| Command                                                                                                              | Purpose                                                                                                |
| -------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `lig check <paths>`                                                                                                  | Admission over `.tsx`/`.vue`, no codegen; `--deny-warn` promotes lints to denials; exits 1 on any Deny |
| `lig build <paths>`                                                                                                  | Emit Rust + IR + maps + manifest to `--out dist` (fail-closed, digest-gated)                           |
| `lig watch <paths>`                                                                                                  | Rebuild on save (`--once` for a single pass); a denied pass never touches `dist/`                      |
| `lig inspect <file>`                                                                                                 | Print the canonical View IR JSON                                                                       |
| `lig explain <code>`                                                                                                 | Long-form help for a diagnostic, from the embedded catalog                                             |
| `lig resolve <map> <line> <col>`                                                                                     | Map a generated-Rust position back to source                                                           |
| `lig doctor`                                                                                                         | Environment checks: catalog, budgets, patch protocol, no_std targets                                   |
| `lig fixtures verify` · `lig reproducibility` · `lig budgets` · `lig no-std` · `lig patch-spike` · `lig incremental` | The CI gates above, runnable locally                                                                   |

## How it works

Each frontend lowers into the same canonical View IR; from there the pipeline is admission,
scheduling, codegen and emission — wrapped in a digest-gated session engine so repeated builds
and watch passes reuse unchanged work.

```mermaid
flowchart LR
    subgraph frontends["Frontends"]
        solid["lig-parse-solid<br/>Solid TSX over oxc"]
        vue["lig-parse-vue<br/>Vue SFC"]
    end
    solid --> ir["lig-ir<br/>canonical View IR"]
    vue --> ir
    ir --> adm["lig-admission<br/>Deny / Lint / Allow"]
    adm --> sched["lig-reactivity<br/>const topological schedule"]
    sched --> gen["lig-codegen<br/>quote / syn / prettyplease"]
    gen --> rt["lig-runtime<br/>no_std slab runtime"]
    gen --> sm["lig-sourcemap<br/>chained VLQ maps"]
    inc["lig-incremental<br/>digest-gated sessions"] -.-> ir
    inc -.-> gen
    pat["lig-patch<br/>jump-table hot patches"] --> rt
    cli["lig-cli<br/>the lig binary"] -.drives.-> inc
```

**The admission ladder** — every construct lands in exactly one tier
([rules](docs/admission/rules.md), each with an allow fixture and a deny/lint fixture):

| Tier      | Meaning                                                               |
| --------- | --------------------------------------------------------------------- |
| **Deny**  | Zero output downstream; `check` exits 1, `build`/`emit` write nothing |
| **Lint**  | Admitted with a diagnostic; `--deny-warn` promotes to Deny            |
| **Allow** | In the contract, compiled                                             |

| Crate                               | Role                                                                                    |
| ----------------------------------- | --------------------------------------------------------------------------------------- |
| `lig-parse-solid` / `lig-parse-vue` | the two frontends: dom-expressions over oxc · `<script setup>` + `<template>`           |
| `lig-expr`                          | oxc AST → expression forest; decides what counts as dynamic                             |
| `lig-ir`                            | the canonical View IR (schema v5)                                                       |
| `lig-admission`                     | the Deny/Lint/Allow ladder and profiles                                                 |
| `lig-reactivity`                    | the const topological schedule                                                          |
| `lig-codegen`                       | `quote!` → `syn` → `prettyplease`; records the link table post-unparse                  |
| `lig-sourcemap`                     | chained VLQ maps + the library position resolver                                        |
| `lig-runtime`                       | the `#![no_std]` slab runtime, `Host` trait, mount seam                                 |
| `lig-incremental`                   | digest-gated sessions, sinks, observer, the watch tick                                  |
| `lig-patch`                         | jump-table hot patches — **the workspace's single `unsafe` module, isolated by policy** |
| `lig-style` / `lig-taffy-profile`   | style normalized into const-fn layout tables                                            |
| `lig-core`                          | spans, u32 ids, interning, the error-code registry                                      |
| `lig-cli`                           | the `lig` binary                                                                        |

Hosts implement the object-safe `Host` commit stream — the repo ships a `mock-host` adapter
plus `tests/dummy-host` and `tests/compile-clean` harnesses.

## What composes

Slot fills and fallbacks are full component surfaces, and the ownership story is complete at
every mount — each row is fixture-pinned on **both** frontend legs:

| Capability                    | What ships                                                                                                                                                                                                                  | Since |
| ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| **Dynamic content**           | Fills and fallbacks carry dynamic binds, events, refs, If/For                                                                                                                                                               | M8    |
| **Structural content**        | Grandchild component uses with reactive prop-pass; nested outlets whose fills and fallbacks mount with their content                                                                                                        | M9    |
| **Branch-time assembly**      | Per-mount component identity: a component or outlet inside a branch mounts, initializes, disposes and rebuilds _with its branch_                                                                                            | M10   |
| **Both legs**                 | The else leg mounts, assembles and disposes exactly like the then leg                                                                                                                                                       | M11   |
| **Template refs**             | `ref={box}` ≡ `ref="box"` / `:ref="box"` → the same `Ref` capture, byte-identical across legs                                                                                                                               | M12   |
| **Components in keyed lists** | A component use in a `For`/`v-for` body owns a per-item instance store: inserts build + attach, removes dispose, LIS-stable moves reposition the **same** instance                                                          | M13   |
| **Per-item outlets**          | An outlet on a list body mounts its fallback into **every** live item's hole via per-item replay; content moves without rebuilds, disposes with its item, item-bound binds re-apply                                         | M14   |
| **Per-item events**           | A handler on a list body attaches once per fresh item, dispatches index-addressed through a generated fire fn (the live item's value substitutes in); moves carry the record, removals dispose it, stale indices are no-ops | M15   |
| **Composed-list events**      | The body can hang inside a branch or slot content: receiver-parameterized insert arms, the same fire fn; list-carrying branches remount through the mount mark                                                              | M17   |
| **Composed content**          | A handler **and** an outlet directly on a composed _content_ list body admit — the fill mounts into the fresh instance at branch mount (per-mount fill assembly)                                                            | M18   |
| **Branch-in-item events**     | The item body's direct branch legs carry their own handlers: the branch mounts per item (per-item × per-mount legs, else legs add a per-item leg tracker), dispatch rides the leg fire fns                                     | M27   |
| **Nested-list events**        | A keyed inner `For` on the item body mounts per OUTER item on the item's own list table: the inner binds re-apply per replay pass, the inner handlers attach per fresh inner item, dispatch rides index-pair fire fns          | M28   |
| **Branch-mount fill coordination** | A fill for an outlet inside the CHILD's own branch mounts at branch-mount time through a `BranchFill` callback the use site passes on the props channel; statics only — parent-reactive fill content keeps one precise denial | M29   |
| **Reactive fill values**    | The state-carrying protocol: a text bind in a branch-mount fill admits — the parent evaluates its own bind and delivers the value through per-outlet mirrors, the child's value tick re-applies it on every mount and delivery | M31   |
| **Attribute fill binds**    | The attribute lift: an attribute bind in a branch-mount fill admits — the evaluated value crosses the same values channel and the callback writes it under the bind's key; class/style binds and events keep one precise denial | M32   |
| **Class fill binds**        | The class lift: a class bind in a branch-mount fill admits — the evaluated name crosses the same values channel and the callback writes it on the fill hole; whole-style binds and events keep one precise denial | M33   |
| **Style fill binds**        | The style lift: a style-prop bind in a branch-mount fill admits — the evaluated value crosses the same values channel and the callback writes it under the walk-derived prop id (`set_style_dyn`); events keep one precise denial | M34   |
| **Whole-style fill binds**  | The whole-style delivery protocol: a whole-object style bind (`style={expr}` — one string-typed expression carrying the whole style) in a branch-mount fill admits — the value IS the style text (§8.1), it crosses the same values channel as `FillVal::Str` and the callback applies it wholesale (`set_style_str`, the spelling the whole-style run arm writes); events keep one precise denial | M35   |
| **Fill events**              | The event lift: an event handler (`onClick={…}` / `@click="…"`) in a branch-mount fill admits — the callback attaches the parent-owned record through the record channel keyed per branch mount (`attach_forward` on the mounted fill, the parent's `HandlerId` as compile-time data), dispatch resolves through `forward` and rides the parent's fire fn; refs keep one precise denial | M40   |
| **Fill html**                | The html lift: a raw-html bind (`innerHTML={…}` / `v-html`) in a branch-mount fill admits — the value IS the html text (§6.2), it crosses the same values channel as `FillVal::Str` (the whole-style spelling, ADR-0049) and the callback applies it wholesale (`Fragment::set_html`, the spelling the html run arm writes; the profile tier was decided at admission — web lints LIG-W105, layout keeps LIG-E117); refs keep one precise denial | M47   |
| **Branch-leg fill refs**   | The branch-leg receiver: a `ref={local}` in the branch-mount fill of a use ON a branch leg admits — the mounting arm's leg walk pulls the capture guarded on the `Option` instance (the M25 spelling) right after the child's build, and the delivery arm re-pulls after each flush; per-item shapes (a list body, a branch-in-item leg, a deeper item subtree) keep one precise denial | M49   |
| **Item-slot fill refs**    | The item-slot receiver: a `ref={local}` in the branch-mount fill of a LIST-BODY use admits — the M13 store gains its ref contract (a per-item `Vec<Option<NodeId>>` per use site), the reconcile's mirrors keep it in lockstep with the instance store (insert pulls at mount, move repositions with the instance, remove drops the entry), and the replay re-pulls per reconcile; deeper per-item shapes (a branch-in-item leg, a nested item subtree) keep one precise denial | M50   |
| **Nested item-slot fill refs** | The nested item-slot receiver: a `ref={local}` in the branch-mount fill of a NESTED list-body use admits — the M13 store squared (`Vec<Vec<Option<Child>>>`, outer index × inner index) gains its ref contract (`Vec<Vec<Option<NodeId>>>`), the outer reconcile's plan ops mirror the outer dimension, the inner reconcile takes the per-outer-item slices as params (the M27 plumbing), and the inner replay re-pulls per inner item; a branch-in-item leg and a cube-deeper item subtree keep one precise denial each | M51   |
| **Branch-in-item components** | The branch-in-item lift: a component use on each leg of an item branch mounts per item × per mount through the item replay's branch arm — the flip builds + attaches + stores (the M10 rebuild spelling, per item), the transition disposes both legs' instances, the keyed plan mirrors the per-item × per-mount stores WITHOUT building, and the per-item props re-apply per replay pass; state-reading props, reactive fills, slot composition, leg-of-leg subtrees, and the fill-ref receiver keep one precise denial each | M52   |
| **Cube-list events**         | A keyed `For` on the NESTED list body mounts per INNER item on the li's own list table: the L3 binds re-apply per replay pass with all three items substituted, the L3 handlers attach per fresh inner-inner item, dispatch rides index-triple fire fns | M30   |
| **Quad-list events**         | A keyed `For` on the DOUBLY-NESTED list body mounts per CUBE item on the div's own list table: the L4 binds re-apply per replay pass with all four items substituted, the L4 handlers attach per fresh inner-inner-inner item, dispatch rides index-quad fire fns | M36   |
| **Penta-list events**        | A keyed `For` on the QUADRUPLY-NESTED list body mounts per QUAD item on the p's own list table: the L5 binds re-apply per replay pass with all five items substituted, the L5 handlers attach per fresh inner-inner-inner-inner item, dispatch rides index-quint fire fns | M37   |
| **Hexa-list events**         | A keyed `For` on the QUINTUPLY-NESTED list body mounts per PENTA item on the section's own list table: the L6 binds re-apply per replay pass with all six items substituted, the L6 handlers attach per fresh inner-inner-inner-inner-inner item, dispatch rides index-hexa fire fns | M38   |
| **Hepta-list events**        | A keyed `For` on the SEXTUPLY-NESTED list body mounts per HEXA item on the span's own list table: the L7 binds re-apply per replay pass with all seven items substituted, the L7 handlers attach per fresh inner-inner-inner-inner-inner-inner item, dispatch rides index-hepta fire fns | M39   |
| **Octo-list events**         | A keyed `For` on the SEPTUPLY-NESTED list body mounts per HEPTA item on the b's own list table: the L8 binds re-apply per replay pass with all eight items substituted, the L8 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-oct fire fns | M41   |
| **Nono-list events**        | A keyed `For` on the OCTUPLY-NESTED list body mounts per OCTO item on the i's own list table: the L9 binds re-apply per replay pass with all nine items substituted, the L9 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-non fire fns | M42   |
| **Dec-list events**          | A keyed `For` on the NONUPLY-NESTED list body mounts per NONO item on the em's own list table: the L10 binds re-apply per replay pass with all ten items substituted, the L10 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-dec fire fns | M43   |
| **Undec-list events**        | A keyed `For` on the DECUPLY-NESTED list body mounts per DEC item on the u's own list table: the L11 binds re-apply per replay pass with all eleven items substituted, the L11 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-undec fire fns | M44   |
| **Dodec-list events**        | A keyed `For` on the UNDECUPLY-NESTED list body mounts per UNDEC item on the u's own list table: the L12 binds re-apply per replay pass with all twelve items substituted, the L12 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-dodec fire fns | M45   |
| **Tredec-list events**       | A keyed `For` on the DODECUPLY-NESTED list body mounts per DODEC item on the u's own list table: the L13 binds re-apply per replay pass with all thirteen items substituted, the L13 handlers attach per fresh inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item, dispatch rides index-tredec fire fns | M46   |

Every component use's root attaches at its use hole exactly once per mount, in every ownership
shape. **The boundary stays honest**: handlers deeper than the per-item surface — the legs' own
subtrees and the nested bodies' own branches — still deny with the precise
code.

## The no_std runtime

`#![no_std]` + alloc, `forbid(unsafe_code)`: `Copy` node handles, an object-safe `Host` commit
stream, LIS-stable keyed list diffs, a const-scheduled flush loop. CI proves bare-metal builds
for `thumbv7em-none-eabihf` and `aarch64-unknown-none-softfloat`.

**The mount seam (M20/M21)** — one consumer impl, one handle:

| Piece                    | Contract                                                                                                               |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| `ComponentUnit`          | The `Reactions` supertrait + the root-fragment accessor — the generated unit implements it                             |
| `Mounted::mount`         | Attaches the unit at its hole                                                                                          |
| `Mounted::update`        | The save-tick                                                                                                          |
| `Mounted::flush`         | The bare tick                                                                                                          |
| `Mounted::flush_checked` | The checked tick: LIG-E401 as a typed `CycleError` carrying the pass cap — failure as data for `panic = "abort"` hosts |
| `Mounted::dispose`       | Total recursive LIFO teardown — the host sees one `destroy` per node the build created                                 |
| `ComponentRegistry`      | The `dyn` scene store (ADR-0038): mounted units boxed behind the trait, keyed by never-reused `CompId`s — `mount`/`update`/`flush`/`flush_all` (fail-closed in id order)/`dispose`/`dispose_all` drive the same checked lifecycle per unit and per scene |

```sh
cargo run -p compile-clean --example host_mount         # mount → save-tick → checked dispatch → dispose, + the typed LIG-E401 failure paths (tick AND dispatch)
cargo run -p compile-clean --example component_registry # two units mounted into one registry — per-id ticks, the scene tick, the balanced scene teardown
```

Generated units are plain Rust on `lig_runtime`'s prelude: a component struct with state fields,
generated setters as the **only** write path, a const `Schedule`, static template tables, and
`build`/`fire_*` entry points — the committed unit lives at `fixtures/generated/counter.rs`,
walked line by line in [docs/appendix-a.md](docs/appendix-a.md).

## Embedding: the session API

The CLI drives this API; embedders get the same contracts. Every seam is observable, typed in
its failures, and fail-closed:

| Seam                          | What it does                                                                                                                                             |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Session::compile(Profile)`   | The digest-gated pass; build-order cycles surface as `LIG-E020` denials, never hangs                                                                     |
| `Session::sync`               | Diffs a fresh source snapshot into added/edited/removed, with keep-roots for explicit inputs — the exact tick `lig watch` runs                           |
| `Session::compile_with`       | Hands every stage's outcome + own wall clock to a caller-owned `SessionObserver`, 1:1 with the tracing spans (measured ≈ 0.2 % over the unobserved pass) |
| `Session::emit_to`            | One-call, fail-closed emission into any `ArtifactSink` — a denied pass (BR-1) never reaches the sink; `Profile::name` carries the ledger spelling        |
| `Session::tick` / `tick_with` | The whole watch loop as one call: snapshot diff → digest-gated compile → fail-closed emit; the emptied-session prune policy is pinned                    |
| `ArtifactSink`                | The emission target as a seam: atomic `FsSink` (`dist/`), in-memory `MemSink`, or your own — byte-for-byte identical across sinks                        |

Failures are typed miette diagnostics with help-text — `EmitError` (`ligature::emit`),
`CodegenFailure` (`ligature::codegen`), and `lower_source` denies unsupported extensions with
one precise reason. Stages walk named `tracing` spans:
`session_compile` / `lower` / `admit` / `codegen` / `emit`.

```rust
use lig_admission::Profile;
use lig_incremental::Session;

let mut session = Session::new();
session.set_source(&path, source_text);
let report = session.compile(Profile::Layout);

let unit = session.unit(&path).expect("registered source");
assert!(unit.admitted, "denied: {:?}", unit.diagnostics);
```

Runnable consumer examples (`crates/lig-incremental/examples`) — no `dist/` touched:

| Example (`cargo run -p lig-incremental --example …`) | Shows                                                                                         |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `compile_and_emit`                                   | cold pass → memo reuse → digest-gated emit → the generated unit                               |
| `render_denial`                                      | a LIG-E114 denial rendered with its fix and catalog URL                                       |
| `composed_events`                                    | M17: a handler on a list body inside a branch — and the zone that still denies                |
| `composed_content`                                   | M18: a handler + an outlet on a composed _content_ list body — and the zone that still denies |

The per-item dispatch walkthroughs (`tests/compile-clean/examples`) — the committed
conformance units built on the mock host, no `dist/` touched:

| Example (`cargo run -p compile-clean --example …`)   | Shows                                                                                         |
| ---------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| `for_event_item_branch`                              | M27: branch-in-item legs mounting and dispatching per item                                    |
| `for_event_nested`                                   | M28: nested-list legs mounting per outer item and dispatching per pair                        |
| `for_event_cube`                                     | M30: cube-list legs mounting per inner item and dispatching per triple                        |
| `for_event_quad`                                     | M36: quad-list legs mounting per cube item and dispatching per quad                           |
| `for_event_penta`                                    | M37: penta-list legs mounting per quad item and dispatching per quint                         |
| `for_event_hexa`                                     | M38: hexa-list legs mounting per penta item and dispatching per hexa                          |
| `for_event_hepta`                                    | M39: hepta-list legs mounting per hexa item and dispatching per hepta                         |
| `for_event_octo`                                     | M41: octo-list legs mounting per hepta item and dispatching per octo                          |
| `for_event_nono`                                     | M42: nono-list legs mounting per octo item and dispatching per nono                           |
| `for_event_dec`                                      | M43: dec-list legs mounting per nono item and dispatching per dec                             |
| `for_event_undec`                                    | M44: undec-list legs mounting per dec item and dispatching per undec                          |
| `for_event_dodec`                                    | M45: dodec-list legs mounting per undec item and dispatching per dodec                        |
| `for_event_tredec`                                   | M46: tredec-list legs mounting per dodec item and dispatching per tredec                      |
| `branch_fill_child`                                  | M29: a fill for a child's branch-internal outlet mounting per branch through the callback     |
| `per_mount_fill_refs`                                | M25: a branch-mounted use's fill refs capturing per mount through the leg walk                 |
| `per_mount_nested_fill_refs`                         | M26: nested slot content's refs capturing through the recursive capture walk                   |
| `branch_fill_reactive`                               | M31: a text bind in the fill delivered through the values channel, re-applied per mount and delivery |
| `branch_fill_attr`                                   | M32: an attribute bind in the fill delivered as `FillVal::Num` and written under its key      |
| `branch_fill_class`                                  | M33: a class bind in the fill delivered as `FillVal::Str` and written on the fill hole        |
| `branch_fill_style`                                  | M34: a style-prop bind in the fill delivered as `FillVal::Str` and written under its prop id  |
| `branch_fill_whole_style`                            | M35: a whole-style bind in the fill delivered as `FillVal::Str` and applied wholesale (`set_style_str`) |
| `branch_fill_event`                                  | M40: an event in the fill attached through the record channel and dispatched through the parent's fire fn |
| `branch_fill_html`                                   | M47: an html bind in the fill delivered as `FillVal::Str` and applied wholesale (`set_html`) |
| `branch_fill_ref`                                    | M48: a ref in the fill recorded on the fill fragment and pulled into the parent's field (build + prop-pass) |
| `branch_leg_fill_ref`                                | M49: a ref in the fill of a use ON a branch leg pulled per mount through the mounting arm's leg walk (and the delivery arm's re-pull) |
| `item_fill_ref`                                      | M50: a ref in the fill of a LIST-BODY use pulled per item through the M13 store's mirrors (insert/move/remove) and the replay's re-pull |
| `item_branch_component`                              | M52: a use on each leg of an item branch mounting per item × per mount through the flip helpers (build / dispose / replay) |
| `mem_sink`                                           | the full artifact set emitted into memory                                                     |
| `watch_sync`                                         | `Session::sync`: a watch tick's added/edited/removed diff                                     |
| `observed_pass`                                      | M19: per-stage outcomes and wall clocks as events                                             |
| `custom_sink`                                        | M19: a consumer-implemented content-addressed sink + fail-closed emit                         |
| `watch_tick`                                         | M23: sync → compile → fail-closed emission as **one** call, refusals included                 |

## Maps & diagnostics

- **Recorded, never scanned (M22).** The emitter records the `IrLink { ir_ordinal,
  generated_offset }` table post-unparse and fails on its own missing markers
  (`CodegenError::LinkTable`); the `IR→Rust` map is built from recorded offsets. A drifted
  offset fails as the typed `SourceMapError` (`ligature::sourcemap`) at both `ir_to_rust` and
  `verify`.
- **Chained VLQ maps** attribute every generated position back to source, per reaction arm,
  with IR node names in `names[]`.
- **The resolver is a library (M24).** `lig_sourcemap::resolve` turns a generated 0-based
  position into a typed `ResolvedPosition` — source, line, col, IR label — with the miss as
  `SourceMapError::Unmapped`. `lig resolve` delegates to it. The consumer policy the M24 report
  named is promoted: `resolve_nearest` resolves the position or the closest token before it
  (generation order, fail-closed before the map's first token).
- **The catalog is embedded.** 15 diagnostic docs under [docs/errors/](docs/errors/);
  `lig explain <code>` serves the long-form help with the fix.

```sh
cargo run -p lig-sourcemap --example link_table        # the recorded table → chained maps → typed failure
cargo run -p lig-sourcemap --example resolve_position  # generated positions resolved back to source
```

## Hot patches & budgets

- **ThinLink patch protocol.** One patch dylib, an atomically swapped jump table,
  never-`dlclose` semantics; `lig patch-spike` chains two generations through stub thunks and
  enforces save→frame < 1 s — measured **~125–140 ms** on Linux and macOS. Unix-only `dlopen`;
  `lig doctor` reports it unavailable on Windows. The host bridge (ADR-0038) lands the protocol
  on the mounted half: `hot_dispatch` is the safepoint at the generated `fire_N` glue's shape,
  and `HotSurface<C>` mounts a component whose every dispatch rides the newest committed table —
  no remount, no state loss (`cargo run -p lig-patch --example hot_surface` walks it with a
  fully-spelled custom `Host`).
- **Budgets.** [budgets.toml](docs/benchmarks/budgets.toml) pins one ceiling per workload, each
  with ≥ 5× headroom over the recorded reference median; `lig budgets` enforces them in release
  mode in CI.

## Status & milestones

> [!NOTE]
> **Research toolchain at 1.4.0.** View IR schema **v5**; MSRV **1.97**, edition **2024**,
> toolchain pinned at **1.99.1**. CI runs on Linux and macOS. The release workflow publishes
> changelogs, not crates — build from source.

The compiled subset is **deliberately small**: constructs outside the contract — events in the
branch legs' subtrees, callback calls, raw DOM access — deny with a precise
code rather than mis-compile (events on the list body, its direct branch legs, and nested list
bodies admit: M15 through M46).

| Milestone | Delivered                                                    | Report                       |
| --------- | ------------------------------------------------------------ | ---------------------------- |
| M12       | Template refs on the Vue leg                                 | [report](docs/m12/REPORT.md) |
| M13       | Per-item instance identity in keyed lists                    | [report](docs/m13/REPORT.md) |
| M14       | Per-item slot assembly through the replay                    | [report](docs/m14/REPORT.md) |
| M15       | Per-item event dispatch (index-addressed fire fns)           | [report](docs/m15/REPORT.md) |
| M16       | Consumer surface: examples, tracing spans, typed `EmitError` | [report](docs/m16/REPORT.md) |
| M17       | Composed-list events (branch/slot-owned bodies)              | [report](docs/m17/REPORT.md) |
| M18       | Composed-content owner-direct lift + typed `CodegenFailure`  | [report](docs/m18/REPORT.md) |
| M19       | Session observer + one-call fail-closed emission             | [report](docs/m19/REPORT.md) |
| M20       | The component-mount seam (`ComponentUnit` / `Mounted`)       | [report](docs/m20/REPORT.md) |
| M21       | The checked flush (`CycleError`, failure as data)            | [report](docs/m21/REPORT.md) |
| M22       | The recorded link table (no text scanning)                   | [report](docs/m22/REPORT.md) |
| M23       | The watch-tick seam (`Session::tick`)                        | [report](docs/m23/REPORT.md) |
| M24       | The library position resolver                                | [report](docs/m24/REPORT.md) |
| M25       | Per-mount fill refs (the ref-composed guard)                 | [report](docs/m25/REPORT.md) |
| M26       | The mount walk's recursive capture walk (nested fill refs)   | [report](docs/m26/REPORT.md) |
| M27       | Branch-in-item events (per-item × per-mount legs)            | [report](docs/m27/REPORT.md) |
| M28       | Nested-list events (per-item × per-item legs)                | [report](docs/m28/REPORT.md) |
| M29       | Branch-mount fill coordination (child-branch outlet fills)   | [report](docs/m29/REPORT.md) |
| M30       | Cube-list events (per-item × per-item × per-item legs)       | [report](docs/m30/REPORT.md) |
| M31       | The state-carrying branch-fill protocol (reactive branch-mount fills) | [report](docs/m31/REPORT.md) |
| M32       | The attribute lift for branch-fill content (attribute binds) | [report](docs/m32/REPORT.md) |
| M33       | The class lift for branch-fill content (class binds)         | [report](docs/m33/REPORT.md) |
| M34       | The style lift for branch-fill content (style-prop binds)    | [report](docs/m34/REPORT.md) |
| M35       | The whole-style delivery protocol (whole-object style binds) | [report](docs/m35/REPORT.md) |
| M36       | Per-item⁴ lists (the quadruply-nested zone lifts)            | [report](docs/m36/REPORT.md) |
| M37       | Per-item⁵ lists (the quintuply-nested zone lifts)            | [report](docs/m37/REPORT.md) |
| M38       | Per-item⁶ lists (the sextuply-nested zone lifts)             | [report](docs/m38/REPORT.md) |
| M39       | Per-item⁷ lists (the septuply-nested zone lifts)             | [report](docs/m39/REPORT.md) |
| M40       | The event lift for branch-fill content (the record channel keyed per branch mount) | [report](docs/m40/REPORT.md) |
| M41       | Per-item⁸ lists (the octuply-nested zone lifts)              | [report](docs/m41/REPORT.md) |
| M42       | Per-item⁹ lists (the nonuply-nested zone lifts)              | [report](docs/m42/REPORT.md) |
| M43       | Per-item¹⁰ lists (the decuply-nested zone lifts)             | [report](docs/m43/REPORT.md) |
| M44       | Per-item¹¹ lists (the undecuply-nested zone lifts)           | [report](docs/m44/REPORT.md) |
| M45       | Per-item¹² lists (the dodecuply-nested zone lifts)           | [report](docs/m45/REPORT.md) |
| M46       | Per-item¹³ lists (the tredecuply-nested zone lifts)           | [report](docs/m46/REPORT.md) |
| M47       | The html lift for branch-fill content (delivered html applied through `set_html`) | [report](docs/m47/REPORT.md) |
| M48       | The ref lift for branch-fill content (the parent-state channel: the capture mirror + the parent's own pull) | [report](docs/m48/REPORT.md) |
| M49       | The branch-leg receiver of the parent-state channel (per-mount fill refs pulled through the mounting arm) | [report](docs/m49/REPORT.md) |
| M50       | The item-slot receiver of the parent-state channel (per-item fill refs pulled through the M13 store's mirrors) | [report](docs/m50/REPORT.md) |
| M51       | The nested item-slot receiver of the parent-state channel (per-item² fill refs pulled through the squared M13 store and the inner replay's mirrors) | [report](docs/m51/REPORT.md) |
| M52       | The branch-in-item component lift (per-item × per-mount instance stores through the item replay's branch arm) | [report](docs/m52/REPORT.md) |
| M53       | The branch-in-item leg's fill-ref receiver (a ref in a leg use's branch-fill pulled per item × per mount through the item replay's branch arm and the keyed plan's no-pull mirrors) | [report](docs/m53/REPORT.md) |
| M54       | The branch-in-item leg's fill-ref receiver on a COMPOSED list body (a ref in a leg use's branch-fill on a list-in-branch body pulled per item × per mount through the composed reconcile's `&mut Vec` ref param, the keyed plan's no-pull mirrors, and the shared `apply_item_f` flip arm) | [report](docs/m54/REPORT.md) |
| M55       | The branch-in-item slot outlet (a `<Slot>` on a For body's branch leg mounting its own fallback onto the leg fragment per item × per mount through the flip's `branch_slot_build` helper, the replay's `branch_slot_replay`, and the branch unmount's teardown recursion) | [report](docs/m55/REPORT.md) |

M0–M11 (the frontends, IR, admission, codegen, runtime, slots and branch assembly) are covered
by the reports below and the [composition table](#what-composes).

## Learn more

- [Milestone reports](docs/m0/REPORT.md) — `docs/m0/` through `docs/m54/`: what each milestone delivered and measured
- [docs/appendix-a.md](docs/appendix-a.md) — the annotated generated unit every gate pins
- [Admission rules](docs/admission/rules.md) — the Deny/Lint/Allow table · the [15-doc diagnostic catalog](docs/errors/)
- [fixtures/README.md](fixtures/README.md) — the conformance contract both frontends must satisfy
- Benchmarks: [budgets.toml](docs/benchmarks/budgets.toml) · [save-to-frame.md](docs/benchmarks/save-to-frame.md) (patch numbers) · [oxc-vs-swc.md](docs/benchmarks/oxc-vs-swc.md) (the parser re-benchmark)
- [CHANGELOG.md](CHANGELOG.md) — git-cliff-generated release notes

<details><summary><b>Architecture decision records (docs/adr/)</b></summary>

**Foundations**

| ADR                                               | Decision                  |
| ------------------------------------------------- | ------------------------- |
| [0012](docs/adr/0012-msrv-and-dependency-pins.md) | MSRV and dependency pins  |
| 0014                                              | The Vue frontend          |
| 0015                                              | Incremental sessions      |
| 0016                                              | The ThinLink patch engine |
| 0017                                              | Budgets and no_std        |

**Slots & composition**

| ADR  | Decision                                    |
| ---- | ------------------------------------------- |
| 0020 | Dynamic slot content                        |
| 0021 | Structural slot content                     |
| 0022 | Component-in-content and nested outlets     |
| 0023 | Per-mount identity and branch-time assembly |
| 0024 | The else leg                                |
| 0025 | Template refs on the Vue leg                |
| 0026 | Per-item instance identity                  |
| 0027 | Per-item slot assembly                      |
| 0028 | Per-item event dispatch                     |
| 0030 | Composed-list events                        |
| 0031 | The composed-content owner-direct lift      |
| 0039 | The per-mount fill refs                     |
| 0040 | The mount walk's recursive capture walk     |
| 0042 | Nested-list events                          |
| 0043 | The branch-mount fill coordination          |
| 0044 | The per-item cube lists                     |
| 0045 | The state-carrying branch-fill protocol     |
| 0046 | The attribute lift for branch-fill content  |
| 0047 | The class lift for branch-fill content      |
| 0048 | The style lift for branch-fill content      |
| 0049 | The whole-style delivery protocol            |
| [0054](docs/adr/0054-m40-the-branch-fill-event-record-channel.md) | The branch-fill event record channel         |
| 0050 | Per-item⁴ lists (the quadruply-nested zone)  |
| 0051 | Per-item⁵ lists (the quintuply-nested zone)  |
| 0052 | Per-item⁶ lists (the sextuply-nested zone)   |
| 0053 | Per-item⁷ lists (the septuply-nested zone)   |
| [0055](docs/adr/0055-m41-per-item-octo-lists.md) | Per-item⁸ lists (the octuply-nested zone)    |
| [0056](docs/adr/0056-m42-per-item-nono-lists.md) | Per-item⁹ lists (the nonuply-nested zone)    |
| [0057](docs/adr/0057-m43-per-item-dec-lists.md) | Per-item¹⁰ lists (the decuply-nested zone)   |
| [0058](docs/adr/0058-m44-per-item-undec-lists.md) | Per-item¹¹ lists (the undecuply-nested zone) |
| [0059](docs/adr/0059-m45-per-item-dodec-lists.md) | Per-item¹² lists (the dodecuply-nested zone) |
| [0060](docs/adr/0060-m46-per-item-tredec-lists.md) | Per-item¹³ lists (the tredecuply-nested zone) |
| [0061](docs/adr/0061-m47-the-html-branch-fill-lift.md) | The html lift for branch-fill content        |
| [0062](docs/adr/0062-m48-the-ref-branch-fill-lift.md) | The ref lift for branch-fill content         |
| [0063](docs/adr/0063-m49-the-branch-leg-ref-receiver.md) | The branch-leg receiver of the parent-state channel |
| [0064](docs/adr/0064-m50-the-item-slot-receiver.md) | The item-slot receiver of the parent-state channel |
| [0065](docs/adr/0065-m51-the-nested-item-slot-receiver.md) | The nested item-slot receiver of the parent-state channel |
| [0066](docs/adr/0066-m52-the-branch-in-item-component-lift.md) | The branch-in-item component lift |
| [0067](docs/adr/0067-m53-the-branch-in-item-leg-fill-ref-receiver.md) | The branch-in-item leg's fill-ref receiver |

**Consumer & sessions**

| ADR  | Decision                                        |
| ---- | ----------------------------------------------- |
| 0029 | The consumer surface                            |
| 0032 | The session-observer and session-emission seams |
| 0036 | The watch-tick seam                             |

**Runtime & maps**

| ADR  | Decision                      |
| ---- | ----------------------------- |
| 0033 | The component-mount seam      |
| 0034 | The checked flush seam        |
| 0035 | The recorded link table       |
| 0037 | The library position resolver |
| 0038 | The component registry and the patch host bridge |

</details>

---

<div align="center">
  <sub>Licensed under MIT OR Apache-2.0 · Two frontends, one byte-identical contract · Fail-closed, end to end · Every claim is a CI gate</sub>
</div>
