//! Codegen benchmark (§14.2 `codegen`): `quote!` → `syn::File` →
//! `prettyplease` on the M0 reference workload. Byte-reproducibility (D-8) is
//! gated separately by `lig reproducibility`; this measures throughput.

use criterion::{Criterion, criterion_group, criterion_main};
use lig_codegen::generate_component;
use lig_core::id::ComponentId;
use lig_parse_solid::tests_support::COUNTER_TSX;
use std::hint::black_box;

/// Lower the counter fixture once, then time repeated codegen of the same IR.
fn bench_codegen(c: &mut Criterion) {
    let module = lig_parse_solid::lower_module(COUNTER_TSX, "counter.tsx").expect("counter lowers");
    c.bench_function("codegen/counter", |b| {
        b.iter(|| {
            black_box(generate_component(black_box(&module), ComponentId::new(0)))
                .expect("counter codegens");
        });
    });
}

/// Lower the composed slot-content fixture once (M9: component-in-content +
/// nested outlets — the ctx classification walk, the recursive mount walk,
/// and the grandchild inserts ride the module pipeline), then time repeated
/// codegen of the same IR.
fn bench_codegen_composed(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/slots-component/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "slots-component.tsx").expect("fixture lowers");
    c.bench_function("codegen/composed", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module))).expect("composed codegens");
        });
    });
}

/// Lower the branch-assembly fixture once (M10: per-mount component identity
/// plus branch-time slot assembly — the Option-field rebuild/dispose arms,
/// the assembly walk emission, and the widened mount masks ride the module
/// pipeline), then time repeated codegen of the same IR.
fn bench_codegen_branch(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/slots-branch-component/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "slots-branch-component.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module))).expect("branch codegens");
        });
    });
}

/// Lower the template-ref fixture once (M12: the Ref capture contract —
/// the ref-field declaration, the sentinel init, and the build-body capture
/// ride the module pipeline), then time repeated codegen of the same IR.
fn bench_codegen_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/template-ref/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "template-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module))).expect("ref codegens");
        });
    });
}

/// Lower the else-leg fixture once (M11: the else leg — the tracked-leg
/// mounting arms, the per-leg assembly/marking emission, and the leg-guarded
/// captures ride the module pipeline), then time repeated codegen of the
/// same IR.
fn bench_codegen_else(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/show-else/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "show-else.tsx").expect("fixture lowers");
    c.bench_function("codegen/else", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module))).expect("else codegens");
        });
    });
}

/// Lower the list-component fixture once (M13: per-item instance identity —
/// the `Vec<Option<Child>>` store, the plan-op mirroring in the reconcile,
/// and the per-item children replay ride the module pipeline), then time
/// repeated codegen of the same IR.
fn bench_codegen_list_component(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/list-component/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "list-component.tsx").expect("fixture lowers");
    c.bench_function("codegen/list-component", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("list-component codegens");
        });
    });
}

/// Lower the list-slot fixture once (M14: per-item slot assembly — the
/// per-item fallback mount in the item replay, the item-bound bind emission,
/// and the reaction filtering ride the module pipeline), then time repeated
/// codegen of the same IR.
fn bench_codegen_list_slot(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/list-slot/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "list-slot.tsx").expect("fixture lowers");
    c.bench_function("codegen/list-slot", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("list-slot codegens");
        });
    });
}

/// Lower the for-event fixture once (M15: per-item event dispatch — the
/// index-addressed fire fns with the item-substituted handler bodies, the
/// per-item attach arms in both plans' insert paths, and the run-dispatch
/// filtering ride the module pipeline), then time repeated codegen of the
/// same IR.
fn bench_codegen_for_event(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event codegens");
        });
    });
}

/// Lower the composed-event fixture once (M17: per-item event dispatch on
/// composed list bodies — the ctx-classified composed reconcile emission, the
/// receiver-parameterized attach arms, and the list-carrying branch's mount
/// mark ride the module pipeline), then time repeated codegen of the same
/// IR.
fn bench_codegen_for_event_composed(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-composed/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "for-event-composed.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-composed", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-composed codegens");
        });
    });
}

/// Lower the composed-content fixture once (M18: per-item events + slot
/// assembly on composed CONTENT list bodies — the fill-carried composed
/// reconcile, the per-mount fill assembly in the mounting arm, the
/// receiver-guarded ctx unwraps, and the per-item fire fn ride the module
/// pipeline), then time repeated codegen of the same IR.
fn bench_codegen_for_composed_content(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-composed-content/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "for-composed-content.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-composed-content", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-composed-content codegens");
        });
    });
}

