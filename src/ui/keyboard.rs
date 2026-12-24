use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::keycodes::{cap_legend, is_legacy_rgb, kc_title};
use crate::profile::{fit_key_colors, Profile};
use crate::sampler::{FullConfig, Snapshot};
use crate::ui::theme::{
    ACCENT, BORDER, CYAN, DANGER, GOOD, INK, INK_3, KEYCAP, KEYCAP_BEVEL, NESTED_BG, PANEL_BG,
    RADIUS_PANEL, WARN,
};

/// Travel of the switch, matching the sampler and the device's range.
pub const FULL_TRAVEL_MM: f32 = 3.5;

#[derive(Debug, Clone, Copy)]
pub struct KeyPos {
    pub row: usize,
    pub col: usize,
    pub width_u: f32,
}

pub const LAYOUT_65: &[&[KeyPos]] = &[
    &[
        KeyPos {
            row: 0,
            col: 0,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 12,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 13,
            width_u: 2.0,
        },
        KeyPos {
            row: 0,
            col: 14,
            width_u: 1.0,
        },
    ],
    &[
        KeyPos {
            row: 1,
            col: 0,
            width_u: 1.5,
        },
        KeyPos {
            row: 1,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 12,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 13,
            width_u: 1.5,
        },
        KeyPos {
            row: 1,
            col: 14,
            width_u: 1.0,
        },
    ],
    &[
        KeyPos {
            row: 2,
            col: 0,
            width_u: 1.75,
        },
        KeyPos {
            row: 2,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 13,
            width_u: 2.25,
        },
        KeyPos {
            row: 2,
            col: 14,
            width_u: 1.0,
        },
    ],
    &[
        KeyPos {
            row: 3,
            col: 0,
            width_u: 2.25,
        },
        KeyPos {
            row: 3,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 12,
            width_u: 1.75,
        },
        KeyPos {
            row: 3,
            col: 13,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 14,
            width_u: 1.0,
        },
    ],
    &[
        KeyPos {
            row: 4,
            col: 0,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 1,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 2,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 6,
            width_u: 6.25,
        },
        KeyPos {
            row: 4,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 4,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 4,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 4,
            col: 12,
            width_u: 1.0,
        },
        KeyPos {
            row: 4,
            col: 13,
            width_u: 1.0,
        },
        KeyPos {
            row: 4,
            col: 14,
            width_u: 1.0,
        },
    ],
];

pub const LAYOUT_60: &[&[KeyPos]] = &[
    &[
        KeyPos {
            row: 0,
            col: 0,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 12,
            width_u: 1.0,
        },
        KeyPos {
            row: 0,
            col: 13,
            width_u: 2.0,
        },
    ],
    &[
        KeyPos {
            row: 1,
            col: 0,
            width_u: 1.5,
        },
        KeyPos {
            row: 1,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 12,
            width_u: 1.0,
        },
        KeyPos {
            row: 1,
            col: 13,
            width_u: 1.5,
        },
    ],
    &[
        KeyPos {
            row: 2,
            col: 0,
            width_u: 1.75,
        },
        KeyPos {
            row: 2,
            col: 1,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 2,
            col: 13,
            width_u: 2.25,
        },
    ],
    &[
        KeyPos {
            row: 3,
            col: 0,
            width_u: 2.25,
        },
        KeyPos {
            row: 3,
            col: 2,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 3,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 4,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 5,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 6,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 7,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 8,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 9,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 10,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 11,
            width_u: 1.0,
        },
        KeyPos {
            row: 3,
            col: 13,
            width_u: 2.75,
        },
    ],
    &[
        KeyPos {
            row: 4,
            col: 0,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 1,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 2,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 6,
            width_u: 6.25,
        },
        KeyPos {
            row: 4,
            col: 10,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 11,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 12,
            width_u: 1.25,
        },
        KeyPos {
            row: 4,
            col: 13,
            width_u: 1.25,
        },
    ],
];

