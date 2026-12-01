//! §14.2 budget gate (`lig budgets`): the measured perf budgets as an
//! enforced CI contract, not a claim.
//!
//! M0–M3 *measured* every stage (criterion benches, `docs/benchmarks/*`);
//! M4 pins them: the committed ledger `docs/benchmarks/budgets.toml` holds
//! one row per workload with an absolute ceiling (≥ 5× the reference median,
//! so the gate is a regression tripwire, not a benchmark). The gate measures
//! the same workloads the benches drive — in-process, median over fixed
//! samples — and fails on any ceiling violation.
//!
//! Profile contract: time budgets are calibrated for **release** runs
//! (`cargo run -p lig-cli --release -- budgets`, how CI enforces them). A
//! dev-profile run reports its measurements but enforces only the
//! profile-independent rows (bytes) — dev-profile timings are a different
//! currency, and the gate never lies about which contract it checked.

use crate::gates::{counter_module, repo_root};
use lig_codegen::generate_component;
use lig_core::id::ComponentId;
use lig_parse_solid::tests_support::COUNTER_TSX;
use lig_runtime::host::{
    AttrVal, EventKind, HandlerId, HookId, Host, NodeId, PropVal, StyleConstId, TemplateDesc,
};
use lig_runtime::mount::{ComponentUnit, Mounted};
use lig_runtime::{AnchorStep, DirtySet, Fragment, Reactions, Schedule, TplNode, plan_keyed};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

/// The committed ledger, relative to the workspace root.
const LEDGER: &str = "docs/benchmarks/budgets.toml";

/// One ledger row (`[[budget]]`).
#[derive(Debug, Deserialize)]
struct BudgetRow {
    /// The measurement name — 1:1 with the gate's registry (the sync check).
    name: String,
    /// `time` (µs medians) or `bytes` (profile-independent sizes).
    metric: String,
    /// The absolute ceiling in the row's unit.
    budget: f64,
    /// Provenance: the reference median the ceiling was derived from.
    note: String,
}

/// The parsed ledger.
#[derive(Debug, Deserialize)]
struct Ledger {
    /// Ledger schema version (1 — the M4 shape).
    /// Ledger schema version (1 — the M4 shape; the gate fails closed on
    /// any newer schema it cannot measure).
    schema: u32,
    /// One row per workload.
    budget: Vec<BudgetRow>,
}

/// A committed jump-table entry count sentinel for the apply measurement.
const APPLY_ENTRIES: usize = 1;

/// A no-op counting host — the runtime measurements' commit sink (the same
/// shape the runtime bench drives).
struct CountingHost {
    commits: usize,
}

impl Host for CountingHost {
    fn create(&mut self, _node: NodeId, _desc: TemplateDesc<'_>) {
        self.commits += 1;
    }
    fn destroy(&mut self, _node: NodeId) {
        self.commits += 1;
    }
    fn set_text(&mut self, _node: NodeId, _text: &str) {
        self.commits += 1;
    }
    fn set_attr(&mut self, _node: NodeId, _key: &str, _val: Option<AttrVal<'_>>) {
        self.commits += 1;
    }
    fn set_class(&mut self, _node: NodeId, _class: Option<&str>) {
        self.commits += 1;
    }
    fn set_style(&mut self, _node: NodeId, _style: StyleConstId) {
        self.commits += 1;
    }
    fn set_style_dyn(&mut self, _node: NodeId, _props: &[(u32, PropVal<'_>)]) {
        self.commits += 1;
    }
    fn set_style_str(&mut self, _node: NodeId, _css: &str) {
        self.commits += 1;
    }
    fn set_html(&mut self, _node: NodeId, _html: &str) {
        self.commits += 1;
    }
    fn insert(&mut self, _parent: NodeId, _child: NodeId, _index: u32) {
        self.commits += 1;
    }
    fn remove(&mut self, _parent: NodeId, _child: NodeId) {
        self.commits += 1;
    }
    fn move_(&mut self, _parent: NodeId, _child: NodeId, _index: u32) {
        self.commits += 1;
    }
    fn attach(&mut self, _node: NodeId, _ev: EventKind, _handler: HandlerId, _delegate: bool) {
        self.commits += 1;
    }
    fn detach(&mut self, _node: NodeId, _ev: EventKind, _handler: HandlerId) {
        self.commits += 1;
    }
    fn on_mount(&mut self, _node: NodeId, _hook: HookId) {
        self.commits += 1;
    }
    fn on_unmount(&mut self, _node: NodeId, _hook: HookId) {
        self.commits += 1;
    }
}

/// The counter-like template the runtime measurements drive (the runtime
/// bench's workload: div > button, span+marker, marker).
fn counter_tpl() -> &'static [TplNode] {
    TPL
}

/// A counting observer — the observer-seam measurement's event sink (the
/// bench drives the same shape: every stage event counted, none retained).
#[derive(Default)]
struct SeamObserver {
    stages: usize,
}

impl lig_incremental::observe::SessionObserver for SeamObserver {
    fn on_stage(&mut self, _event: &lig_incremental::observe::StageEvent) {
        self.stages += 1;
    }
}

static TPL: &[TplNode] = &[TplNode::Element {
    tag: "div",
    attrs: &[],
    style: Some(StyleConstId(0)),
    children: &[
        TplNode::Element {
            tag: "button",
            attrs: &[],
            style: None,
            children: &[TplNode::Text { value: "Add" }],
        },
        TplNode::Element {
            tag: "span",
            attrs: &[],
            style: None,
            children: &[TplNode::Marker],
        },
        TplNode::Marker,
    ],
}];

static HOLE_ANCHORS: &[&[AnchorStep]] = &[
    &[AnchorStep::Down(0)],
    &[AnchorStep::Down(1), AnchorStep::MarkerDown(0)],
];

static BRANCH_ANCHORS: &[&[AnchorStep]] = &[&[AnchorStep::Down(2)]];

/// Null reactions over a two-reaction schedule — the update-mask workload's
/// flush sink (writes map nothing; the loop converges in one pass).
struct NullReactions {
    dirty: DirtySet,
}

impl Reactions for NullReactions {
    fn schedule(&self) -> &'static Schedule {
        &Schedule {
            order: &[0, 1],
            writes: &[0, 0],
            writes_hi: &[],
        }
    }
    fn dirty(&mut self) -> &mut DirtySet {
        &mut self.dirty
    }
    fn run(&mut self, _h: &mut dyn Host, _r: u8) {}
}