/// Lower the per-mount-fill-ref fixture once (M25: the ref-composed guard —
/// the mount-time ref captures riding the mounting arm's leg walk and the
/// build-body split ride the module pipeline), then time repeated codegen of
/// the same IR.
fn bench_codegen_per_mount_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/per-mount-fill-ref/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "per-mount-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/per-mount-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("per-mount-fill-ref codegens");
        });
    });
}

/// Lower the per-mount-nested-fill-ref fixture once (M26: the mount walk's
/// recursive capture walk — the nested outlet mounts, the nested events and
/// the nested ref captures compose onto the per-mount leg walk), then time
/// repeated codegen of the same IR.
fn bench_codegen_per_mount_nested_fill_ref(c: &mut Criterion) {
    let src =
        include_str!("../../../fixtures/conformance/per-mount-nested-fill-ref/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "per-mount-nested-fill-ref.tsx")
        .expect("fixture lowers");
    c.bench_function("codegen/per-mount-nested-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("per-mount-nested-fill-ref codegens");
        });
    });
}

/// Lower the branch-in-item fixture once (M27: the per-item branch mount —
/// the item replay's flip arm, the per-item leg tracker mirrored by the
/// keyed plan ops, and the mount-time attach arms ride generate_module).
fn bench_codegen_for_event_item_branch(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-item-branch/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "for-event-item-branch.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-item-branch", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-item-branch codegens");
        });
    });
}

/// Lower the nested-list fixture once (M28: the per-item × per-item mount —
/// the inner reconcile called from the item replay, the inner keyed plan on
/// the item fragment's own list table, and the index-pair fire fns ride
/// generate_module).
fn bench_codegen_for_event_nested(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-nested/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "for-event-nested.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-nested", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-nested codegens");
        });
    });
}

/// Lower the branch-fill fixture once (M29: the branch-mount fill
/// coordination — the child's fill-callback arm, the props-channel wiring,
/// and the two use-site panels ride generate_module).
/// Lower the cube-list fixture once (M30: the per-item³ mount — the L3
/// reconcile called from the inner replay, the L3 keyed plan on the inner
/// item fragment's own list table, and the index-triple fire fns ride
/// generate_module).
fn bench_codegen_for_event_cube(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-cube/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-cube.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-cube", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-cube codegens");
        });
    });
}

/// Lower the quad-list fixture once (M36: the per-item⁴ mount — the L4
/// reconcile called from the cube replay, the L4 keyed plan on the cube
/// item fragment's own list table, and the index-quad fire fns ride
/// generate_module).
fn bench_codegen_for_event_quad(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-quad/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-quad.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-quad", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-quad codegens");
        });
    });
}

/// Lower the penta-list fixture once (M37: the per-item⁵ mount — the L5
/// reconcile called from the quad replay, the L5 keyed plan on the quad
/// item fragment's own list table, and the index-quint fire fns ride
/// generate_module).
fn bench_codegen_for_event_penta(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-penta/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-penta.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-penta", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-penta codegens");
        });
    });
}

/// Lower the hexa-list fixture once (M38: the per-item⁶ mount — the L6
/// reconcile called from the penta replay, the L6 keyed plan on the penta
/// item fragment's own list table, and the index-hexa fire fns ride
/// generate_module).
fn bench_codegen_for_event_hexa(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-hexa/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-hexa.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-hexa", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-hexa codegens");
        });
    });
}

/// Lower the hepta-list fixture once (M39: the per-item⁷ mount — the L7
/// reconcile called from the hexa replay, the L7 keyed plan on the hexa
/// item fragment's own list table, and the index-hepta fire fns ride
/// generate_module).
fn bench_codegen_for_event_hepta(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-hepta/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-hepta.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-hepta", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-hepta codegens");
        });
    });
}

/// Lower the octo-list fixture once (M41: the per-item⁸ mount — the L8
/// reconcile called from the hepta replay, the L8 keyed plan on the hepta
/// item fragment's own list table, and the index-oct fire fns ride
/// generate_module).
fn bench_codegen_for_event_octo(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-octo/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-octo.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-octo", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-octo codegens");
        });
    });
}

/// Lower the nono-list fixture once (M42: the per-item⁹ mount — the L9
/// reconcile called from the octo replay, the L9 keyed plan on the octo
/// item fragment's own list table, and the index-non fire fns ride
/// generate_module).
fn bench_codegen_for_event_nono(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-nono/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-nono.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-nono", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-nono codegens");
        });
    });
}

/// Lower the dec-list fixture once (M43: the per-item¹⁰ mount — the L10
/// reconcile called from the nono replay, the L10 keyed plan on the nono
/// item fragment's own list table, and the index-dec fire fns ride
/// generate_module).
fn bench_codegen_for_event_dec(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-dec/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-dec.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-dec", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-dec codegens");
        });
    });
}