/// Switch positions according to the drawn layout, for firmware that cannot say.
/// Boards without a layout table count every position.
pub fn layout_mask(rows: usize, cols: usize) -> Vec<bool> {
    let table = match (rows, cols) {
        (5, 15) => LAYOUT_65,
        (5, 14) => LAYOUT_60,
        _ => return vec![true; rows * cols],
    };
    let mut mask = vec![false; rows * cols];
    for kp in table.iter().flat_map(|row| row.iter()) {
        if let Some(slot) = mask.get_mut(kp.row * cols + kp.col) {
            *slot = true;
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_matches_key_counts() {
        let keys = |m: Vec<bool>| m.into_iter().filter(|&b| b).count();
        assert_eq!(keys(layout_mask(5, 15)), 68);
        assert_eq!(keys(layout_mask(5, 14)), 61);
        assert!(!build_layout(5, 15, &layout_mask(5, 15)).1);
    }
}

/// Maximum layout adjustments (shifted caps + inserted/removed keys) before
/// `fit_layout` gives up and `build_layout` falls back to a plain matrix grid.
pub const MAX_FIT_CHANGES: usize = 6;

/// Bends a standard 60%/65% key layout table to match `mask` (populated matrix slots):
/// - Shifts misplaced caps up to 2 columns within the same row.
/// - Inserts 1u caps for extra populated slots (such as ISO `ISO \` beside LShift
///   and `ISO #` beside Enter) by borrowing 1u from an adjacent `>= 2u` neighbor.
///
/// Returns `(fitted_rows, total_changes)`.
pub fn fit_layout(table: &[&[KeyPos]], mask: &[bool], cols: usize) -> (Vec<Vec<KeyPos>>, usize) {
    let has = |r: usize, c: usize| -> bool { mask.get(r * cols + c).copied().unwrap_or(false) };
    let mut changes = 0usize;
    let mut out = Vec::with_capacity(table.len());

    for (r, src) in table.iter().enumerate() {
        let drawn: BTreeSet<usize> = src.iter().map(|k| k.col).collect();
        let mut missing: Vec<usize> = (0..cols)
            .filter(|&c| has(r, c) && !drawn.contains(&c))
            .collect();

        let mut row: Vec<KeyPos> = Vec::with_capacity(src.len() + missing.len());
        for &k in *src {
            if has(r, k.col) {
                row.push(k);
                continue;
            }
            changes += 1;
            let mut best: Option<usize> = None;
            let mut best_dist = 3usize;
            for (j, &c) in missing.iter().enumerate() {
                let d = c.abs_diff(k.col);
                if d < best_dist {
                    best_dist = d;
                    best = Some(j);
                }
            }
            if let Some(j) = best {
                let c = missing.remove(j);
                row.push(KeyPos {
                    row: r,
                    col: c,
                    width_u: k.width_u,
                });
            }
        }

        row.sort_by_key(|k| k.col);

        for c in missing {
            changes += 1;
            let at = row.partition_point(|k| k.col < c);
            let mut donor_idx: Option<usize> = None;
            let mut donor_w = 0.0_f32;
            if let Some(left) = at.checked_sub(1) {
                if row[left].width_u >= 2.0 && row[left].width_u > donor_w {
                    donor_w = row[left].width_u;
                    donor_idx = Some(left);
                }
            }
            if at < row.len() && row[at].width_u >= 2.0 && row[at].width_u > donor_w {
                donor_idx = Some(at);
            }
            if let Some(idx) = donor_idx {
                row[idx].width_u = ((row[idx].width_u - 1.0) * 100.0).round() / 100.0;
            }
            row.insert(
                at,
                KeyPos {
                    row: r,
                    col: c,
                    width_u: 1.0,
                },
            );
        }

        out.push(row);
    }

    (out, changes)
}

pub fn build_layout(rows: usize, cols: usize, populated: &[bool]) -> (Vec<Vec<KeyPos>>, bool) {
    let table = match (rows, cols) {
        (5, 15) => Some(LAYOUT_65),
        (5, 14) => Some(LAYOUT_60),
        _ => None,
    };
    if let Some(t) = table {
        if populated.is_empty() || populated.len() != rows * cols || !populated.iter().any(|&b| b) {
            return (t.iter().map(|r| r.to_vec()).collect(), false);
        }
        let (fitted, changes) = fit_layout(t, populated, cols);
        if changes <= MAX_FIT_CHANGES {
            return (fitted, false);
        }
        // Fallback to grid if populated mask differs too far from the base layout
        let grid = (0..rows)
            .map(|r| {
                (0..cols)
                    .map(|c| KeyPos {
                        row: r,
                        col: c,
                        width_u: 1.0,
                    })
                    .collect()
            })
            .collect();
        return (grid, true);
    }

    let grid = (0..rows)
        .map(|r| {
            (0..cols)
                .map(|c| KeyPos {
                    row: r,
                    col: c,
                    width_u: 1.0,
                })
                .collect()
        })
        .collect();
    (grid, false)
}

pub fn populated_indices(
    layout: &[Vec<KeyPos>],
    cols: usize,
    populated: &[bool],
) -> BTreeSet<usize> {
    if !populated.is_empty() {
        let real: BTreeSet<usize> = populated
            .iter()
            .enumerate()
            .filter_map(|(i, &p)| if p { Some(i) } else { None })
            .collect();
        if !real.is_empty() {
            return real;
        }
    }
    layout
        .iter()
        .flat_map(|r| r.iter())
        .map(|kp| kp.row * cols + kp.col)
        .collect()
}

pub fn static_legend(r: usize, c: usize, cols: usize) -> &'static str {
    if cols == 14 {
        match (r, c) {
            (0, 0) => "Esc",
            (0, 13) => "Backspace",
            (1, 0) => "Tab",
            (1, 13) => "\\",
            (2, 0) => "Caps",
            (2, 13) => "Enter",
            (3, 0) => "Shift",
            (3, 13) => "Shift",
            (4, 0) => "Ctrl",
            (4, 1) => "Win",
            (4, 2) => "Alt",
            (4, 6) => "",
            (4, 10) => "Alt",
            (4, 11) => "Fn",
            (4, 12) => "Menu",
            (4, 13) => "Ctrl",
            _ => static_alpha(r, c),
        }
    } else {
        match (r, c) {
            (0, 0) => "Esc",
            (0, 13) => "Backspace",
            (0, 14) => "Del",
            (1, 0) => "Tab",
            (1, 13) => "\\",
            (1, 14) => "PgUp",
            (2, 0) => "Caps",
            (2, 13) => "Enter",
            (2, 14) => "PgDn",
            (3, 0) => "Shift",
            (3, 12) => "Shift",
            (3, 13) => "Up",
            (3, 14) => "End",
            (4, 0) => "Ctrl",
            (4, 1) => "Win",
            (4, 2) => "Alt",
            (4, 6) => "",
            (4, 9) => "Alt",
            (4, 10) => "Fn",
            (4, 11) => "Ctrl",
            (4, 12) => "<-",
            (4, 13) => "Dn",
            (4, 14) => "->",
            _ => static_alpha(r, c),
        }
    }
}

fn static_alpha(r: usize, c: usize) -> &'static str {
    const R0: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="];
    const R1: &[&str] = &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"];
    const R2: &[&str] = &["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'"];
    const R3: &[&str] = &["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"];
    match r {
        0 if (1..=12).contains(&c) => R0[c - 1],
        1 if (1..=12).contains(&c) => R1[c - 1],
        2 if (1..=11).contains(&c) => R2[c - 1],
        3 if (2..=11).contains(&c) => R3[c - 2],
        _ => "",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardMode {
    Keys,
    Perf,
    Light,
    Adv,
}

pub fn key_label_for(
    config: Option<&FullConfig>,
    layer: usize,
    r: usize,
    c: usize,
    cols: usize,
) -> String {
    if let Some(cfg) = config {
        if let Some(cell) = cfg
            .layers
            .get(layer)
            .and_then(|rows| rows.get(r))
            .and_then(|row| row.get(c))
        {
            return cap_legend(cell.kc);
        }
    }
    static_legend(r, c, cols).to_string()
}

pub struct BoardDrawResult {
    pub clicked_key: Option<usize>,
}

type CachedLayoutEntry = ((usize, usize, Vec<bool>), Arc<(Vec<Vec<KeyPos>>, bool)>);

thread_local! {
    static LAYOUT_CACHE: RefCell<Option<CachedLayoutEntry>> = const { RefCell::new(None) };
}

fn cached_layout(rows: usize, cols: usize, populated: &[bool]) -> Arc<(Vec<Vec<KeyPos>>, bool)> {
    LAYOUT_CACHE.with(|cell| {
        if let Some((ref key, ref val)) = *cell.borrow() {
            if key.0 == rows && key.1 == cols && key.2.as_slice() == populated {
                return Arc::clone(val);
            }
        }
        let built = Arc::new(build_layout(rows, cols, populated));
        *cell.borrow_mut() = Some(((rows, cols, populated.to_vec()), Arc::clone(&built)));
        built
    })
}

#[allow(clippy::too_many_arguments)]
pub fn draw_board(
    ui: &mut egui::Ui,
    mode: BoardMode,
    config: Option<&FullConfig>,
    profile: Option<&Profile>,
    snapshot: Option<&Snapshot>,
    sel: &BTreeSet<usize>,
    layer: usize,
    dimmed: bool,
    unit_px: f32,
) -> BoardDrawResult {
    let cols = config.map(|c| c.cols).unwrap_or(15);
    let rows_cnt = config.map(|c| c.rows).unwrap_or(5);
    let pop = config.map(|c| c.populated.as_slice()).unwrap_or(&[]);
    let cached = cached_layout(rows_cnt, cols, pop);
    draw_board_with_layout(
        ui, mode, &cached.0, cols, config, profile, snapshot, sel, layer, dimmed, unit_px,
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_board_with_layout(
    ui: &mut egui::Ui,
    mode: BoardMode,
    layout: &[Vec<KeyPos>],
    cols: usize,
    config: Option<&FullConfig>,
    profile: Option<&Profile>,
    snapshot: Option<&Snapshot>,
    sel: &BTreeSet<usize>,
    layer: usize,
    dimmed: bool,
    unit_px: f32,
) -> BoardDrawResult {
    let max_u: f32 = layout
        .iter()
        .map(|row| row.iter().map(|k| k.width_u).sum::<f32>())
        .fold(0.0_f32, f32::max);

    let gap = unit_px * 5.0 / 56.0;
    let key_h = unit_px * 52.0 / 56.0;
    let pad = unit_px * 12.0 / 56.0;

    let total_w = max_u * unit_px - gap + pad * 2.0;
    let total_h = layout.len() as f32 * (key_h + gap) - gap + pad * 2.0;

    let (board_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::hover());
    let painter = ui.painter();

    // Matte case
    painter.rect_filled(board_rect, CornerRadius::same(RADIUS_PANEL), PANEL_BG);
    painter.rect_stroke(
        board_rect,
        CornerRadius::same(RADIUS_PANEL),
        Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );

    let mut clicked_key = None;
    let cap_round = CornerRadius::same((unit_px * 6.0 / 56.0).clamp(3.0, 6.0) as u8);
    let legend_font = FontId::proportional((unit_px * 11.5 / 56.0).max(8.0));
    let value_size = (unit_px * 10.0 / 56.0).max(7.5);
    let rows_cnt = config.map(|c| c.rows).unwrap_or(5);
    let fitted_colors: Option<Vec<[u8; 3]>> = if mode == BoardMode::Light {
        profile.map(|p| fit_key_colors(p.key_colors.as_deref().unwrap_or(&[]), rows_cnt, cols))
    } else {
        None
    };

    for (ri, row) in layout.iter().enumerate() {
        let mut x = board_rect.min.x + pad;
        let y = board_rect.min.y + pad + ri as f32 * (key_h + gap);

        for kp in row {
            let w = kp.width_u * unit_px - gap;
            let cap_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, key_h));
            let key_idx = kp.row * cols + kp.col;
            let is_sel = sel.contains(&key_idx);
            let telemetry = snapshot.and_then(|s| s.keys.get(key_idx));
            // Below this the reading is sensor noise on a resting key.
            let pressed = telemetry.filter(|kt| kt.mm >= 0.1);

            let resp = ui.interact(cap_rect, ui.id().with(("kcap", key_idx)), Sense::click());
            if resp.clicked() {
                clicked_key = Some(key_idx);
            }

            let cell_kc = config
                .and_then(|cfg| cfg.layers.get(layer))
                .and_then(|rows| rows.get(kp.row))
                .and_then(|row| row.get(kp.col))
                .map(|cell| cell.kc);
            let is_legacy = mode == BoardMode::Keys && cell_kc.is_some_and(is_legacy_rgb);

            // Cap: bevelled shoulder with a flat top
            let face = cap_rect.shrink(2.0);
            painter.rect_filled(
                cap_rect,
                cap_round,
                if dimmed { NESTED_BG } else { KEYCAP_BEVEL },
            );
            painter.rect_filled(
                face,
                cap_round,
                if is_legacy {
                    Color32::from_rgba_unmultiplied(251, 146, 60, 42)
                } else if resp.hovered() {
                    KEYCAP_BEVEL
                } else {
                    KEYCAP
                },
            );

            // Live travel: fills downwards like the switch, cyan until the
            // actuation point and green past it.
            if let Some(kt) = pressed {
                let depth = (kt.mm / FULL_TRAVEL_MM).clamp(0.0, 1.0);
                let act = profile.map(|p| p.actuation_for(kp.row, kp.col));
                let color = if act.is_some_and(|a| kt.mm >= a) {
                    GOOD
                } else {
                    CYAN
                };
                let fill =
                    Rect::from_min_size(face.min, Vec2::new(face.width(), face.height() * depth));
                painter.rect_filled(fill, cap_round, color.gamma_multiply(0.25));
                painter.rect_filled(
                    Rect::from_min_size(
                        Pos2::new(face.right() - 4.0, face.top()),
                        Vec2::new(4.0, face.height() * depth),
                    ),
                    CornerRadius::same(2),
                    color,
                );
                if let Some(a) = act {
                    let ay = face.top() + (a / FULL_TRAVEL_MM).clamp(0.0, 1.0) * face.height();
                    painter.line_segment(
                        [
                            Pos2::new(face.right() - 8.0, ay),
                            Pos2::new(face.right(), ay),
                        ],
                        Stroke::new(1.5_f32, ACCENT),
                    );
                }
            }

            if is_sel {
                painter.rect_stroke(
                    cap_rect,
                    cap_round,
                    Stroke::new(2.0_f32, ACCENT),
                    egui::StrokeKind::Inside,
                );
            } else if is_legacy {
                painter.rect_stroke(
                    cap_rect,
                    cap_round,
                    Stroke::new(1.5_f32, WARN),
                    egui::StrokeKind::Inside,
                );
            }

            let clipped = painter.with_clip_rect(face.intersect(painter.clip_rect()));
            let top_left = face.left_top() + Vec2::new(4.0, 2.0);
            let bottom_left = face.left_bottom() + Vec2::new(4.0, -2.0);
            clipped.text(
                top_left,
                Align2::LEFT_TOP,
                key_label_for(config, layer, kp.row, kp.col, cols),
                legend_font.clone(),
                if is_legacy {
                    WARN
                } else if dimmed {
                    INK_3
                } else {
                    INK
                },
            );

            match mode {
                BoardMode::Keys => {}
                BoardMode::Perf => {
                    if let Some(prof) = profile {
                        let rt = prof.rapid_trigger_for(kp.row, kp.col);
                        if rt.enabled {
                            clipped.rect_filled(
                                Rect::from_min_size(
                                    face.right_top() + Vec2::new(-11.0, 4.0),
                                    Vec2::new(6.0, 6.0),
                                ),
                                CornerRadius::same(1),
                                ACCENT,
                            );
                        }
                        if pressed.is_none() {
                            clipped.text(
                                face.left_center() + Vec2::new(4.0, 1.0),
                                Align2::LEFT_CENTER,
                                format!("{:.2}", prof.actuation_for(kp.row, kp.col)),
                                FontId::monospace(value_size),
                                ACCENT,
                            );
                            if rt.enabled {
                                clipped.text(
                                    bottom_left,
                                    Align2::LEFT_BOTTOM,
                                    short_mm(rt.press_mm),
                                    FontId::monospace(value_size - 1.0),
                                    GOOD,
                                );
                                clipped.text(
                                    face.right_bottom() + Vec2::new(-4.0, -2.0),
                                    Align2::RIGHT_BOTTOM,
                                    short_mm(rt.release_mm),
                                    FontId::monospace(value_size - 1.0),
                                    CYAN,
                                );
                            }
                        }
                    }
                }
                BoardMode::Light => {
                    if let Some(ref colors) = fitted_colors {
                        let col = colors.get(key_idx).copied().unwrap_or([0, 0, 0]);
                        let bar = Rect::from_min_max(
                            Pos2::new(face.left() + 3.0, face.bottom() - 6.0),
                            Pos2::new(face.right() - 3.0, face.bottom() - 2.0),
                        );
                        clipped.rect_filled(
                            bar,
                            CornerRadius::same(2),
                            Color32::from_rgb(col[0], col[1], col[2]),
                        );
                    }
                }
                BoardMode::Adv => {
                    if let Some(prof) = profile {
                        let bound = prof
                            .advanced_keys
                            .as_deref()
                            .unwrap_or(&[])
                            .iter()
                            .any(|a| {
                                a.is_active()
                                    && ((a.key1_row as usize == kp.row
                                        && a.key1_col as usize == kp.col)
                                        || (a.key2_row as usize == kp.row
                                            && a.key2_col as usize == kp.col))
                            });
                        if bound {
                            clipped.circle_filled(
                                Pos2::new(face.right() - 6.0, face.top() + 6.0),
                                3.0,
                                ACCENT,
                            );
                        }
                    }
                }
            }

            // Exact depth while a key is held (Lighting keeps its colour bar).
            if let Some(kt) = pressed {
                if mode != BoardMode::Light {
                    clipped.text(
                        face.center_bottom() + Vec2::new(0.0, -2.0),
                        Align2::CENTER_BOTTOM,
                        format!("{:.2}", kt.mm),
                        FontId::monospace(value_size),
                        INK,
                    );
                }
            }

            if let Some(kt) = telemetry {
                // Only meaningful when some keys do report calibrated: firmware
                // that cannot say reports none at all.
                if !kt.cal && snapshot.is_some_and(|s| s.calibrated > 0) {
                    painter.rect_stroke(
                        cap_rect,
                        cap_round,
                        Stroke::new(1.0_f32, DANGER),
                        egui::StrokeKind::Inside,
                    );
                }
            }
            if resp.hovered() {
                if mode == BoardMode::Keys {
                    if let Some(kc) = cell_kc {
                        resp.clone().on_hover_text(format!(
                            "{}\nKeycode {kc:#06x} · r{} c{}",
                            kc_title(kc),
                            kp.row,
                            kp.col
                        ));
                    }
                } else if let Some(kt) = telemetry {
                    resp.clone().on_hover_text(format!(
                        "{} (r{} c{})\nADC: {} (rest {}, delta {:+})\nTravel: {:.2} mm ({})",
                        kt.name, kt.row, kt.col, kt.adc, kt.rest, kt.delta, kt.mm, kt.src
                    ));
                }
            }

            x += kp.width_u * unit_px;
        }
    }

    BoardDrawResult { clicked_key }
}

/// "0.50" as ".50", so two values fit across a 1u cap.
fn short_mm(mm: f32) -> String {
    let s = format!("{mm:.2}");
    s.strip_prefix('0').map(str::to_owned).unwrap_or(s)
}

pub enum SelAction {
    None,
    SelectAll,
    SelectInvert,
    SelectNone,
}

pub fn draw_sel_bar(ui: &mut egui::Ui) -> SelAction {
    let mut act = SelAction::None;
    ui.vertical(|ui| {
        if ui
            .add_sized([125.0, 32.0], egui::Button::new("Select all"))
            .clicked()
        {
            act = SelAction::SelectAll;
        }
        if ui
            .add_sized([125.0, 32.0], egui::Button::new("Select invert"))
            .clicked()
        {
            act = SelAction::SelectInvert;
        }
        if ui
            .add_sized([125.0, 32.0], egui::Button::new("Deselect all"))
            .clicked()
        {
            act = SelAction::SelectNone;
        }
    });
    act
}

#[allow(clippy::too_many_arguments)]
pub fn draw_board_with_selbar(
    ui: &mut egui::Ui,
    mode: BoardMode,
    config: Option<&FullConfig>,
    profile: Option<&Profile>,
    snapshot: Option<&Snapshot>,
    sel: &mut BTreeSet<usize>,
    layer: usize,
    dimmed: bool,
    multi_select: bool,
    on_perf_focus: &mut Option<usize>,
) {
    let cols = config.map(|c| c.cols).unwrap_or(15);
    let rows = config.map(|c| c.rows).unwrap_or(5);
    let pop = config.map(|c| c.populated.as_slice()).unwrap_or(&[]);
    let cached = cached_layout(rows, cols, pop);
    let layout = &cached.0;
    let avail = ui.available_width();
    let unit_px = ((avail - 165.0) / 16.8).clamp(24.0, 54.0);

    ui.horizontal_top(|ui| {
        let res = draw_board_with_layout(
            ui, mode, layout, cols, config, profile, snapshot, sel, layer, dimmed, unit_px,
        );
        if let Some(k) = res.clicked_key {
            let mods = ui.input(|i| i.modifiers.shift || i.modifiers.ctrl);
            if mods || multi_select {
                if sel.contains(&k) {
                    sel.remove(&k);
                } else {
                    sel.insert(k);
                }
            } else {
                sel.clear();
                sel.insert(k);
            }
            if mode == BoardMode::Perf {
                *on_perf_focus = sel.iter().next().copied();
            }
        }
        ui.add_space(6.0);
        match draw_sel_bar(ui) {
            SelAction::SelectAll => {
                *sel = populated_indices(layout, cols, pop);
            }
            SelAction::SelectInvert => {
                let all = populated_indices(layout, cols, pop);
                let next: BTreeSet<usize> = all.difference(sel).copied().collect();
                *sel = next;
            }
            SelAction::SelectNone => {
                sel.clear();
            }
            SelAction::None => {}
        }
    });
}
