//! Rejects ambient effects in core-designated crates.

#![feature(rustc_private)]
#![warn(unused_extern_crates)]

extern crate rustc_hir;
extern crate rustc_lint;
extern crate rustc_span;

use rustc_hir::{ExprKind, def::DefKind, def::Res};
use rustc_lint::{LateContext, LateLintPass};
use rustc_span::Span;
use serde::Deserialize;

mod registration {
    use super::TalosPurity;

    dylint_linting::impl_late_lint! {
        /// ### What it does
        ///
        /// Fires when a core-designated crate reaches an ambient effect: reading
        /// the clock, the filesystem, the network, environment variables, or
        /// spawning processes. All such effects must enter core through injected
        /// ports (architecture.hexagonal-core: `no-ambient-effects`).
        ///
        /// ### Known problems
        ///
        /// Detects known ambient call paths at name-resolution level; effects
        /// hidden behind permitted dependencies need new entries over time.
        ///
        /// ### Configuration
        ///
        /// Scoped by `dylint.toml`:
        ///
        /// ```toml
        /// [talos_purity]
        /// core_crates = ["talos_core"]
        /// ```
        pub TALOS_PURITY,
        Deny,
        "core crates must obtain time, I/O, randomness, and environment through injected ports",
        TalosPurity::new()
    }
}

/// Ambient paths banned in core. Prefix rules (ending in `::`) match any
/// definition path starting with them; the rest match the resolved
/// definition path's tail (`tcx.def_path_str`).
const BANNED_PREFIXES: &[&str] = &["std::fs::", "std::net::"];
const BANNED_TAILS: &[&str] = &[
    // clock / time
    "SystemTime::now",
    "SystemTime::duration_since",
    "Instant::now",
    "thread::sleep",
    // environment / process
    "env::var",
    "env::vars",
    "env::set_var",
    "env::remove_var",
    "process::Command::new",
];

#[derive(Deserialize, Default, Debug)]
struct PurityConfig {
    #[serde(default)]
    core_crates: Vec<String>,
}

struct TalosPurity {
    config: PurityConfig,
}

impl TalosPurity {
    fn new() -> Self {
        Self {
            config: dylint_linting::config_or_default(env!("CARGO_PKG_NAME")),
        }
    }

    fn is_core_crate(&self, cx: &LateContext<'_>) -> bool {
        let name = cx
            .tcx
            .crate_name(rustc_span::def_id::LOCAL_CRATE)
            .to_string();
        self.config.core_crates.iter().any(|c| c == &name)
    }

    fn check_def(cx: &LateContext<'_>, did: rustc_span::def_id::DefId, span: Span) {
        let path = cx.tcx.def_path_str(did);
        let banned = BANNED_PREFIXES.iter().any(|p| path.starts_with(p))
            || BANNED_TAILS.iter().any(|t| path.ends_with(t));
        if banned {
            cx.tcx.dcx().span_err(
                span,
                format!(
                    "`{path}` reads ambient state; inject it through a port \
                     defined in core (architecture.hexagonal-core)"
                ),
            );
        }
    }
}

impl<'tcx> LateLintPass<'tcx> for TalosPurity {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx rustc_hir::Expr<'tcx>) {
        if !self.is_core_crate(cx) {
            return;
        }
        match expr.kind {
            ExprKind::Call(callee, _) => {
                // Associated-function calls (`Type::now()`) resolve through
                // typeck; free functions fall back to qpath resolution.
                if let Some((kind, did)) = cx.typeck_results().type_dependent_def(callee.hir_id) {
                    if matches!(kind, DefKind::AssocFn | DefKind::Fn | DefKind::Ctor(..)) {
                        Self::check_def(cx, did, expr.span);
                    }
                } else if let ExprKind::Path(qpath) = callee.kind {
                    let res = cx.typeck_results().qpath_res(&qpath, callee.hir_id);
                    if let Res::Def(kind, did) = res
                        && matches!(kind, DefKind::Fn | DefKind::AssocFn | DefKind::Ctor(..))
                    {
                        Self::check_def(cx, did, expr.span);
                    }
                }
            }
            ExprKind::MethodCall(..) => {
                if let Some((kind, did)) = cx.typeck_results().type_dependent_def(expr.hir_id)
                    && matches!(kind, DefKind::AssocFn)
                {
                    Self::check_def(cx, did, expr.span);
                }
            }
            _ => {}
        }
    }
}
// touch 1787529026
// force 1787529931
