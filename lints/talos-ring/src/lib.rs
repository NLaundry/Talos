//! Enforces dependency direction for core-designated crates.

#![feature(rustc_private)]
#![warn(unused_extern_crates)]

extern crate rustc_hir;
extern crate rustc_lint;
extern crate rustc_span;

use rustc_hir::{ExprKind, ItemKind, def::Res, def_id::LOCAL_CRATE};
use rustc_lint::{LateContext, LateLintPass};
use serde::Deserialize;

mod registration {
    use super::TalosRing;

    dylint_linting::impl_late_lint! {
        /// ### What it does
        ///
        /// Fires when a core-designated crate names a foreign crate: via `use`,
        /// or via any resolved expression path. Enforces
        /// architecture.hexagonal-core requirements `inward-deps` and
        /// `ports-owned-by-core`: core depends only on itself, so every port it
        /// consumes is necessarily core-defined.
        ///
        /// ### Known problems
        ///
        /// Bare `extern crate` declarations are not checked; they cannot appear
        /// in edition-2024 code without a matching resolved path anyway.
        ///
        /// ### Configuration
        ///
        /// Scoped by `dylint.toml`:
        ///
        /// ```toml
        /// [talos_ring]
        /// core_crates = ["talos_core"]
        /// ```
        pub TALOS_RING,
        Deny,
        "core crates must not name external crates; effects cross into core through core-owned ports",
        TalosRing::new()
    }
}

#[derive(Deserialize, Default)]
struct RingConfig {
    #[serde(default)]
    core_crates: Vec<String>,
}

struct TalosRing {
    config: RingConfig,
}

impl TalosRing {
    fn new() -> Self {
        Self {
            config: dylint_linting::config_or_default(env!("CARGO_PKG_NAME")),
        }
    }

    fn is_core_crate(&self, cx: &LateContext<'_>) -> bool {
        let name = cx.tcx.crate_name(LOCAL_CRATE).to_string();
        self.config.core_crates.iter().any(|c| c == &name)
    }

    fn check_res(cx: &LateContext<'_>, res: Option<Res>, span: rustc_span::Span) {
        let Some(Res::Def(_, def_id)) = res else {
            return;
        };
        if def_id.is_local() {
            return;
        }
        let krate_name = cx.tcx.crate_name(def_id.krate).to_string();
        if matches!(krate_name.as_str(), "std" | "core" | "alloc" | "proc_macro") {
            return;
        }
        cx.tcx.dcx().span_err(
            span,
            format!(
                "core names external crate `{krate_name}`; obtain it through a \
                 port defined in core (architecture.hexagonal-core)"
            ),
        );
    }
}

impl<'tcx> LateLintPass<'tcx> for TalosRing {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx rustc_hir::Item<'tcx>) {
        if !self.is_core_crate(cx) {
            return;
        }
        if let ItemKind::Use(path, _) = item.kind {
            // `path.res` is per-namespace; a foreign crate named in any
            // namespace is a violation.
            for res in path.res.iter().copied() {
                Self::check_res(cx, res, item.span);
            }
        }
    }

    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx rustc_hir::Expr<'tcx>) {
        if !self.is_core_crate(cx) {
            return;
        }
        if let ExprKind::Path(qpath) = expr.kind {
            let res = cx.typeck_results().qpath_res(&qpath, expr.hir_id);
            Self::check_res(cx, Some(res), expr.span);
        }
    }
}
