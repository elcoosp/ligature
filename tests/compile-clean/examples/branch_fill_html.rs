//! The html lift for branch-fill content, walked end to end (ADR-0061 — the
//! M46 report's carried gap, quoted: "Refs and html in branch-mount fills
//! keep the precise denial — the callback cannot capture parent refs
//! (ADR-0024 §4) and html is a host capability the record channel does not
//! carry; their protocols stay real designs, unstarted (carried,
//! unchanged)"): the committed `branch_fill_html` unit — the same artifact
//! the parity gate byte-pins on both frontend legs — built on the mock host.
//! A raw-html bind (`innerHTML={rich()}` / `v-html`, §6.2/§8.2) inside a
//! branch-outlet fill compiles: the bind's value is the html text, so the
//! parent evaluates it in its prop-pass arm and delivers it through the
//! child's per-outlet mirrors (`FillVal::Str` — the ADR-0049 whole-style
//! spelling, no new delivered kind), and the child's branch-mount arm mounts
//! the fill AND applies it wholesale (`Fragment::set_html` — the html run
//! arm's spelling, the tiered dynamic's own host commit carried on the
//! `Host` trait since M0; the profile tier was decided at admission — web
//! profiles lint LIG-W105 and lower, layout profiles keep the LIG-E117
//! denial). Re-delivery re-applies through the outlet's value tick without a
//! branch flip, and a child-driven branch cycle remounts the skeleton with
//! the CURRENT mirrors synchronously. The REF half of the carried bullet
//! rode its own lift one milestone later (ADR-0062 —
//! `cargo run -p compile-clean --example branch_fill_ref` walks the
//! parent-state channel). Pre-M47 the shape denied with one precise reason
//! (fail-closed — the M2 rule).
//!
//! Run without touching `dist/`:
//!
//! ```sh
//! cargo run -p compile-clean --example branch_fill_html
//! ```

use compile_clean::branch_fill_html;
use mock_host::MockHost;

fn main() {
    let mut host = MockHost::new();

    // 1. Build — the child's build-time branch mount invokes the registered
    //    callback with the (still empty) mirrors: the skeleton mounts. The
    //    parent's init flush then runs the prop-pass arm, which evaluates
    //    `rich()` on the PARENT's reaction surface and delivers it through
    //    the child's setter — the value tick applies it as the fill hole's
    //    html, spelled `set_html`.
    let mut app = branch_fill_html::App::build(&mut host, branch_fill_html::AppProps::default());
    let branch = app
        .panel
        .frag
        .branch(0)
        .expect("the branch mounted at build");
    let fill = branch.slot_fill(0).expect("the html fill mounted");
    assert_eq!(
        host.html_of(fill.hole(0)),
        Some("<b>bold</b>"),
        "the delivered html landed on the fill hole"
    );
    println!(
        "mount: the child's branch-mount arm mounted the parent-authored \
         skeleton; the parent's prop-pass arm delivered the html text and the \
         value tick wrote it on the fill hole with set_html"
    );

    // 2. Re-delivery — a parent state change delivers new html; the value
    //    tick re-applies it through the SAME callback. No node is created or
    //    destroyed: the skeleton survives, only the html moves.
    let creates = host.count_kind("Create");
    app.set_rich("<i>tally</i>".into());
    lig_runtime::flush(&mut app, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch still mounted");
    let fill = branch.slot_fill(0).expect("the fill survives the delivery");
    assert_eq!(
        host.html_of(fill.hole(0)),
        Some("<i>tally</i>"),
        "the re-delivered html re-applied"
    );
    assert_eq!(
        host.count_kind("Create") - creates,
        0,
        "an html re-delivery rebuilds nothing"
    );
    println!(
        "re-delivery: the new html text crossed the props channel → the value \
         tick re-wrote the fill hole's html (0 rebuilds)"
    );

    // 3. Child-driven branch cycle — the flip arm mounts the fresh skeleton,
    //    hands it the CURRENT mirrors, and marks the value tick: the fill
    //    comes back with the last delivered html, synchronously, without any
    //    parent flush.
    app.panel.set_on(false);
    lig_runtime::flush(&mut app.panel, &mut host);
    assert!(!app.panel.frag.branch_is(0), "the branch unmounted");
    app.panel.set_on(true);
    lig_runtime::flush(&mut app.panel, &mut host);
    let branch = app.panel.frag.branch(0).expect("the branch remounted");
    let fill = branch.slot_fill(0).expect("the html fill remounted");
    assert_eq!(
        host.html_of(fill.hole(0)),
        Some("<i>tally</i>"),
        "the fresh skeleton re-applied the current mirrors"
    );
    println!(
        "branch cycle: unmount tore the fill down with the branch; the \
         remount re-mounted the skeleton and the value tick re-applied \
         <i>tally</i> from the child's mirrors"
    );

    // 4. The unfilled twin rode the whole story untouched — its outlet keeps
    //    its own fallback (the M29 fill-first discipline, byte-for-behavior).
    let twin = app.panel_2.frag.branch(0).expect("the twin branch mounted");
    assert!(twin.slot_fill(0).is_none(), "the unfilled twin has no fill");
    println!("twin: unfilled outlet kept its fallback through the whole cycle");
}
