//! The whole-style delivery protocol, walked end to end (ADR-0049 — the M31
//! bullet's LAST carried kind; the M33 report carries it: "the
//! `StyleProp`/`Style` families write `set_style`/`set_style_dyn` against
//! const-layout tables; their delivery spelling is its own protocol"): the
//! committed `branch_fill_whole_style` unit — the same artifact the parity
//! gate byte-pins on both frontend legs — built on the mock host. A
//! whole-object style bind (`style={theme()}` — one string-typed expression
//! carrying the whole style) inside a branch-outlet fill compiles: the
//! parent evaluates the bind in its prop-pass arm and delivers the style
//! text through the child's per-outlet mirrors (`FillVal::Str` — the value
//! IS the style text, §8.1, so no new delivered kind), and the child's
//! branch-mount arm mounts the fill AND applies it wholesale
//! (`set_style_str` — the whole-style run arm's spelling). Re-delivery
//! re-applies through the outlet's value tick without a branch flip, and a
//! child-driven branch cycle remounts the skeleton with the CURRENT mirrors
//! synchronously. Pre-M35 the shape denied with one precise reason
//! (fail-closed — the family had no application spelling anywhere, the M2
//! rule).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_whole_style
//! ```

use compile_clean::branch_fill_whole_style;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invokes the registered
    //    callback with the (still empty) mirrors: the skeleton mounts. The
    //    parent's init flush then runs the prop-pass arm, which evaluates
    //    `theme()` on the PARENT's reaction surface and delivers it through
    //    the child's setter — the value tick applies it as the fill hole's
    //    whole style, spelled `set_style_str`.
    let mut app = branch_fill_whole_style::App::build(
        &mut host,
        branch_fill_whole_style::AppProps::default(),
    );
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the whole-style fill mounted");
    assert_eq!(
        host.style_str_of(fill.hole(0)),
        Some("color: crimson"),
        "the delivered style text landed on the fill hole"
    );
    println!(
        "mount: the child's branch-mount arm mounted the parent-authored \
         skeleton; the parent's prop-pass arm delivered the whole style and \
         the value tick wrote it on the fill hole with set_style_str"
    );

    // 2. Re-delivery — a parent state change delivers a new style text; the
    //    value tick re-applies it through the SAME callback. No node is
    //    created or destroyed: the skeleton survives, only the style moves.
    let creates = host.count_kind("Create");
    app.set_theme("color: navy".into());
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        host.style_str_of(fill.hole(0)),
        Some("color: navy"),
        "the re-delivered style text re-applied"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        0,
        "a whole-style re-delivery rebuilds nothing"
    );
    println!(
        "re-delivery: the new style text crossed the props channel → the \
         value tick re-wrote the fill hole's whole style (0 rebuilds)"
    );

    // 3. Child-driven branch cycle — the flip arm mounts the fresh skeleton,
    //    hands it the CURRENT mirrors, and marks the value tick: the fill
    //    comes back with the last delivered text, synchronously, without
    //    any parent flush.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fill = branch.slot_fill(0).expect("the whole-style fill remounted");
    assert_eq!(
        host.style_str_of(fill.hole(0)),
        Some("color: navy"),
        "the fresh skeleton re-applied the current mirrors"
    );
    println!(
        "branch cycle: unmount tore the fill down with the branch; the \
         remount re-mounted the skeleton and the value tick re-applied \
         color: navy from the child's mirrors"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback (the M29 fill-first discipline, byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
