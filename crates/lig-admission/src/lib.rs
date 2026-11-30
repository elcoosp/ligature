//! Admission (D-6, §6.5): the Deny / Lint / Allow ladder over a lowered View
//! IR module. Admission is a **query over the IR** — every construct lands in
//! exactly one tier; the rule table (`docs/admission/rules.md`) is the source
//! of truth and each row links its allow/deny fixtures (V.6/V.7 policy).
//!
//! Fail-closed (BR-1): any Deny-tier diagnostic means zero output downstream.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod rules;

use lig_core::diagnostic::{LigDiagnostic, Severity};
use lig_ir::ViewModule;
use lig_ir::expr::Expr;
use lig_ir::fragment::{DynamicKind, FragmentIr, StateKind};

/// The host style profile (§8.2): tiering context for host-dependent
/// constructs (`v-html` is a Lint on web-capable hosts, a Deny on
/// layout-only profiles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Profile {
    /// Layout-only profile (taffy): no DOM primitives.
    #[default]
    Layout,
    /// Web-capable host: rich commit stream (html, focus, clipboard).
    Web,
}

impl Profile {
    /// The ledger name the profile rides (`taffy` | `web`): the
    /// `build-state.json` / `manifest.toml` profile field, the CLI flag
    /// value, and the emission seam all share this one mapping — it lives
    /// in the library, not in a per-consumer match. These exact strings
    /// are load-bearing: the digest gate keys the recorded build state on
    /// them.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Layout => "taffy",
            Self::Web => "web",
        }
    }
}

/// The result of admitting one module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdmissionReport {
    /// Deny diagnostics (severity Error) and Lint diagnostics (Warning).
    pub diagnostics: Vec<LigDiagnostic>,
    /// Constructs inside the compiled subset (Allow tier) — reported for
    /// `lig check` summaries.
    pub allowed: usize,
}

impl AdmissionReport {
    /// Whether the module is admitted (no Deny diagnostics — BR-1).
    #[must_use]
    pub fn is_admitted(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }

    /// Deny diagnostics.
    pub fn denies(&self) -> impl Iterator<Item = &LigDiagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
    }

    /// Lint diagnostics.
    pub fn lints(&self) -> impl Iterator<Item = &LigDiagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
    }

    /// `--deny=warn` (§12.1): promote every Lint to a Deny.
    #[must_use]
    pub fn with_lints_denied(mut self) -> Self {
        for d in &mut self.diagnostics {
            if d.severity == Severity::Warning {
                d.severity = Severity::Error;
            }
        }
        self
    }
}

/// Admit one lowered module under `profile`.
#[must_use]
pub fn admit(module: &ViewModule, profile: Profile) -> AdmissionReport {
    let mut report = AdmissionReport::default();
    // 1. Lowering-time Lints (spread W101, style objects W102) re-rendered
    //    with their spans — they carry concrete source ranges.
    for note in &module.lints {
        report
            .diagnostics
            .push(lint(&note.code, note.message.clone(), note.start, note.end));
    }
    // 2. Expression-forest lints: `native("…")` is the documented escape
    //    hatch — lowered, Lint-tagged, opaque to the optimizer (§6.5).
    for (idx, expr) in module.exprs.as_slice().iter().enumerate() {
        if let Expr::Native(_) = expr {
            let sp = module.exprs.span_of(lig_core::id::ExprId::new(idx as u32));
            report.diagnostics.push(lint(
                "LIG-W104",
                "native(…) is inline Rust — you own it, the compiler does not (§6.5)".to_string(),
                sp.start,
                sp.end,
            ));
        }
    }
    // 3. Per-fragment walks. The For-chain walk roots precompute: a For
    //    hanging on a For body never fires its own E118 walk (each chain is
    //    walked exactly once from its top — M28).
    let for_body_ids: std::collections::HashSet<u32> = module
        .fragments
        .iter()
        .flat_map(|f| f.dynamics.iter())
        .filter_map(|d| match &d.kind {
            DynamicKind::For(for_ir) => Some(for_ir.body.get()),
            _ => None,
        })
        .collect();
    for (idx, frag) in module.fragments.iter().enumerate() {
        admit_fragment(
            module,
            frag,
            u32::try_from(idx).expect("fragment index overflow"),
            profile,
            &for_body_ids,
            &mut report,
        );
    }
    // 4. Deep prop chains (§6.5 Lint): prop reads through ≥2 field hops in
    //    any lowered expression (first hit wins; spans are per-expression).
    for (idx, expr) in module.exprs.as_slice().iter().enumerate() {
        if chain_depth_on_props(module, expr) >= 2 {
            let sp = module.exprs.span_of(lig_core::id::ExprId::new(idx as u32));
            report.diagnostics.push(lint(
                "LIG-W103",
                "deep prop chain in a view expression — flatten it in a memo for cheaper updates"
                    .to_string(),
                sp.start,
                sp.end,
            ));
            break; // one lint per module is enough to point at the pattern
        }
    }
    report.allowed = count_allowed(module);
    report
}