/// Lower the undec-list fixture once (M44: the per-item¹¹ mount — the L11
/// reconcile called from the dec replay, the L11 keyed plan on the dec
/// item fragment's own list table, and the index-undec fire fns ride
/// generate_module).
fn bench_codegen_for_event_undec(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-undec/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-undec.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-undec", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-undec codegens");
        });
    });
}

/// Lower the dodec-list fixture once (M45: the per-item¹² mount — the L12
/// reconcile called from the undec replay, the L12 keyed plan on the undec
/// item fragment's own list table, and the index-dodec fire fns ride
/// generate_module).
fn bench_codegen_for_event_dodec(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-dodec/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "for-event-dodec.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-dodec", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-dodec codegens");
        });
    });
}

/// Lower the tredec-list fixture once (M46: the per-item¹³ mount — the L13
/// reconcile called from the dodec replay, the L13 keyed plan on the dodec
/// item fragment's own list table, and the index-tredec fire fns ride
/// generate_module).
fn bench_codegen_for_event_tredec(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/for-event-tredec/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "for-event-tredec.tsx").expect("fixture lowers");
    c.bench_function("codegen/for-event-tredec", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("for-event-tredec codegens");
        });
    });
}

/// Lower the reactive branch-fill fixture once (ADR-0045: the state-carrying
/// protocol — the value-delivering prop-pass arm, the per-outlet mirrors,
/// setter and value tick ride generate_module).
fn bench_codegen_branch_fill_reactive(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-reactive/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-reactive.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-reactive", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-reactive codegens");
        });
    });
}

fn bench_codegen_branch_fill_child(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-child/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-child.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-child", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-child codegens");
        });
    });
}

/// Lower the attribute branch-fill fixture once (ADR-0046: the attribute
/// lift for branch-fill content — the attr-bind delivery spelling, the
/// per-outlet mirrors and the `set_attr` application arms ride
/// generate_module).
fn bench_codegen_branch_fill_attr(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-attr/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-attr.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-attr", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-attr codegens");
        });
    });
}

/// Lower the class branch-fill fixture once (ADR-0047: the class lift for
/// branch-fill content — the class-bind delivery spelling, the per-outlet
/// mirrors and the `set_class` application arm ride generate_module).
fn bench_codegen_branch_fill_class(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-class/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-class.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-class", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-class codegens");
        });
    });
}

/// Lower the style branch-fill fixture once (ADR-0048: the style lift for
/// branch-fill content — the style-bind delivery spelling, the per-outlet
/// mirrors and the `set_style_dyn` application arm ride generate_module).
fn bench_codegen_branch_fill_style(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-style/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-style.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-style", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-style codegens");
        });
    });
}

/// Lower the whole-style branch-fill fixture once (ADR-0049: the
/// whole-style delivery protocol — the whole-style delivery spelling in the
/// prop-pass arm, the per-outlet mirrors and the `set_style_str`
/// application arm ride generate_module).
fn bench_codegen_branch_fill_whole_style(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-whole-style/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-whole-style.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-whole-style", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-whole-style codegens");
        });
    });
}

fn bench_codegen_branch_fill_event(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-event/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-event.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-event", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-event codegens");
        });
    });
}

/// Lower the html branch-fill fixture once (ADR-0061: the html lift — the
/// delivered-html prop-pass spelling, the per-outlet mirrors and the
/// `set_html` application arm ride generate_module).
fn bench_codegen_branch_fill_html(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-html/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-fill-html.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-html", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-html codegens");
        });
    });
}

/// Lower the ref branch-fill fixture once (ADR-0062: the ref lift — the
/// capture section on the mounted fill and the parent's build/prop-pass
/// pulls ride generate_module).
fn bench_codegen_branch_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-fill-ref/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "branch-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-fill-ref codegens");
        });
    });
}

/// Lower the branch-leg ref fixture once (ADR-0063: the branch-leg receiver —
/// the mounting arm's guarded pull and the delivery arm's re-pull ride
/// generate_module).
fn bench_codegen_branch_leg_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/branch-leg-fill-ref/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "branch-leg-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/branch-leg-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("branch-leg-fill-ref codegens");
        });
    });
}

fn bench_codegen_item_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/item-fill-ref/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "item-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/item-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("item-fill-ref codegens");
        });
    });
}

fn bench_codegen_nested_item_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/nested-item-fill-ref/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "nested-item-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/nested-item-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("nested-item-fill-ref codegens");
        });
    });
}

