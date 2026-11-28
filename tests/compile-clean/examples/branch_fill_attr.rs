//! The attribute lift for branch-fill content, walked end to end (ADR-0046 —
//! the M31 report's carried gap: "Attribute/class/style binds in branch-fill
//! content keep the denial (the `FillVal` family does not carry their
//! kinds; each is its own admission lift)"): the committed
//! `branch_fill_attr` unit — the same artifact the parity gate byte-pins on
//! both frontend legs — built on the mock host. An attribute bind inside a
//! branch-outlet fill compiles: the parent evaluates the bind in its
//! prop-pass arm and delivers the value through the child's per-outlet
//! mirrors (`FillVal::Num`), the child's branch-mount arm mounts the fill
//! AND writes the attribute under its key, re-delivery re-applies through
//! the outlet's value tick without a branch flip, and a child-driven branch
//! cycle remounts the skeleton with the CURRENT mirrors synchronously.
//! Pre-M32 the shape denied with one precise codegen reason (fail-closed —
//! the callback could not apply attribute binds, ADR-0024 §4).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_attr
//! ```

use compile_clean::branch_fill_attr;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invokes the registered
    //    callback with the (still empty) mirrors: the skeleton mounts. The
    //    parent's init flush then runs the prop-pass arm, which evaluates
    //    `count()` on the PARENT's reaction surface and delivers it through
    //    the child's setter — the value tick applies it as `AttrVal::Num`
    //    under the bind's key.
    let mut app = branch_fill_attr::App::build(&mut host, branch_fill_attr::AppProps::default());
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the attribute fill mounted");
    assert_eq!(
        host.attr_of(fill.hole(0), "data-count"),
        Some(Some("7")),
        "the delivered attribute value landed under its key"
    );
    println!(
        "mount: the child's branch-mount arm mounted the parent-authored \
         skeleton; the parent's prop-pass arm delivered count=7 and the \
         value tick wrote it as data-count=\"7\""
    );

    // 2. Re-delivery — a parent state change delivers a new value; the
    //    value tick re-applies it through the SAME callback. No node is
    //    created or destroyed: the skeleton survives, only the attribute
    //    moves.
    let creates = host.count_kind("Create");
    app.set_count(42);
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        host.attr_of(fill.hole(0), "data-count"),
        Some(Some("42")),
        "the re-delivered attribute value re-applied"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        0,
        "an attribute re-delivery rebuilds nothing"
    );
    println!(
        "re-delivery: count=42 crossed the props channel → the value tick \
         re-wrote data-count=\"42\" (0 rebuilds)"
    );

    // 3. Child-driven branch cycle — the flip arm mounts the fresh skeleton,
    //    hands it the CURRENT mirrors, and marks the value tick: the fill
    //    comes back with the last delivered attribute, synchronously, without
    //    any parent flush.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fill = branch.slot_fill(0).expect("the attribute fill remounted");
    assert_eq!(
        host.attr_of(fill.hole(0), "data-count"),
        Some(Some("42")),
        "the fresh skeleton re-applied the current mirrors"
    );
    println!(
        "branch cycle: unmount tore the fill down with the branch; the \
         remount re-mounted the skeleton and the value tick re-applied \
         data-count=\"42\" from the child's mirrors"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback (the M29 fill-first discipline, byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