fn admit_fragment(
    module: &ViewModule,
    frag: &FragmentIr,
    frag_id: u32,
    profile: Profile,
    for_body_ids: &std::collections::HashSet<u32>,
    report: &mut AdmissionReport,
) {
    for d in &frag.dynamics {
        let (start, end) = d.span;
        match &d.kind {
            DynamicKind::Html => {
                // v-html class constructs: tiered by host profile (§6.2).
                match profile {
                    Profile::Web => report.diagnostics.push(lint(
                        "LIG-W105",
                        "raw HTML content — sandbox the source before it reaches user data"
                            .to_string(),
                        start,
                        end,
                    )),
                    Profile::Layout => {
                        let mut diag = LigDiagnostic::error(
                            "LIG-E117",
                            "raw HTML is denied on layout-only profiles (no DOM primitive to render it)",
                            lig_core::span::Span::new(start, end),
                        );
                        diag.help = Some(
                            "render text via {expr}, or use the web profile for HTML-capable hosts"
                                .into(),
                        );
                        report.diagnostics.push(diag);
                    }
                }
            }
            // LIG-E118, M15+M17+M27+M28+M30+M36: an event handler DIRECTLY on a
            // For body admits — per-item dispatch rides the keyed
            // instance machinery (M13's per-item stores, the per-item
            // replay, index-addressed fire fns), and since M17 the
            // composed reconcile's insert arms attach through ANY
            // receiver, so a branch- or slot-owned body admits its own
            // handlers too. Since M27 the body's DIRECT If legs admit
            // their own handlers as well (per-item × per-mount: the
            // branch mounts per item inside the replay and the leg's
            // handler attaches at the mount). Since M28 the body's
            // DIRECT nested list bodies admit their own handlers too
            // (per-item × per-item: the inner list mounts per outer
            // item inside the replay and the inner handler attaches per
            // fresh inner item). Since M30 the nested bodies' DIRECT
            // nested list bodies admit their own handlers as well
            // (per-item³: the L3 list mounts per inner item inside the
            // inner replay and the L3 handler attaches per fresh
            // inner-inner item). Since M36 the doubly-nested bodies' DIRECT
            // nested list bodies admit their own handlers as well
            // (per-item⁴: the L4 list mounts per inner-inner item inside
            // the cube replay and the L4 handler attaches per fresh
            // inner-inner-inner item). Since M37 the quadruply-nested
            // bodies' DIRECT nested list bodies admit their own handlers as
            // well (per-item⁵: the L5 list mounts per inner-inner-inner
            // item inside the quad replay and the L5 handler attaches per
            // fresh inner-inner-inner-inner item). Since M38 the
            // quintuply-nested bodies' DIRECT nested list bodies admit their
            // own handlers as well (per-item⁶: the L6 list mounts per
            // inner-inner-inner-inner item inside the penta replay and the
            // L6 handler attaches per fresh
            // fresh inner-inner-inner-inner-inner item). Since M39 the
            // sextuply-nested bodies' DIRECT nested list bodies admit their
            // own handlers as well (per-item⁷: the L7 list mounts per
            // inner-inner-inner-inner-inner item inside the hexa replay and
            // the L7 handler attaches per fresh
            // fresh inner-inner-inner-inner-inner-inner item). Since M41 the
            // septuply-nested bodies' DIRECT nested list bodies admit their
            // own handlers as well (per-item⁸: the L8 list mounts per
            // inner-inner-inner-inner-inner-inner item inside the hepta
            // replay and the L8 handler attaches per fresh
            // inner-inner-inner-inner-inner-inner-inner item). Since M42 the
            // octuply-nested bodies' DIRECT nested list bodies admit their
            // own handlers as well (per-item⁹: the L9 list mounts per
            // inner-inner-inner-inner-inner-inner-inner item inside the octo
            // replay and the L9 handler attaches per fresh
            // inner-inner-inner-inner-inner-inner-inner-inner item). The SUBTREE
            // keeps the fail-closed discipline: events in the legs' own
            // branches and subtrees, inside the nested bodies' own branches,
            // and in nonuply-nested lists deny with one precise reason at the
            // event's own span. Each For CHAIN is walked exactly once
            // from its top (the guard: a For hanging on a For body never
            // fires its own walk), so the admitted surface is consistent
            // no matter which fragment triggers the walk.
            DynamicKind::For(for_ir) if !for_body_ids.contains(&frag_id) => {
                let mut seen = std::collections::HashSet::new();
                walk_item_body_events(module, for_ir.body, true, false, 0, report, &mut seen);
            }
            _ => {}
        }
    }
}