/// A ping-pong cycle (r0 writes r1, r1 writes r0) — the checked-flush
/// workload's never-converging schedule, the worst case the fail-safe cap
/// bounds (the `runtime/flush_checked_cycle` bench drives the same shape).
struct CycleReactions {
    dirty: DirtySet,
}

static CYCLE_REACTIONS_SCHEDULE: Schedule = Schedule {
    order: &[0, 1],
    writes: &[1 << 1, 1 << 0],
    writes_hi: &[],
};

impl Reactions for CycleReactions {
    fn schedule(&self) -> &'static Schedule {
        &CYCLE_REACTIONS_SCHEDULE
    }
    fn dirty(&mut self) -> &mut DirtySet {
        &mut self.dirty
    }
    fn run(&mut self, _h: &mut dyn Host, _r: u8) {}
}

/// The mount-seam workload's unit (M20): the counter-shaped state a
/// generated `build` emits — root fragment, one text bind — with the
/// `ComponentUnit` impl the mount front drives. Same shape the
/// `runtime/mount_lifecycle` bench drives.
struct MountUnit {
    count: i64,
    frag: Fragment,
}

const MOUNT_BIND: u8 = 0;

static MOUNT_SCHEDULE: Schedule = Schedule {
    order: &[MOUNT_BIND],
    writes: &[0],
    writes_hi: &[],
};

impl MountUnit {
    fn build(h: &mut dyn Host) -> Self {
        let mut s = Self {
            count: 0,
            frag: Fragment::new(h, counter_tpl(), HOLE_ANCHORS, BRANCH_ANCHORS),
        };
        s.frag.mark_mask(1 << MOUNT_BIND);
        lig_runtime::flush(&mut s, h);
        s
    }

    /// The generated setter shape: write the field, mark the bits.
    fn set_count(&mut self, v: i64) {
        self.count = v;
        self.frag.mark_mask(1 << MOUNT_BIND);
    }
}

impl Reactions for MountUnit {
    fn schedule(&self) -> &'static Schedule {
        &MOUNT_SCHEDULE
    }
    fn dirty(&mut self) -> &mut DirtySet {
        &mut self.frag.dirty
    }
    fn run(&mut self, host: &mut dyn Host, r: u8) {
        if r == MOUNT_BIND {
            let mut buf = [0u8; 20];
            let text = lig_runtime::format_i64(&mut buf, self.count);
            self.frag.set_text(host, 0, text);
        }
    }
}

impl ComponentUnit for MountUnit {
    fn fragment(&mut self) -> &mut Fragment {
        &mut self.frag
    }
}

/// The un-patched body the safepoint falls back to / routes from.
fn patchable_v0() -> u64 {
    0
}

/// The patched body standing in for fresh code (same signature).
fn patchable_v1() -> u64 {
    1
}

/// A synthetic `n`-entry old→new table around the two real functions (the
/// patch bench's workload).
fn synthetic_table(n: usize) -> lig_patch::JumpTable {
    let old = patchable_v0 as *const () as usize as u64;
    let new = patchable_v1 as *const () as usize as u64;
    let map: std::collections::BTreeMap<u64, u64> = (0..n as u64)
        .map(|i| {
            if i == 0 {
                (old, new)
            } else {
                (old.wrapping_add(i * 0x10), new.wrapping_add(i * 0x10))
            }
        })
        .collect();
    lig_patch::JumpTable::new(map)
}

/// Median of `iters` samples of `f`, in microseconds (one warm-up round of
/// `iters / 8` first).
fn median_us(iters: usize, mut f: impl FnMut()) -> f64 {
    for _ in 0..iters / 8 {
        f();
    }
    let mut samples: Vec<u64> = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        f();
        samples.push(u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX));
    }
    samples.sort_unstable();
    let mid = samples.len() / 2;
    samples[mid] as f64 / 1000.0
}

/// Sample counts per workload: enough for a stable median, small enough that
/// the gate stays fast even in a dev profile (the gate must never be the
/// slow part).
fn samples_for(name: &str) -> usize {
    match name {
        "lower_solid_counter" | "lower_vue_counter" | "session_watch_tick" => 120,
        "canonical_json_counter" => 200,
        "codegen_counter"
        | "session_compile_counter"
        | "session_emit_mem"
        | "session_observe"
        | "session_emit_to" => 60,
        "codegen_composed"
        | "codegen_branch"
        | "codegen_ref"
        | "codegen_else"
        | "codegen_list_component"
        | "codegen_list_slot"
        | "codegen_for_event"
        | "codegen_for_event_composed"
        | "codegen_for_composed_content"
        | "codegen_per_mount_fill_ref"
        | "codegen_per_mount_nested_fill_ref"
        | "codegen_for_event_item_branch"
        | "codegen_for_event_nested"
        | "codegen_for_event_cube"
        | "codegen_for_event_quad"
        | "codegen_for_event_penta"
        | "codegen_for_event_hexa"
        | "codegen_for_event_hepta"
        | "codegen_for_event_octo"
        | "codegen_for_event_nono"
        | "codegen_for_event_dec"
        | "codegen_for_event_undec"
        | "codegen_for_event_dodec"
        | "codegen_for_event_tredec"
        | "codegen_branch_fill_child"
        | "codegen_branch_fill_reactive"
        | "codegen_branch_fill_attr"
        | "codegen_branch_fill_class"
        | "codegen_branch_fill_style"
        | "codegen_branch_fill_whole_style"
        | "codegen_branch_fill_event"
        | "codegen_branch_fill_html"
        | "codegen_branch_fill_ref"
        | "codegen_branch_leg_fill_ref"
        | "codegen_item_fill_ref"
        | "codegen_nested_item_fill_ref"
        | "codegen_item_branch_component"
        | "codegen_item_branch_fill_ref"
        | "codegen_item_branch_fill_ref_composed"
        | "codegen_item_branch_slot" => 40,
        "runtime_instantiate"
        | "runtime_update_mask"
        | "runtime_mount_lifecycle"
        | "runtime_flush_checked_cycle"
        | "runtime_dispatch_checked"
        | "patch_apply_1"
        | "patch_dispatch_hit" => 800,
        "runtime_list_diff_keyed" | "session_sync" => 400,
        "gen_counter_bytes" => 1,
        _ => 100,
    }
}