fn bench_codegen_item_branch_component(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/item-branch-component/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "item-branch-component.tsx").expect("fixture lowers");
    c.bench_function("codegen/item-branch-component", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("item-branch-component codegens");
        });
    });
}

/// Lower the branch-in-item leg fill-ref fixture once (M53: a ref in a leg
/// use's branch-fill pulled per item × per mount through the item replay's
/// branch arm — the per-use ref store, the keyed plan's mirrors, and the
/// flip/replay pulls ride `generate_module`), then time repeated codegen.
fn bench_codegen_item_branch_fill_ref(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/item-branch-fill-ref/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "item-branch-fill-ref.tsx").expect("fixture lowers");
    c.bench_function("codegen/item-branch-fill-ref", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("item-branch-fill-ref codegens");
        });
    });
}

/// Lower the COMPOSED branch-in-item leg fill-ref fixture once (M54: a ref
/// in a leg use's branch-fill on a COMPOSED list body — the For lives on the
/// mounted then-leg of App's `Show when={on}`, so the reconcile is the
/// receiver-parameterized associated fn; the per-item × per-mount ref store
/// threads as a `&mut Vec` param, the keyed plan's mirrors, and the shared
/// `apply_item_f` flip/replay pulls ride `generate_module`), then time
/// repeated codegen.
fn bench_codegen_item_branch_fill_ref_composed(c: &mut Criterion) {
    let src =
        include_str!("../../../fixtures/conformance/item-branch-fill-ref-composed/input.solid.tsx");
    let module = lig_parse_solid::lower_module(src, "item-branch-fill-ref-composed.tsx")
        .expect("fixture lowers");
    c.bench_function("codegen/item-branch-fill-ref-composed", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("item-branch-fill-ref-composed codegens");
        });
    });
}

/// Lower the branch-in-item slot-outlet fixture once (M55: a `<Slot>` outlet
/// on a DIRECT If leg of a For body mounts its own fallback onto the leg's
/// branch fragment per item × per mount — the flip's `branch_slot_build`
/// helper mounts the fallback + applies the item-bound binds, the replay's
/// `branch_slot_replay` re-applies them, and the branch unmount's teardown
/// recurses into the slot; the leg-surface admission + the per-item-slot
/// reaction filtering ride `generate_module` on top of the M14 direct-body
/// slot assembly), then time repeated codegen.
fn bench_codegen_item_branch_slot(c: &mut Criterion) {
    let src = include_str!("../../../fixtures/conformance/item-branch-slot/input.solid.tsx");
    let module =
        lig_parse_solid::lower_module(src, "item-branch-slot.tsx").expect("fixture lowers");
    c.bench_function("codegen/item-branch-slot", |b| {
        b.iter(|| {
            black_box(lig_codegen::generate_module(black_box(&module)))
                .expect("item-branch-slot codegens");
        });
    });
}

criterion_group!(
    benches,
    bench_codegen,
    bench_codegen_composed,
    bench_codegen_branch,
    bench_codegen_ref,
    bench_codegen_else,
    bench_codegen_list_component,
    bench_codegen_list_slot,
    bench_codegen_for_event,
    bench_codegen_for_event_composed,
    bench_codegen_for_composed_content,
    bench_codegen_per_mount_fill_ref,
    bench_codegen_per_mount_nested_fill_ref,
    bench_codegen_for_event_item_branch,
    bench_codegen_for_event_nested,
    bench_codegen_for_event_cube,
    bench_codegen_for_event_quad,
    bench_codegen_for_event_penta,
    bench_codegen_for_event_hexa,
    bench_codegen_for_event_hepta,
    bench_codegen_for_event_octo,
    bench_codegen_for_event_nono,
    bench_codegen_for_event_dec,
    bench_codegen_for_event_undec,
    bench_codegen_for_event_dodec,
    bench_codegen_for_event_tredec,
    bench_codegen_branch_fill_child,
    bench_codegen_branch_fill_reactive,
    bench_codegen_branch_fill_attr,
    bench_codegen_branch_fill_class,
    bench_codegen_branch_fill_style,
    bench_codegen_branch_fill_whole_style,
    bench_codegen_branch_fill_event,
    bench_codegen_branch_fill_html,
    bench_codegen_branch_fill_ref,
    bench_codegen_branch_leg_fill_ref,
    bench_codegen_item_fill_ref,
    bench_codegen_nested_item_fill_ref,
    bench_codegen_item_branch_component,
    bench_codegen_item_branch_fill_ref,
    bench_codegen_item_branch_fill_ref_composed,
    bench_codegen_item_branch_slot
);
criterion_main!(benches);