/// The M15/M17/M27/M28/M30 item-body event walk: events on the For body fragment
/// itself admit (`owner_direct` — direct, composed, or nested, the dispatch
/// machinery addresses items through any receiver); since M27 the events on
/// the body's DIRECT If legs admit too (`in_leg` marks the one-level leg
/// surface — the branch mounts per item inside the per-item replay and the
/// leg's handler attaches at the mount, so the mount arm's reach is exactly
/// the admitted surface); since M28 the body's DIRECT nested list bodies
/// admit their own events too, and since M30 the nested bodies' DIRECT
/// nested list bodies admit theirs, and since M36 the doubly-nested
/// bodies' DIRECT nested list bodies admit theirs, and since M37 the
/// quadruply-nested bodies' DIRECT nested list bodies admit theirs, and
/// since M38 the quintuply-nested bodies' DIRECT nested list bodies admit
/// theirs, and since M39 the sextuply-nested bodies' DIRECT nested list
/// bodies admit theirs, and since M41 the septuply-nested bodies' DIRECT
/// nested list bodies admit theirs, and since M42 the octuply-nested
/// bodies' DIRECT nested list bodies admit theirs, and since M43 the
/// nonuply-nested bodies' DIRECT nested list bodies admit theirs, and since
/// M44 the
/// decuply-nested bodies' DIRECT nested list bodies admit theirs, and since
/// M45 the
/// undecuply-nested bodies' DIRECT nested list bodies admit theirs, and
/// since M46 the
/// dodecuply-nested bodies' DIRECT nested list bodies admit theirs (`nested_depth` marks the
/// For-chain level: 0 = the
/// body, 1 = the M28 nested body, 2 = the M30 doubly-nested body, 3 = the
/// M36 quadruply-nested body, 4 = the M37 quintuply-nested body, 5 = the
/// M38 sextuply-nested body, 6 = the M39 septuply-nested body, 7 = the M41
/// octuply-nested body, 8 = the M42
/// nonuply-nested body, 9 = the M43
/// decuply-nested body, 10 = the M44
/// undecuply-nested body — the dec
/// replay's reach, 11 = the M45
/// dodecuply-nested body — the undec
/// replay's reach, 12 = the M46
/// tredecuply-nested body — the dodec
/// replay's reach;
/// `owner_direct && !in_leg && nested_depth <= 12` is the chain's admitted
/// surface). Everything deeper in
/// the item subtree — the legs' own branches, the nested bodies' own
/// branches, tredecuply-nested lists, slot fallbacks — denies with `LIG-E118` at
/// its own span. `seen` dedups shared sub-fragments.
fn walk_item_body_events(
    module: &ViewModule,
    frag_id: lig_core::id::FragmentId,
    owner_direct: bool,
    in_leg: bool,
    nested_depth: usize,
    report: &mut AdmissionReport,
    seen: &mut std::collections::HashSet<u32>,
) {
    if !seen.insert(frag_id.get()) {
        return;
    }
    let Some(frag) = module.fragments.get(frag_id.get() as usize) else {
        return;
    };
    for d in &frag.dynamics {
        match &d.kind {
            DynamicKind::Event { .. } => {
                if !(owner_direct && (in_leg || nested_depth <= 12)) {
                    let (start, end) = d.span;
                    let mut diag = LigDiagnostic::error(
                        "LIG-E118",
                        "event handlers beyond the list item body, its branch legs, and \
                         tredecuply-nested list bodies are not admitted",
                        lig_core::span::Span::new(start, end),
                    );
                    diag.help = Some(
                        "per-item dispatch covers the body, its legs, and nested lists \
                         twelve levels deep; deeper shapes deny — hoist the handler or \
                         extract a keyed component"
                            .into(),
                    );
                    report.diagnostics.push(diag);
                }
            }
            DynamicKind::If(i) => {
                // M27: the TOP body's direct legs inherit the admitted
                // surface (one level — the mount arm's reach); a leg's own
                // branches and everything below stay denied. M28/M30: a
                // NESTED body's legs stay denied (nested_depth > 0 there —
                // the nested surface is the nested body's own events only),
                // and legs carry no nested surface of their own (structural
                // content inside legs is the M27 denial).
                let leg_direct = owner_direct && !in_leg && nested_depth == 0;
                walk_item_body_events(module, i.then, leg_direct, true, nested_depth, report, seen);
                if let Some(el) = i.else_ {
                    walk_item_body_events(module, el, leg_direct, true, nested_depth, report, seen);
                }
            }
            DynamicKind::For(fo) => {
                // M28/M30/M36/M37/M38/M39/M41/M42/M43/M44/M45/M46: a nested list admits
                // its OWN events along the chain (per-item × per-item — the inner
                // reconcile addresses the item fragment's own list table;
                // per-item³ — the L3 reconcile addresses the inner item
                // fragment's own table; per-item⁴ — the L4 reconcile
                // addresses the cube item fragment's own table; per-item⁵ —
                // the L5 reconcile addresses the quad item fragment's own
                // table; per-item⁶ — the L6 reconcile addresses the penta
                // item fragment's own table; per-item⁷ — the L7 reconcile
                // addresses the hexa item fragment's own table; per-item⁸ —
                // the L8 reconcile addresses the hepta item fragment's own
                // table; per-item⁹ — the L9 reconcile addresses the octo item
                // fragment's own table; per-item¹⁰ — the L10 reconcile
                // addresses the nono item fragment's own table; per-item¹¹ —
                // the L11 reconcile addresses the dec item fragment's own
                // table; per-item¹² — the L12 reconcile addresses the undec
                // item fragment's own table; per-item¹³ — the L13 reconcile
                // addresses the dodec item fragment's own table); everything
                // deeper (tredecuply-nested lists) stays denied, and a For on
                // a leg or fallback carries no chain surface of its own.
                let chain_direct = owner_direct && !in_leg && nested_depth <= 12;
                walk_item_body_events(
                    module,
                    fo.body,
                    chain_direct,
                    in_leg,
                    nested_depth + 1,
                    report,
                    seen,
                );
            }
            DynamicKind::Slot {
                fallback: Some(fb), ..
            } => {
                walk_item_body_events(module, *fb, false, in_leg, nested_depth, report, seen);
            }
            _ => {}
        }
    }
    for &c in &frag.children {
        walk_item_body_events(module, c, false, in_leg, nested_depth, report, seen);
    }
}