/// The counter Vue leg (the Vue bench's workload), read from the committed
/// fixture so the gate and the parity harness share one source of truth.
fn counter_vue_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/counter/input.vue");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The composed slot-content fixture (the M9 codegen bench's workload:
/// component-in-content + nested outlets — the ctx classification walk, the
/// recursive mount walk, and the grandchild inserts), read from the
/// committed fixture so the gate and the parity harness share one source.
fn slots_component_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/slots-component/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The branch-assembly fixture (the M10 codegen bench's workload: per-mount
/// component identity + branch-time slot assembly — the Option-field
/// rebuild/dispose arms and the assembly walk), read from the committed
/// fixture so the gate and the parity harness share one source.
fn slots_branch_component_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/slots-branch-component/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The template-ref fixture (the M12 codegen bench's workload: the Ref
/// capture contract over both spellings' canonical IR — the ref-field
/// declaration, the sentinel init, and the build-body capture), read from
/// the committed fixture so the gate and the parity harness share one
/// source.
fn template_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/template-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The else-leg fixture (the M11 codegen bench's workload: the tracked-leg
/// mounting arms and the per-leg assembly/marking emission), read from the
/// committed fixture so the gate and the parity harness share one source.
fn show_else_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/show-else/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The per-mount-fill-ref fixture (the M25 codegen bench's workload: the
/// mount-time ref captures riding the mounting arm's leg walk), read from
/// the committed fixture so the gate and the parity harness share one source.
fn per_mount_fill_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/per-mount-fill-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The per-mount-nested-fill-ref fixture (the M26 codegen bench's workload:
/// the mount walk's recursive capture walk — the nested outlet mounts and
/// the nested ref captures compose onto the per-mount leg walk), read from
/// the committed fixture so the gate and the parity harness share one source.
fn per_mount_nested_fill_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/per-mount-nested-fill-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The branch-in-item fixture (the M27 codegen bench's workload: the
/// per-item branch mount in the item replay, the leg tracker mirrored by
/// the keyed plan ops, and the mount-time attach arms), read from the
/// committed fixture so the gate and the parity harness share one source.
fn for_event_item_branch_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-item-branch/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The nested-list fixture (the M28 codegen bench's workload: the inner
/// reconcile called from the item replay, the inner keyed plan on the item
/// fragment's own list table, and the index-pair fire fns), read from the
/// committed fixture so the gate and the parity harness share one source.
fn for_event_nested_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-nested/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The cube-list fixture (the M30 codegen bench's workload: the L3
/// reconcile called from the inner replay, the L3 keyed plan on the inner
/// item fragment's own list table, and the index-triple fire fns), read from
/// the committed fixture so the gate and the parity harness share one source.
fn for_event_cube_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-cube/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The quad-list fixture (the M36 codegen bench's workload: the per-item⁴
/// replay's quad reconcile + apply + key trio and the index-quad fire fns),
/// read from the committed fixture so the gate and the parity harness share
/// one source.
fn for_event_quad_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-quad/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The penta-list fixture (the M37 codegen bench's workload: the per-item⁵
/// replay's penta reconcile + apply + key trio and the index-quint fire
/// fns), read from the committed fixture so the gate and the parity harness
/// share one source.
fn for_event_penta_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-penta/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The hexa-list fixture (the M38 codegen bench's workload: the per-item⁶
/// replay's hexa reconcile + apply + key trio and the index-hexa fire
/// fns), read from the committed fixture so the gate and the parity harness
/// share one source.
fn for_event_hexa_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-hexa/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The hepta-list fixture (the M39 codegen bench's workload: the per-item⁷
/// replay's hepta reconcile + apply + key trio and the index-hepta fire
/// fns), read from the committed fixture so the gate and the parity
/// harness share one source.
fn for_event_hepta_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-hepta/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The octo-list fixture (the M41 codegen bench's workload: the per-item⁸
/// replay's octo reconcile + apply + key trio and the index-oct fire
/// fns), read from the committed fixture so the gate and the parity
/// harness share one source.
fn for_event_octo_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-octo/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The nono-list fixture (the M42 codegen bench's workload: the per-item⁹
/// replay's nono reconcile + apply + key trio and the index-non fire
/// fns), read from the committed fixture so the gate and the parity
/// harness share one source.
fn for_event_nono_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-nono/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn for_event_dec_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-dec/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn for_event_undec_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-undec/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn for_event_dodec_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-dodec/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn for_event_tredec_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-tredec/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The branch-fill fixture (the M29 codegen bench's workload: the child's
/// fill-callback arm and the props-channel wiring), read from the committed
/// fixture so the gate and the parity harness share one source.
fn branch_fill_child_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-child/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The item-fill-ref fixture (the M50 codegen bench's workload: the M13
/// store's ref mirrors in the reconcile and the replay's re-pull), read from
/// the committed fixture so the gate and the parity harness share one source.
fn item_fill_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/item-fill-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn branch_fill_reactive_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-reactive/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The attribute branch-fill fixture (the M32 codegen bench's workload: the
/// attribute lift's delivered-value prop-pass arm and the `set_attr`
/// application arm), read from the committed fixture so the gate and the
/// parity harness share one source.
fn branch_fill_attr_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-attr/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The class branch-fill fixture (the M33 codegen bench's workload: the
/// class lift's delivered-value prop-pass arm and the `set_class`
/// application arm), read from the committed fixture so the gate and the
/// parity harness share one source.
fn branch_fill_class_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-class/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The style branch-fill fixture (the M34 codegen bench's workload: the
/// style lift's delivered-value prop-pass arm and the `set_style_dyn`
/// application arm), read from the committed fixture so the gate and the
/// parity harness share one source.
fn branch_fill_style_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-style/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The whole-style branch-fill fixture (the M35 codegen bench's workload:
/// the whole-style protocol's delivered-value prop-pass arm and the
/// `set_style_str` application arm), read from the committed fixture so the
/// gate and the parity harness share one source.
fn branch_fill_whole_style_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-whole-style/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The event branch-fill fixture (the M40 codegen bench's workload: the
/// event lift's record-channel attach section in the callback and the
/// parent-owned effect run arm), read from the committed fixture so the
/// gate and the parity harness share one source.
fn branch_fill_event_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-event/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The html branch-fill fixture (the M47 codegen bench's workload: the
/// html lift's delivered-html prop-pass arm and the `set_html` application
/// arm), read from the committed fixture so the gate and the parity harness
/// share one source.
fn branch_fill_html_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-html/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The ref branch-fill fixture (the M48 codegen bench's workload: the ref
/// lift's capture section and the parent's build/prop-pass pulls), read from
/// the committed fixture so the gate and the parity harness share one
/// source.
fn branch_fill_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-fill-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The branch-leg ref fixture (the ADR-0063 codegen bench's workload: the
/// branch-leg receiver — the mounting arm's guarded pull and the delivery
/// arm's re-pull), read from the committed fixture so the gate and the
/// parity harness share one source.
fn branch_leg_fill_ref_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/branch-leg-fill-ref/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn list_component_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/list-component/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The list-slot fixture (the M14 codegen bench's workload: the per-item
/// fallback mount in the item replay and the item-bound bind emission), read
/// from the committed fixture so the gate and the parity harness share one
/// source.
fn list_slot_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/list-slot/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The for-event fixture (the M15 codegen bench's workload: the
/// index-addressed fire fns, the item-substituted handler bodies, and the
/// per-item attach arms), read from the committed fixture so the gate and
/// the parity harness share one source.
fn for_event_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The composed-event fixture (the M17 codegen bench's workload: the
/// ctx-classified composed reconcile emission with the receiver-parameterized
/// per-item attach arms and the list-carrying branch's mount mark), read from
/// the committed fixture so the gate and the parity harness share one
/// source.
fn for_event_composed_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-event-composed/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// The composed-content fixture (the M18 codegen bench's workload: the
/// fill-carried composed reconcile, the per-mount fill assembly in the
/// mounting arm, the receiver-guarded ctx unwraps, and the per-item fire
/// fn), read from the committed fixture so the gate and the parity harness
/// share one source.
fn for_composed_content_source(root: &Path) -> String {
    let path = root.join("fixtures/conformance/for-composed-content/input.solid.tsx");
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// One full cold session pass (the M16 session bench's workload:
/// set_source + compile — lower, admission, the build-order cycle check,
/// and codegen ride the digest-gated pass `lig build` runs per unit), over
/// the M0 reference workload the bench drives.
fn session_compile_counter() -> f64 {
    median_us(samples_for("session_compile_counter"), || {
        let mut s = lig_incremental::Session::new();
        s.set_source("counter.tsx", COUNTER_TSX);
        let r = s.compile(lig_admission::Profile::Layout);
        black_box(r);
    })
}

/// One cold pass plus an in-memory emission (the sink-seam workload: the
/// `session/emit_mem` bench drives the same thing) — set_source + compile
/// + `emit_units_to` into a fresh `MemSink`, no filesystem involved.
fn session_emit_mem() -> f64 {
    median_us(samples_for("session_emit_mem"), || {
        let mut s = lig_incremental::Session::new();
        s.set_source("counter.tsx", COUNTER_TSX);
        s.compile(lig_admission::Profile::Layout);
        let units = s.units();
        let mut sink = lig_incremental::emit::MemSink::new();
        let r = lig_incremental::emit::emit_units_to(&mut sink, &units, "taffy", false);
        black_box(r.expect("mem emit"));
    })
}

/// One watch tick (the sync-seam workload: the `session/sync` bench drives
/// the same thing) — a cold 8-source registration pass plus one `sync` diff
/// over a fresh snapshot with one edit.
fn session_sync() -> f64 {
    use std::path::PathBuf;
    let edited = COUNTER_TSX.replace("Add", "Add2");
    median_us(samples_for("session_sync"), || {
        let mut s = lig_incremental::Session::new();
        for i in 0..8 {
            s.set_source(format!("unit{i}.tsx"), COUNTER_TSX);
        }
        let fresh: Vec<(PathBuf, &str)> = (0..8)
            .map(|i| {
                if i == 3 {
                    (PathBuf::from(format!("unit{i}.tsx")), edited.as_str())
                } else {
                    (PathBuf::from(format!("unit{i}.tsx")), COUNTER_TSX)
                }
            })
            .collect();
        black_box(s.sync(fresh, &[]));
    })
}

/// One full cold pass under observation (the observer-seam workload: the
/// `session/observe` bench drives the same thing) — set_source + compile
/// with every stage event delivered to a counting observer: the seam's
/// cost on top of the plain pass the compile row measures.
fn session_observe() -> f64 {
    median_us(samples_for("session_observe"), || {
        let mut observer = SeamObserver::default();
        let mut s = lig_incremental::Session::new();
        s.set_source("counter.tsx", COUNTER_TSX);
        let r = s.compile_with(lig_admission::Profile::Layout, &mut observer);
        black_box(r);
        black_box(observer.stages);
    })
}

/// One cold pass plus the one-call session emission seam (the
/// `session/emit_to` bench drives the same thing) — compile + `emit_to`
/// into a fresh `MemSink`, the BR-1 gate and the profile ledger name
/// riding the call.
fn session_emit_to() -> f64 {
    median_us(samples_for("session_emit_to"), || {
        let mut s = lig_incremental::Session::new();
        s.set_source("counter.tsx", COUNTER_TSX);
        s.compile(lig_admission::Profile::Layout);
        let mut sink = lig_incremental::emit::MemSink::new();
        let r = s.emit_to(&mut sink, lig_admission::Profile::Layout, false);
        black_box(r.expect("session emit"));
    })
}

/// One full watch tick (the watch-tick-seam workload: the `session/watch_tick`
/// bench drives the same thing) — a prebuilt 8-source session takes one
/// `Session::tick` over a fresh snapshot with one edit: the sync diff, the
/// digest-gated recompile of exactly the edited unit, and the fail-closed
/// in-memory emission, the whole `lig watch` loop body as one call.
fn session_watch_tick() -> f64 {
    use std::path::PathBuf;
    let edited = COUNTER_TSX.replace("Add", "Add2");
    median_us(samples_for("session_watch_tick"), || {
        let mut s = lig_incremental::Session::new();
        for i in 0..8 {
            s.set_source(format!("unit{i}.tsx"), COUNTER_TSX);
        }
        s.compile(lig_admission::Profile::Layout);
        let fresh: Vec<(PathBuf, &str)> = (0..8)
            .map(|i| {
                if i == 3 {
                    (PathBuf::from(format!("unit{i}.tsx")), edited.as_str())
                } else {
                    (PathBuf::from(format!("unit{i}.tsx")), COUNTER_TSX)
                }
            })
            .collect();
        let mut sink = lig_incremental::emit::MemSink::new();
        let r = s.tick(fresh, &[], &mut sink, lig_admission::Profile::Layout, true);
        black_box(r.expect("the tick passes"));
    })
}

/// One measurement by ledger name. Time rows return median µs; the bytes row
/// returns a byte count. The workload of each row is the same one the
/// matching criterion bench drives (§14.2 — the ledger rows are 1:1 with the
/// bench suite).
fn measure(name: &str, root: &Path) -> f64 {
    match name {
        "lower_solid_counter" => median_us(samples_for(name), || {
            let m = lig_parse_solid::lower_module(COUNTER_TSX, "counter.tsx").expect("lower");
            black_box(m);
        }),
        "lower_vue_counter" => {
            let src = counter_vue_source(root);
            median_us(samples_for(name), || {
                let m = lig_parse_vue::lower_module(&src, "counter.vue").expect("lower");
                black_box(m);
            })
        }
        "canonical_json_counter" => {
            let m = counter_module();
            median_us(samples_for(name), || {
                black_box(m.canonical_json());
            })
        }
        "codegen_counter" => {
            let m = counter_module();
            median_us(samples_for(name), || {
                let u = generate_component(&m, ComponentId::new(0)).expect("codegen");
                black_box(u);
            })
        }
        "codegen_composed" => {
            let src = slots_component_source(root);
            let m = lig_parse_solid::lower_module(&src, "slots-component.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch" => {
            let src = slots_branch_component_source(root);
            let m =
                lig_parse_solid::lower_module(&src, "slots-branch-component.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_ref" => {
            let src = template_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "template-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_else" => {
            let src = show_else_source(root);
            let m = lig_parse_solid::lower_module(&src, "show-else.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_list_component" => {
            let src = list_component_source(root);
            let m = lig_parse_solid::lower_module(&src, "list-component.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_list_slot" => {
            let src = list_slot_source(root);
            let m = lig_parse_solid::lower_module(&src, "list-slot.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event" => {
            let src = for_event_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_composed" => {
            let src = for_event_composed_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-composed.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_per_mount_fill_ref" => {
            let src = per_mount_fill_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "per-mount-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_per_mount_nested_fill_ref" => {
            let src = per_mount_nested_fill_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "per-mount-nested-fill-ref.tsx")
                .expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_item_branch" => {
            let src = for_event_item_branch_source(root);
            let m =
                lig_parse_solid::lower_module(&src, "for-event-item-branch.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_nested" => {
            let src = for_event_nested_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-nested.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_cube" => {
            let src = for_event_cube_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-cube.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_quad" => {
            let src = for_event_quad_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-quad.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_penta" => {
            let src = for_event_penta_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-penta.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_hexa" => {
            let src = for_event_hexa_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-hexa.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_hepta" => {
            let src = for_event_hepta_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-hepta.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_octo" => {
            let src = for_event_octo_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-octo.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_nono" => {
            let src = for_event_nono_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-nono.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_dec" => {
            let src = for_event_dec_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-dec.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_undec" => {
            let src = for_event_undec_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-undec.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_dodec" => {
            let src = for_event_dodec_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-dodec.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_event_tredec" => {
            let src = for_event_tredec_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-event-tredec.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_child" => {
            let src = branch_fill_child_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-child.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_item_fill_ref" => {
            let src = item_fill_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "item-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_nested_item_fill_ref" => {
            let src = std::fs::read_to_string(
                root.join("fixtures/conformance/nested-item-fill-ref/input.solid.tsx"),
            )
            .expect("read fixture");
            let m = lig_parse_solid::lower_module(&src, "nested-item-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_item_branch_component" => {
            let src = std::fs::read_to_string(
                root.join("fixtures/conformance/item-branch-component/input.solid.tsx"),
            )
            .expect("read fixture");
            let m =
                lig_parse_solid::lower_module(&src, "item-branch-component.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_item_branch_fill_ref" => {
            let src = std::fs::read_to_string(
                root.join("fixtures/conformance/item-branch-fill-ref/input.solid.tsx"),
            )
            .expect("read fixture");
            let m = lig_parse_solid::lower_module(&src, "item-branch-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }

        "codegen_item_branch_fill_ref_composed" => {
            let src = std::fs::read_to_string(
                root.join("fixtures/conformance/item-branch-fill-ref-composed/input.solid.tsx"),
            )
            .expect("read fixture");
            let m = lig_parse_solid::lower_module(&src, "item-branch-fill-ref-composed.tsx")
                .expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }

        "codegen_item_branch_slot" => {
            let src = std::fs::read_to_string(
                root.join("fixtures/conformance/item-branch-slot/input.solid.tsx"),
            )
            .expect("read fixture");
            let m = lig_parse_solid::lower_module(&src, "item-branch-slot.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }

        "codegen_branch_fill_reactive" => {
            let src = branch_fill_reactive_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-reactive.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_attr" => {
            let src = branch_fill_attr_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-attr.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_class" => {
            let src = branch_fill_class_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-class.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_style" => {
            let src = branch_fill_style_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-style.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_whole_style" => {
            let src = branch_fill_whole_style_source(root);
            let m =
                lig_parse_solid::lower_module(&src, "branch-fill-whole-style.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_event" => {
            let src = branch_fill_event_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-event.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_html" => {
            let src = branch_fill_html_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-html.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_fill_ref" => {
            let src = branch_fill_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_branch_leg_fill_ref" => {
            let src = branch_leg_fill_ref_source(root);
            let m = lig_parse_solid::lower_module(&src, "branch-leg-fill-ref.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "codegen_for_composed_content" => {
            let src = for_composed_content_source(root);
            let m = lig_parse_solid::lower_module(&src, "for-composed-content.tsx").expect("lower");
            median_us(samples_for(name), || {
                let u = lig_codegen::generate_module(&m).expect("codegen");
                black_box(u);
            })
        }
        "session_compile_counter" => session_compile_counter(),
        "session_emit_mem" => session_emit_mem(),
        "session_sync" => session_sync(),
        "session_watch_tick" => session_watch_tick(),
        "runtime_instantiate" => median_us(samples_for(name), || {
            let mut h = CountingHost { commits: 0 };
            let f = Fragment::new(&mut h, counter_tpl(), HOLE_ANCHORS, BRANCH_ANCHORS);
            black_box(f);
        }),
        "runtime_update_mask" => median_us(samples_for(name), || {
            let mut h = CountingHost { commits: 0 };
            let mut frag = Fragment::new(&mut h, counter_tpl(), HOLE_ANCHORS, BRANCH_ANCHORS);
            let mut rx = NullReactions {
                dirty: DirtySet::new(),
            };
            frag.mark_mask((1 << 0) | (1 << 1));
            lig_runtime::flush(&mut rx, &mut h);
        }),
        "runtime_list_diff_keyed" => {
            // 64-item list, one swap + one replace — the bench's mid-size
            // reorder case, measured through the shipped sequential planner
            // (the plan the generated reconcile executes).
            let old: Vec<u64> = (0..64).map(|i| 100 + i).collect();
            let mut new = old.clone();
            new.swap(10, 40);
            new[60] = 999;
            median_us(samples_for(name), || {
                black_box(plan_keyed(&old, &new));
            })
        }
        "runtime_mount_lifecycle" => {
            // The mount seam's full lifecycle (M20): mount, one save-tick
            // through `Mounted::update`, dispose — the three calls an
            // embedding host loop repeats per surface (the bench drives the
            // same body).
            median_us(samples_for(name), || {
                let mut h = CountingHost { commits: 0 };
                let mut m = Mounted::mount(&mut h, MountUnit::build);
                let tick = m.update(&mut h, |s| s.set_count(1));
                black_box(tick.is_ok());
                let state = m.dispose(&mut h);
                black_box(state);
            })
        }
        "runtime_flush_checked_cycle" => {
            // The checked flush's fail-safe cap (M21): the ping-pong cycle
            // through `flush_checked` — exactly MAX_PASSES capped passes,
            // then the typed error (the bench drives the same body; the
            // dirty bit is boxed so the convergence loop cannot be
            // const-folded).
            median_us(samples_for(name), || {
                let mut h = CountingHost { commits: 0 };
                let mut c = CycleReactions {
                    dirty: DirtySet::new(),
                };
                c.dirty.set(black_box(0usize));
                let checked = lig_runtime::flush_checked(&mut c, &mut h);
                black_box(checked.is_err());
            })
        }
        "runtime_dispatch_checked" => {
            // The checked event dispatch (the generated `fire_N` glue): one
            // converging dispatch through the mount seam's handle — mark
            // the handler reaction, then the checked flush (the bench
            // drives the same body). `runtime_flush_checked_cycle` bounds
            // the worst case.
            let mut h = CountingHost { commits: 0 };
            let mut m = Mounted::mount(&mut h, MountUnit::build);
            let us = median_us(samples_for(name), || {
                let s = m.state();
                s.frag.mark_mask(1 << MOUNT_BIND);
                let checked = lig_runtime::flush_checked(s, &mut h);
                black_box(checked.is_ok());
            });
            let _ = m.dispose(&mut h);
            us
        }
        "runtime_registry_lifecycle" => {
            // The registry's full scene lifecycle: two units mounted into
            // the container, one save-tick through the trait object, the
            // scene tick (`flush_all`), the scene teardown (`dispose_all`)
            // — the bench drives the same body. The per-unit cost the
            // mount seam's row bounds rides inside this one.
            median_us(samples_for(name), || {
                let mut h = CountingHost { commits: 0 };
                let mut reg = lig_runtime::ComponentRegistry::new();
                reg.mount(&mut h, MountUnit::build);
                reg.mount(&mut h, MountUnit::build);
                let tick = reg.update(
                    lig_runtime::CompId(0),
                    &mut h,
                    |s: &mut dyn lig_runtime::ComponentUnit| {
                        s.fragment().mark_mask(1 << MOUNT_BIND);
                    },
                );
                black_box(tick.is_some());
                let scene = reg.flush_all(&mut h);
                black_box(scene.is_ok());
                reg.dispose_all(&mut h);
            })
        }
        "patch_apply_1" => median_us(samples_for(name), || {
            black_box(lig_patch::commit_table(synthetic_table(APPLY_ENTRIES)));
        }),
        "patch_dispatch_hit" => {
            // Ensure the committed table routes the safepoint (hit), then
            // measure the steady-state routed call.
            lig_patch::commit_table(synthetic_table(APPLY_ENTRIES));
            median_us(samples_for(name), || {
                black_box(lig_patch::hot_call(patchable_v0 as fn() -> u64));
            })
        }
        "gen_counter_bytes" => {
            let m = counter_module();
            let u = generate_component(&m, ComponentId::new(0)).expect("codegen");
            u.text.len() as f64
        }
        "session_observe" => session_observe(),
        "session_emit_to" => session_emit_to(),
        other => panic!("budgets: unregistered measurement {other} (sync check gap)"),
    }
}

/// The measurement registry the ledger must cover 1:1 (the sync check).
const REGISTRY: &[&str] = &[
    "lower_solid_counter",
    "lower_vue_counter",
    "canonical_json_counter",
    "codegen_counter",
    "codegen_composed",
    "codegen_branch",
    "codegen_ref",
    "codegen_else",
    "codegen_list_component",
    "codegen_list_slot",
    "codegen_for_event",
    "codegen_for_event_composed",
    "codegen_for_composed_content",
    "codegen_per_mount_fill_ref",
    "codegen_per_mount_nested_fill_ref",
    "codegen_for_event_item_branch",
    "codegen_for_event_nested",
    "codegen_for_event_cube",
    "codegen_for_event_quad",
    "codegen_for_event_penta",
    "codegen_for_event_hexa",
    "codegen_for_event_hepta",
    "codegen_for_event_octo",
    "codegen_for_event_nono",
    "codegen_for_event_dec",
    "codegen_for_event_undec",
    "codegen_for_event_dodec",
    "codegen_for_event_tredec",
    "codegen_branch_fill_child",
    "codegen_branch_fill_reactive",
    "codegen_branch_fill_attr",
    "codegen_branch_fill_class",
    "codegen_branch_fill_style",
    "codegen_branch_fill_whole_style",
    "codegen_branch_fill_event",
    "codegen_branch_fill_html",
    "codegen_branch_fill_ref",
    "codegen_branch_leg_fill_ref",
    "codegen_item_fill_ref",
    "codegen_nested_item_fill_ref",
    "codegen_item_branch_component",
    "codegen_item_branch_fill_ref",
    "codegen_item_branch_fill_ref_composed",
    "codegen_item_branch_slot",
    "session_compile_counter",
    "session_observe",
    "session_emit_mem",
    "session_emit_to",
    "session_sync",
    "session_watch_tick",
    "runtime_instantiate",
    "runtime_update_mask",
    "runtime_mount_lifecycle",
    "runtime_flush_checked_cycle",
    "runtime_dispatch_checked",
    "runtime_registry_lifecycle",
    "runtime_list_diff_keyed",
    "patch_apply_1",
    "patch_dispatch_hit",
    "gen_counter_bytes",
];

/// The enforcement decision for one measured row: bytes rows are
/// profile-independent and always enforced; time budgets are release
/// numbers — a dev run measures but does not enforce them.
fn decide(row: &BudgetRow, value: f64, dev: bool) -> &'static str {
    let enforced = row.metric == "bytes" || !dev;
    if !enforced {
        "measured (dev)"
    } else if value <= row.budget {
        "PASS"
    } else {
        "FAIL"
    }
}

/// Parse the committed ledger.
fn load_ledger(root: &Path) -> Result<Ledger, String> {
    let path = root.join(LEDGER);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let ledger: Ledger =
        toml::from_str(&text).map_err(|e| format!("parse {}: {e}", path.display()))?;
    Ok(ledger)
}

/// The ledger row count for `lig doctor`'s environment report.
pub fn load_ledger_for_doctor() -> Result<usize, String> {
    let ledger = load_ledger(&repo_root())?;
    Ok(ledger.budget.len())
}

/// The budget gate (`lig budgets`): load the ledger, keep it in sync with
/// the measurement registry, measure, and enforce.
///
/// Exit codes: 0 = within budget, 1 = violation / broken ledger.
pub fn budgets_gate() -> i32 {
    let root = repo_root();
    let ledger = match load_ledger(&root) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("budgets: {e}");
            return 1;
        }
    };

    // Forward-compat guard (fail closed): the gate measures the v1 ledger —
    // a newer schema must be opted into by a reviewed gate change, not
    // silently mis-measured.
    if ledger.schema != 1 {
        eprintln!(
            "budgets: ledger schema {} is newer than the v1 gate",
            ledger.schema
        );
        return 1;
    }

    // Sync check (the rules-sync discipline, applied to the ledger): every
    // registered measurement has exactly one row, and no row names anything
    // the gate cannot measure.
    let mut rows: BTreeMap<&str, &BudgetRow> = BTreeMap::new();
    for row in &ledger.budget {
        if row.name.is_empty() {
            eprintln!("budgets: ledger row with empty name");
            return 1;
        }
        if rows.contains_key(row.name.as_str()) {
            eprintln!("budgets: duplicate ledger row {}", row.name);
            return 1;
        }
        if !REGISTRY.contains(&row.name.as_str()) {
            eprintln!(
                "budgets: ledger row {} is not a registered measurement — known: {REGISTRY:?}",
                row.name
            );
            return 1;
        }
        if row.metric != "time" && row.metric != "bytes" {
            eprintln!("budgets: {} has unknown metric {}", row.name, row.metric);
            return 1;
        }
        if row.budget <= 0.0 {
            eprintln!("budgets: {} has a non-positive budget", row.name);
            return 1;
        }
        rows.insert(row.name.as_str(), row);
    }
    for name in REGISTRY {
        if !rows.contains_key(name) {
            eprintln!("budgets: measurement {name} has no ledger row — add one to {LEDGER}");
            return 1;
        }
    }

    // Measure + report.
    let dev = cfg!(debug_assertions);
    let mut violations: Vec<String> = Vec::new();
    let mut table = String::new();
    let _ = writeln!(
        table,
        "{:<26} {:>13} {:>13} {:>9}  status",
        "workload", "measured", "budget", "headroom"
    );
    for name in REGISTRY {
        let row = rows.get(name).expect("sync check passed");
        let value = measure(name, &root);
        let unit = if row.metric == "bytes" { "B" } else { "µs" };
        let headroom = if value > 0.0 {
            row.budget / value
        } else {
            f64::INFINITY
        };
        let status = decide(row, value, dev);
        if status == "FAIL" {
            violations.push(format!(
                "{} measured {:.1} {} > budget {:.1} {} ({})",
                name, value, unit, row.budget, unit, row.note
            ));
        }
        let _ = writeln!(
            table,
            "{name:<26} {value:>10.2} {unit:<2} {:>10.1} {unit:<2} {headroom:>8.1}×  {status}",
            row.budget
        );
    }
    print!("{table}");
    if dev {
        println!(
            "budgets: dev profile — time budgets are enforced in release runs: \
             cargo run -p lig-cli --release -- budgets"
        );
    }
    if violations.is_empty() {
        println!(
            "budgets: all {} row(s) within budget ({})",
            rows.len(),
            if dev { "bytes enforced" } else { "enforced" }
        );
        0
    } else {
        for v in &violations {
            eprintln!("budgets: VIOLATION — {v}");
        }
        eprintln!(
            "budgets: {} row(s) over budget — if this is a deliberate regression, \
             raise the ceiling in {LEDGER} and review it like code",
            violations.len()
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, metric: &str, budget: f64) -> BudgetRow {
        BudgetRow {
            name: name.to_string(),
            metric: metric.to_string(),
            budget,
            note: "test".to_string(),
        }
    }

    #[test]
    fn registry_covers_every_row_shape() {
        // The registry is the sync contract: 31 rows (M12 adds codegen_ref,
        // M11's else leg adds codegen_else, M13 adds
        // codegen_list_component, M14 adds codegen_list_slot, M15 adds
        // codegen_for_event, M16 adds session_compile_counter, M17 adds
        // codegen_for_event_composed, M18 adds
        // codegen_for_composed_content, the sink seam adds
        // session_emit_mem, the sync seam adds session_sync, the observer
        // seam adds session_observe, the session emission seam adds
        // session_emit_to, the mount seam adds runtime_mount_lifecycle,
        // the checked flush seam adds runtime_flush_checked_cycle,
        // the watch-tick seam adds session_watch_tick, the checked event
        // dispatch adds runtime_dispatch_checked, the component registry
        // adds runtime_registry_lifecycle, the per-mount fill refs add
        // codegen_per_mount_fill_ref, the mount walk's recursive capture
        // walk adds codegen_per_mount_nested_fill_ref, branch-in-item
        // events add codegen_for_event_item_branch, nested-list events add
        // codegen_for_event_nested, the branch-mount fill coordination adds
        // codegen_branch_fill_child, the cube-list zone lifts with
        // codegen_for_event_cube, the state-carrying branch-fill protocol
        // adds codegen_branch_fill_reactive, the attribute lift adds
        // codegen_branch_fill_attr, the class lift adds
        // codegen_branch_fill_class, the style lift adds
        // codegen_branch_fill_style, the whole-style protocol adds
        // codegen_branch_fill_whole_style, the quad-list zone lifts with
        // codegen_for_event_quad, the penta-list zone lifts with
        // codegen_for_event_penta, the hexa-list zone lifts with
        // codegen_for_event_hexa, the hepta-list zone lifts with
        // codegen_for_event_hepta, the octo-list zone lifts with
        // codegen_for_event_octo, the nono-list zone lifts with
        // codegen_for_event_nono, the dec-list zone lifts with
        // codegen_for_event_dec, the undec-list zone lifts with
        // codegen_for_event_undec, the event lift adds
        // codegen_branch_fill_event, the dodec-list zone lifts with
        // codegen_for_event_dodec, the tredec-list zone lifts with
        // codegen_for_event_tredec, the html lift adds
        // codegen_branch_fill_html, the ref lift adds
        // codegen_branch_fill_ref, the branch-leg receiver adds
        // codegen_branch_leg_fill_ref, the item-slot receiver adds
        // codegen_item_fill_ref, the nested item-slot receiver adds
        // codegen_nested_item_fill_ref, the branch-in-item component lift
        // adds codegen_item_branch_component, the branch-in-item leg
        // fill-ref receiver adds codegen_item_branch_fill_ref, and the
        // composed branch-in-item leg fill-ref receiver adds
        // codegen_item_branch_fill_ref_composed, and the branch-in-item slot
        // outlet adds codegen_item_branch_slot), all named, no dupes.
        assert_eq!(REGISTRY.len(), 60);
        let mut sorted: Vec<_> = REGISTRY.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), REGISTRY.len(), "registry names are unique");
    }

    #[test]
    fn sample_counts_cover_every_registered_row() {
        for name in REGISTRY {
            assert!(samples_for(name) > 0, "{name} has a sample count");
        }
    }

    #[test]
    fn ledger_parses_and_is_in_sync() {
        let ledger = load_ledger(&repo_root()).expect("committed ledger parses");
        assert!(ledger.schema >= 1, "ledger schema declared");
        let names: Vec<_> = ledger.budget.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names.len(), REGISTRY.len(), "ledger row count");
        for name in REGISTRY {
            assert!(names.contains(name), "ledger covers {name}");
        }
        for r in &ledger.budget {
            assert!(
                r.metric == "time" || r.metric == "bytes",
                "{} metric",
                r.name
            );
            assert!(r.budget > 0.0, "{} positive budget", r.name);
            assert!(r.note.len() > 8, "{} carries a provenance note", r.name);
        }
    }

    #[test]
    fn bytes_rows_enforce_in_every_profile() {
        // Bytes are profile-independent: over budget is a FAIL in dev too.
        let bytes_row = row("gen_counter_bytes", "bytes", 8192.0);
        assert_eq!(decide(&bytes_row, 9000.0, true), "FAIL");
        assert_eq!(decide(&bytes_row, 8192.0, false), "PASS");
        assert_eq!(decide(&bytes_row, 7146.0, true), "PASS");
    }

    #[test]
    fn time_rows_enforce_only_in_release() {
        let time_row = row("lower_solid_counter", "time", 100.0);
        // Dev run over the ceiling: measured, not enforced.
        assert_eq!(decide(&time_row, 264.0, true), "measured (dev)");
        // Release run over the ceiling: enforced violation.
        assert_eq!(decide(&time_row, 264.0, false), "FAIL");
        assert_eq!(decide(&time_row, 18.4, false), "PASS");
        // The boundary is inclusive (measured == budget passes).
        assert_eq!(decide(&time_row, 100.0, false), "PASS");
    }

    #[test]
    fn median_us_returns_a_plausible_median() {
        let mut counter = 0u64;
        let v = median_us(50, || {
            counter += 1;
            black_box(&counter);
        });
        assert!(v >= 0.0, "median is non-negative");
    }

    #[test]
    fn synthetic_table_maps_the_safepoint() {
        let t = synthetic_table(1);
        let old = patchable_v0 as *const () as usize as u64;
        assert_eq!(t.len(), 1);
        assert_eq!(
            t.lookup(old),
            Some(patchable_v1 as *const () as usize as u64)
        );
    }

    #[test]
    fn bytes_row_measures_the_pinned_counter_unit() {
        // The D-8-pinned counter unit is 7 146 bytes; the bytes measurement
        // must agree (a fresh generation is byte-identical).
        let v = measure("gen_counter_bytes", &repo_root());
        assert!(
            (6000.0..9000.0).contains(&v),
            "counter unit size {v} in the pinned band"
        );
    }

    #[test]
    fn time_rows_measure_finite_values() {
        for name in [
            "lower_solid_counter",
            "runtime_update_mask",
            "patch_dispatch_hit",
        ] {
            let v = measure(name, &repo_root());
            assert!(v.is_finite() && v > 0.0, "{name} measured {v}");
        }
    }
}
