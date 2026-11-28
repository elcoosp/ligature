//! The style lift for branch-fill content, walked end to end (ADR-0048 —
//! the M31 bullet's LAST kind; the M33 report carries it: "Style binds in
//! branch-fill content keep the denial … their delivery spelling is its own
//! protocol"): the committed `branch_fill_style` unit — the same artifact
//! the parity gate byte-pins on both frontend legs — built on the mock
//! host. A style-prop bind inside a branch-outlet fill compiles: the parent
//! evaluates the bind in its prop-pass arm and delivers the value through
//! the child's per-outlet mirrors (`FillVal::Str` — a style prop's value is
//! a string, so no new delivered kind), and the child's branch-mount arm
//! mounts the fill AND writes the style prop (`set_style_dyn` under the
//! walk-derived prop id — the same spelling the style run arm writes).
//! Re-delivery re-applies through the outlet's value tick without a branch
//! flip, and a child-driven branch cycle remounts the skeleton with the
//! CURRENT mirrors synchronously. Pre-M34 the shape denied with one precise
//! codegen reason (fail-closed — the callback could not apply style binds,
//! ADR-0024 §4).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_style
//! ```

use compile_clean::branch_fill_style;
use mock_host::MockHost;

fn last_style_value(host: &MockHost, node: lig_runtime::NodeId) -> Option<String> {
    host.style_dyn_of(node)
        .and_then(|props| props.last().map(|(_, v)| v.clone()))
}

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invokes the registered
    //    callback with the (still empty) mirrors: the skeleton mounts. The
    //    parent's init flush then runs the prop-pass arm, which evaluates
    //    `color()` on the PARENT's reaction surface and delivers it through
    //    the child's setter — the value tick applies it as the hole's style
    //    prop, spelled `set_style_dyn` under the walk-derived prop id.
    let mut app = branch_fill_style::App::build(&mut host, branch_fill_style::AppProps::default());
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the style fill mounted");
    assert_eq!(
        last_style_value(&host, fill.hole(0)).as_deref(),
        Some("crimson"),
        "the delivered style value landed on the fill hole"
    );
    println!(
        "mount: the child's branch-mount arm mounted the parent-authored \
         skeleton; the parent's prop-pass arm delivered color=crimson and \
         the value tick wrote it as the fill hole's style prop"
    );

    // 2. Re-delivery — a parent state change delivers a new value; the
    //    value tick re-applies it through the SAME callback. No node is
    //    created or destroyed: the skeleton survives, only the style moves.
    let creates = host.count_kind("Create");
    app.set_color("navy".into());
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        last_style_value(&host, fill.hole(0)).as_deref(),
        Some("navy"),
        "the re-delivered style value re-applied"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        0,
        "a style re-delivery rebuilds nothing"
    );
    println!(
        "re-delivery: color=navy crossed the props channel → the value tick \
         re-wrote the fill hole's style prop (0 rebuilds)"
    );

    // 3. Child-driven branch cycle — the flip arm mounts the fresh skeleton,
    //    hands it the CURRENT mirrors, and marks the value tick: the fill
    //    comes back with the last delivered value, synchronously, without
    //    any parent flush.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fill = branch.slot_fill(0).expect("the style fill remounted");
    assert_eq!(
        last_style_value(&host, fill.hole(0)).as_deref(),
        Some("navy"),
        "the fresh skeleton re-applied the current mirrors"
    );
    println!(
        "branch cycle: unmount tore the fill down with the branch; the \
         remount re-mounted the skeleton and the value tick re-applied \
         color=navy from the child's mirrors"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback (the M29 fill-first discipline, byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