/// Number of `Field` hops above a Prop-kind state read (§6.5 W103).
fn chain_depth_on_props(module: &ViewModule, expr: &Expr) -> usize {
    match expr {
        Expr::Field(inner, _) => {
            let base = chain_depth_on_props(module, inner);
            if base > 0 || matches!(**inner, Expr::State(s) if is_prop(module, s)) {
                base + 1
            } else {
                0
            }
        }
        Expr::State(s) if is_prop(module, *s) => 0,
        Expr::Unary(_, inner) => chain_depth_on_props(module, inner),
        Expr::Binary(_, a, b) | Expr::Index(a, b) => {
            chain_depth_on_props(module, a).max(chain_depth_on_props(module, b))
        }
        Expr::Ternary(c, a, b) => chain_depth_on_props(module, c)
            .max(chain_depth_on_props(module, a))
            .max(chain_depth_on_props(module, b)),
        _ => 0,
    }
}

fn is_prop(module: &ViewModule, s: lig_core::id::StrId) -> bool {
    module
        .state_by_name(s)
        .is_some_and(|d| d.kind == StateKind::Prop)
}

fn count_allowed(module: &ViewModule) -> usize {
    // Allow-tier constructs: every dynamic that is not a deny case, every
    // non-native expression.
    let mut n = 0usize;
    for f in &module.fragments {
        for d in &f.dynamics {
            if !matches!(d.kind, DynamicKind::Html) {
                n += 1;
            }
        }
    }
    for e in module.exprs.as_slice() {
        if !matches!(e, Expr::Native(_)) {
            n += 1;
        }
    }
    n
}

fn lint(code: &str, message: String, start: u32, end: u32) -> LigDiagnostic {
    LigDiagnostic::warning(code, message, lig_core::span::Span::new(start, end))
}

#[cfg(test)]
mod tests {
    use super::{AdmissionReport, Profile, admit};
    use lig_core::diagnostic::Severity;
    use lig_ir::ViewModule;

    fn lower(src: &str) -> ViewModule {
        lig_parse_solid::lower_module(src, "fixture.tsx").expect("lowers")
    }

    fn lower_err(src: &str) -> Vec<lig_core::diagnostic::LigDiagnostic> {
        lig_parse_solid::lower_module(src, "fixture.tsx").expect_err("denied at lowering")
    }

    #[test]
    fn clean_module_is_admitted_with_allow_counts() {
        let m = lower(
            "export function A() {\n  const [n, setN] = createSignal(1);\n  return <p>{n()}</p>;\n}\n",
        );
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{:?}", r.diagnostics);
        assert!(r.lints().next().is_none());
        assert!(r.allowed > 0);
    }

    #[test]
    fn profile_names_are_the_load_bearing_ledger_names() {
        // The emission seam writes these into build-state.json and
        // manifest.toml, and the CLI flag spellings match — the mapping is
        // load-bearing, so it is pinned here where it lives.
        assert_eq!(Profile::Layout.name(), "taffy");
        assert_eq!(Profile::Web.name(), "web");
    }

