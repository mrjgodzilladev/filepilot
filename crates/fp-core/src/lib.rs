#![deny(unsafe_code)]
//! Núcleo de aplicação independente de UI: planejamento, varredura e validação
//! de payloads. Não conhece Tauri, Svelte, SQLite de journal nem detalhes de
//! apresentação.

pub mod casefold;
pub mod duplicates;
pub mod error;
pub mod fold;
pub mod planner;
pub mod query;
pub mod report;
pub mod scanner;
pub mod validation;

pub use duplicates::{
    ContentHasher, DuplicateCandidateGroup, DuplicateConfidence, DuplicateGroup, DuplicateOptions,
    DuplicateReport, HashError, confirm_duplicates, size_candidates,
};
pub use error::CoreError;
pub use fold::fold_case;
pub use planner::{PathProbe, PlanRequest, ProbeResult, build_plan};
pub use query::{
    ExtensionStat, GroupingMode, HardlinkGroup, Inventory, SearchFilters, SortDirection, SortKey,
    filter, group, hardlink_groups, inventory, large_files, matches, sorted,
};
pub use report::{PlanSummary, SpaceCheck, check_space, render_preview, summarize};
pub use scanner::{
    ScanOptions, ScanProgress, ScanReport, ScanSignal, ScannedEntry, scan_root,
    scan_root_controlled,
};