    #[test]
    fn dynamic_style_object_is_a_w102_lint_not_a_deny() {
        let m = lower(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/conformance/dynamic-style/input.solid.tsx"
        )));
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "lint must not deny: {:?}", r.diagnostics);
        assert!(
            r.lints().any(|d| d.code == "LIG-W102"),
            "{:?}",
            r.diagnostics
        );
    }

    #[test]
    fn deny_lints_promotion_turns_warnings_into_errors() {
        let m = lower(
            "export function A() {\n  const [c, setC] = createSignal(\"red\");\n  return <div style={{ color: c() }}>x</div>;\n}\n",
        );
        let promoted = admit(&m, Profile::Layout).with_lints_denied();
        assert!(!promoted.is_admitted(), "--deny=warn promotes lints");
        assert!(
            promoted
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error)
        );
    }

    #[test]
    fn html_is_tiered_by_profile() {
        let src = "export function A() {\n  const [h, setH] = createSignal(\"<b>x</b>\");\n  return <div innerHTML={h()} />;\n}\n";
        let m = lower(src);
        let web = admit(&m, Profile::Web);
        assert!(web.is_admitted());
        assert!(web.lints().any(|d| d.code == "LIG-W105"), "{web:?}");
        let layout = admit(&m, Profile::Layout);
        assert!(!layout.is_admitted());
        assert!(layout.denies().any(|d| d.code == "LIG-E117"));
    }

    #[test]
    fn for_handler_direct_item_body_admits() {
        // M15: an event handler DIRECTLY on a For body admits — per-item
        // dispatch rides the keyed instance machinery (M13's stores + the
        // per-item replay); the v1 denial's premise is gone.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [items, setItems] = createSignal([1, 2]);\n  return (\n    <ul>\n      <For each={items()}>{(n) => <li onClick={() => setItems([n])}>{n}</li>}</For>\n    </ul>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_item_branch_admits() {
        // M27 (per-item × per-mount): an event handler on a branch leg
        // inside the item body admits — the branch mounts PER ITEM inside
        // the replay (the item's own fragment carries the branch slot), the
        // leg's handler attaches at the mount, and dispatch rides the
        // index-addressed fire fns. The branch-in-item zone of the E118
        // discipline lifts with per-item control flow.
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [items, setItems] = createSignal([1, 2]);\n  return (\n    <For each={items()}>\n      {(n) => (\n        <Show when={n > 0}>\n          <li onClick={() => setItems([n])}>{n}</li>\n        </Show>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_item_branch_leg_subtree_is_e118() {
        // M27 boundary: the leg surface is the mount arm's reach — the
        // leg's OWN events admit, a branch nested INSIDE the leg (or any
        // deeper fragment) keeps the fail-closed denial. The boundary
        // moves, it does not disappear.
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [items, setItems] = createSignal([1, 2]);\n  return (\n    <For each={items()}>\n      {(n) => (\n        <Show when={n > 0}>\n          <div>\n            <Show when={n > 1}>\n              <li onClick={() => setItems([n])}>{n}</li>\n            </Show>\n          </div>\n        </Show>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(!r.is_admitted(), "{r:?}");
        let e118: Vec<_> = r.denies().filter(|d| d.code == "LIG-E118").collect();
        assert_eq!(e118.len(), 1, "one precise reason: {r:?}");
    }

    #[test]
    fn for_handler_in_nested_list_admits() {
        // M28 (per-item × per-item): a For inside a For body admits its own
        // item events — the second zone of the E118 foundation follow-up
        // lifts (docs/errors/LIG-E118.md: "events inside nested list bodies
        // (per-item × per-item) … the named foundation follow-up, its own
        // mechanism milestone, not a codegen flag"). The inner list mounts
        // per outer item inside the per-item replay: the inner reconcile
        // addresses the ITEM's own fragment list table (one outer index, one
        // inner index), the inner handler attaches per fresh inner item, and
        // dispatch rides index-pair-addressed fire fns.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[1, 2]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(n) => <li onClick={() => setGroups([[n]])}>{n}</li>}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_nested_list_leg_is_e118() {
        // M28 boundary: the nested-list surface is the inner body's OWN
        // events (one level — the inner reconcile's reach). A branch leg of
        // the NESTED body keeps the fail-closed denial; the boundary moves,
        // it does not disappear.
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[1, 2]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(n) => (\n            <Show when={n > 0}>\n              <li onClick={() => setGroups([[n]])}>{n}</li>\n            </Show>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(!r.is_admitted(), "{r:?}");
        let e118: Vec<_> = r.denies().filter(|d| d.code == "LIG-E118").collect();
        assert_eq!(e118.len(), 1, "one precise reason: {r:?}");
    }

    #[test]
    fn for_handler_in_doubly_nested_list_admits() {
        // M30 (per-item³): a For inside a NESTED list body admits its own
        // item events — the next level of the M28 mechanism lifts (ADR-0043,
        // "Carried gaps unchanged": "Per-item³ lists (doubly-nested — the
        // next level of the M28 mechanism)"). The acceptance line this test
        // pins: the doubly-nested denial lifts and the L3 list mounts per
        // inner item inside the inner replay, the L3 handler attaching per
        // fresh inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[1]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(n) => <li onClick={() => setGroups([[[n]]])}>{n}</li>}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_quadruply_nested_list_admits() {
        // M36 (per-item⁴): a For inside the DOUBLY-NESTED (L3) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m30/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁴ lists (a list on the L3 body) keep the
        // precise E118 denial — … the M27→M28→M30 precedent suggests one
        // level per mechanism milestone" — one level per milestone is
        // exactly this lift: the L4 list mounts per inner-inner item inside
        // the cube replay, the L4 handler attaching per fresh
        // inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[1]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(n) => <li onClick={() => setGroups([[[[n]]]])}>{n}</li>}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_quintuply_nested_list_admits() {
        // M37 (per-item⁵): a For inside the QUADRUPLY-NESTED (L4) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m36/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁵ lists (a list on the L4 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L5 list mounts per inner-inner-inner item inside
        // the quad replay, the L5 handler attaching per fresh
        // inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[1]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(n) => <li onClick={() => setGroups([[[[[n]]]]])}>{n}</li>}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_sextuply_nested_list_admits() {
        // M38 (per-item⁶): a For inside the QUINTUPLY-NESTED (L5) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m37/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁶ lists (a list on the L5 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L6 list mounts per inner-inner-inner-inner item
        // inside the penta replay, the L6 handler attaching per fresh
        // inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[1]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => <li onClick={() => setGroups([[[[[[n]]]]]])}>{n}</li>}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_septuply_nested_list_admits() {
        // M39 (per-item⁷): a For inside the SEXTUPLY-NESTED (L6) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m38/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁷ lists (a list on the L6 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L7 list mounts per
        // inner-inner-inner-inner-inner item inside the hexa replay, the L7
        // handler attaching per fresh
        // inner-inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[1]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(w) => (\n                            <For each={w}>\n                              {(n) => <li onClick={() => setGroups([[[[[[[n]]]]]]])}>{n}</li>}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_octuply_nested_list_admits() {
        // M41 (per-item⁸): a For inside the SEPTUPLY-NESTED (L7) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m40/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁸ lists (a list on the L7 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L8 list mounts per
        // inner-inner-inner-inner-inner-inner item inside the hepta replay,
        // the L8 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[1]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(w) => (\n                            <For each={w}>\n                              {(x) => (\n                                <For each={x}>\n                                  {(n) => <li onClick={() => setGroups([[[[[[[[n]]]]]]]])}>{n}</li>}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_nonuply_nested_list_admits() {
        // M42 (per-item⁹): a For inside the OCTUPLY-NESTED (L8) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m41/REPORT.md, "Remaining gaps /
        // risks"): "Per-item⁹ lists (a list on the L8 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L9 list mounts per
        // inner-inner-inner-inner-inner-inner-inner item inside the octo
        // replay, the L9 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[1]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(w) => (\n                            <For each={w}>\n                              {(x) => (\n                                <For each={x}>\n                                  {(y) => (\n                                    <For each={y}>\n                                      {(n) => <li onClick={() => setGroups([[[[[[[[[n]]]]]]]]])}>{n}</li>}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_decuply_nested_list_admits() {
        // M43 (per-item¹⁰): a For inside the NONUPLY-NESTED (L9) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m42/REPORT.md, "Remaining gaps /
        // risks"): "Per-item¹⁰ lists (a list on the L9 body) keep the precise
        // E118 denial — the next level keeps the one-level-per-milestone
        // recipe (carried, unchanged)" — one level per milestone is exactly
        // this lift: the L10 list mounts per
        // inner-inner-inner-inner-inner-inner-inner-inner item inside the
        // nono replay, the L10 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[[1]]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => (\n                            <For each={n}>\n                              {(w) => (\n                                <For each={w}>\n                                  {(x) => (\n                                    <For each={x}>\n                                      {(y) => (\n                                        <For each={y}>\n                                          {(z) => (\n                                            <li onClick={() => setGroups([[[[[[[[[[n]]]]]]]]]])}>{z}</li>\n                                          )}\n                                        </For>\n                                      )}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_undecuply_nested_list_admits() {
        // M44 (per-item¹¹): a For inside the DECUPLY-NESTED (L10) body admits
        // its own item events — the depth lineage's next level lifts. The
        // plan line this test pins (docs/m43/REPORT.md, "Remaining gaps /
        // risks"): "Per-item¹¹ lists (a list on the L10 body) keep the
        // precise E118 denial — the next level keeps the one-level-per-
        // milestone recipe (carried, unchanged)" — one level per milestone
        // is exactly this lift: the L11 list mounts per
        // inner-inner-inner-inner-inner-inner-inner-inner-inner item inside
        // the dec replay, the L11 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[[[1]]]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => (\n                            <For each={n}>\n                              {(w) => (\n                                <For each={w}>\n                                  {(x) => (\n                                    <For each={x}>\n                                      {(y) => (\n                                        <For each={y}>\n                                          {(z) => (\n                                            <For each={z}>\n                                              {(q) => (\n                                                <li onClick={() => setGroups([[[[[[[[[[[n]]]]]]]]]]])}>{q}</li>\n                                              )}\n                                            </For>\n                                          )}\n                                        </For>\n                                      )}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_dodecuply_nested_list_admits() {
        // M45 (per-item¹²): a For inside the UNDECUPLY-NESTED (L11) body
        // admits its own item events — the depth lineage's next level lifts.
        // The plan line this test pins (docs/m44/REPORT.md, "Remaining gaps /
        // risks"): "Per-item¹² lists (a list on the L11 body) keep the
        // precise E118 denial — the next level keeps the one-level-per-
        // milestone recipe (carried, unchanged)" — one level per milestone
        // is exactly this lift: the L12 list mounts per
        // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner item
        // inside the undec replay, the L12 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
        // item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[[[[1]]]]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => (\n                            <For each={n}>\n                              {(w) => (\n                                <For each={w}>\n                                  {(x) => (\n                                    <For each={x}>\n                                      {(y) => (\n                                        <For each={y}>\n                                          {(z) => (\n                                            <For each={z}>\n                                              {(q) => (\n                                                <For each={q}>\n                                                  {(r) => (\n                                                    <li onClick={() => setGroups([[[[[[[[[[[[n]]]]]]]]]]]])}>{r}</li>\n                                                  )}\n                                                </For>\n                                              )}\n                                            </For>\n                                          )}\n                                        </For>\n                                      )}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_tredecuply_nested_list_admits() {
        // M46 (per-item¹³): a For inside the DODECUPLY-NESTED (L12) body
        // admits its own item events — the depth lineage's next level lifts.
        // The plan line this test pins (docs/m45/REPORT.md, "Remaining gaps /
        // risks"): "Per-item¹³ lists (a list on the L12 body) keep the
        // precise E118 denial — the next level keeps the one-level-per-
        // milestone recipe (carried, unchanged)" — one level per milestone
        // is exactly this lift: the L13 list mounts per
        // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner
        // item inside the dodec replay, the L13 handler attaching per fresh
        // inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-inner-
        // inner item.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[[[[[1]]]]]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => (\n                            <For each={n}>\n                              {(w) => (\n                                <For each={w}>\n                                  {(x) => (\n                                    <For each={x}>\n                                      {(y) => (\n                                        <For each={y}>\n                                          {(z) => (\n                                            <For each={z}>\n                                              {(q) => (\n                                                <For each={q}>\n                                                  {(r) => (\n                                                    <For each={r}>\n                                                      {(s2) => (\n                                                        <li onClick={() => setGroups([[[[[[[[[[[[[n]]]]]]]]]]]]])}>{s2}</li>\n                                                      )}\n                                                    </For>\n                                                  )}\n                                                </For>\n                                              )}\n                                            </For>\n                                          )}\n                                        </For>\n                                      )}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_quattuordecuply_nested_list_is_e118() {
        // M46 boundary: the lift is one level again — a list on the
        // TREDECUPLY-NESTED (L13) body keeps the denial. The boundary moves,
        // it does not disappear.
        let src = "import { For } from \"solid-js\";\nexport function A() {\n  const [groups, setGroups] = createSignal([[[[[[[[[[[[[[1]]]]]]]]]]]]]]);\n  return (\n    <For each={groups()}>\n      {(g) => (\n        <For each={g}>\n          {(s) => (\n            <For each={s}>\n              {(t) => (\n                <For each={t}>\n                  {(u) => (\n                    <For each={u}>\n                      {(v) => (\n                        <For each={v}>\n                          {(n) => (\n                            <For each={n}>\n                              {(w) => (\n                                <For each={w}>\n                                  {(x) => (\n                                    <For each={x}>\n                                      {(y) => (\n                                        <For each={y}>\n                                          {(z) => (\n                                            <For each={z}>\n                                              {(q) => (\n                                                <For each={q}>\n                                                  {(r) => (\n                                                    <For each={r}>\n                                                      {(s2) => (\n                                                        <For each={s2}>\n                                                          {(t2) => (\n                                                            <li onClick={() => setGroups([[[[[[[[[[[[[[n]]]]]]]]]]]]]])}>{t2}</li>\n                                                          )}\n                                                        </For>\n                                                      )}\n                                                    </For>\n                                                  )}\n                                                </For>\n                                              )}\n                                            </For>\n                                          )}\n                                        </For>\n                                      )}\n                                    </For>\n                                  )}\n                                </For>\n                              )}\n                            </For>\n                          )}\n                        </For>\n                      )}\n                    </For>\n                  )}\n                </For>\n              )}\n            </For>\n          )}\n        </For>\n      )}\n    </For>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(!r.is_admitted(), "{r:?}");
        let e118: Vec<_> = r.denies().filter(|d| d.code == "LIG-E118").collect();
        assert_eq!(e118.len(), 1, "one precise reason: {r:?}");
    }
    #[test]
    fn for_handler_on_composed_body_admits() {
        // M17: a COMPOSED list body — the For hangs inside a Show branch —
        // admits its own direct handler: the composed reconcile's insert
        // arms attach per fresh item through the branch receiver, and the
        // fire fns address items through the source, never the owner
        // fragment. The M15 premise (dispatch addressing is direct-only)
        // is gone; only the SUBTREE stays fail-closed.
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [on, setOn] = createSignal(true);\n  const [items, setItems] = createSignal([\"a\", \"b\"]);\n  const [picked, setPicked] = createSignal(\"\");\n  return (\n    <Show when={on()}>\n      <For each={items()} key={(n) => n}>\n        {(n) => <li onClick={() => setPicked(n)}>{n}</li>}\n      </For>\n    </Show>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_composed_body_branch_admits() {
        // M27: the per-item × per-mount lift covers COMPOSED bodies too —
        // a branch leg of a branch- or slot-owned For body admits its own
        // handler (the composed reconcile replays the same per-item apply,
        // so the leg mount and the attach ride one mechanism). The M17
        // boundary (body's own events only) moves one level with the
        // mechanism.
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [on, setOn] = createSignal(true);\n  const [items, setItems] = createSignal([1, 2]);\n  return (\n    <Show when={on()}>\n      <For each={items()}>\n        {(n) => (\n          <Show when={n > 0}>\n            <li onClick={() => setItems([n])}>{n}</li>\n          </Show>\n        )}\n      </For>\n    </Show>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "{r:?}");
        assert!(r.denies().next().is_none(), "{r:?}");
    }

    #[test]
    fn for_handler_in_composed_body_branch_subtree_is_e118() {
        // M27 boundary on the composed leg: a branch nested INSIDE the
        // composed body's branch leg keeps the denial (the leg surface is
        // one level, own-tree and composed alike).
        let src = "import { For, Show } from \"solid-js\";\nexport function A() {\n  const [on, setOn] = createSignal(true);\n  const [items, setItems] = createSignal([1, 2]);\n  return (\n    <Show when={on()}>\n      <For each={items()}>\n        {(n) => (\n          <Show when={n > 0}>\n            <div>\n              <Show when={n > 1}>\n                <li onClick={() => setItems([n])}>{n}</li>\n              </Show>\n            </div>\n          </Show>\n        )}\n      </For>\n    </Show>\n  );\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(!r.is_admitted(), "{r:?}");
        let e118: Vec<_> = r.denies().filter(|d| d.code == "LIG-E118").collect();
        assert_eq!(e118.len(), 1, "one precise reason: {r:?}");
    }

    #[test]
    fn deep_prop_chains_are_w103() {
        let src = "export function Card({ user }) {\n  return <p>{user.profile.name}</p>;\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted(), "chain is lowered: {r:?}");
        assert!(r.lints().any(|d| d.code == "LIG-W103"), "{r:?}");
    }

    #[test]
    fn shallow_prop_reads_stay_silent() {
        let src = "export function Card({ name }) {\n  return <p>{name}</p>;\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted());
        assert!(r.lints().next().is_none(), "{r:?}");
    }

    #[test]
    fn native_is_a_w104_lint() {
        let src = "export function A() {\n  const [n, setN] = createSignal(1);\n  return <p>{native(\"n\")}</p>;\n}\n";
        let m = lower(src);
        let r = admit(&m, Profile::Layout);
        assert!(r.is_admitted());
        assert!(r.lints().any(|d| d.code == "LIG-W104"), "{r:?}");
    }

    #[test]
    fn lowering_denies_arrive_as_errors() {
        let diags =
            lower_err("export function A() {\n  return <p>{items.filter(i => i)}</p>;\n}\n");
        assert!(diags.iter().any(|d| d.code == "LIG-E114"));
        assert!(diags.iter().any(|d| d.severity == Severity::Error));
    }

    #[test]
    fn report_default_is_empty_and_admitted() {
        let r = AdmissionReport::default();
        assert!(r.is_admitted());
        assert_eq!(r.allowed, 0);
        let _ = Profile::default();
    }
}
