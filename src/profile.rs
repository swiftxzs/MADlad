use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::device::{Mad68, RapidTrigger};
use crate::features::{
    AdvancedKey, DeadBand, Dks, DksAction, KeyboardFeature, LightInfo, TapDance,
};
use crate::protocol::{
    ANIMATED_EFFECTS, BRIGHTNESS_MAX, COLOUR_EFFECTS, DEFAULT_EFFECT_COLOUR, DEFAULT_EFFECT_SPEED,
    KEYCODE_SIZE, MAX_ACTUATION_WRITE, MAX_BUFFER_CHUNK, MAX_RT_WRITE, TOTAL_KEYS,
};

pub const ADVANCED_KEY_SLOTS: usize = 16;
pub const PER_KEY_EFFECT: u8 = 1;
pub const COLOR_TOLERANCE: i32 = 8;
pub const PROFILE_VERSION: u32 = 2;
pub const DEFAULT_PROFILE_NAME: &str = "Default";

pub fn key_str(row: usize, col: usize) -> String {
    format!("{row},{col}")
}

fn is_windows_reserved_name(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

pub fn safe_profile_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 40 {
        return Err("profile name must be 1-40 chars of letters, digits, space, - or _".into());
    }
    let mut chars = trimmed.chars();
    let first = chars.next().unwrap();
    if !first.is_ascii_alphanumeric() {
        return Err("profile name must be 1-40 chars of letters, digits, space, - or _".into());
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '-') {
        return Err("profile name must be 1-40 chars of letters, digits, space, - or _".into());
    }
    if is_windows_reserved_name(trimmed) {
        return Err(format!(
            "profile name '{trimmed}' is a reserved Windows device name"
        ));
    }
    Ok(trimmed.to_string())
}

/// Picks a `safe_profile_name`-compliant name that does not collide with an
/// existing `.json` file in `profile_dir`, keeping the total length `<= 40`.
pub fn unique_profile_name(profile_dir: &Path, base: &str) -> String {
    let base = safe_profile_name(base).unwrap_or_else(|_| "Profile".to_string());
    if !profile_dir.join(format!("{base}.json")).exists() {
        return base;
    }
    let mut n = 2usize;
    loop {
        let suffix = format!("_{n}");
        let max_stem = 40usize.saturating_sub(suffix.len());
        let mut stem: String = base.chars().take(max_stem).collect();
        stem = stem.trim_end().to_string();
        if stem.is_empty() {
            stem = "Profile".to_string();
        }
        let candidate = format!("{stem}{suffix}");
        if safe_profile_name(&candidate).is_ok()
            && !profile_dir.join(format!("{candidate}.json")).exists()
        {
            return candidate;
        }
        n += 1;
    }
}

pub fn fit_key_colors(colors: &[[u8; 3]], rows: usize, cols: usize) -> Vec<[u8; 3]> {
    let total = rows * cols;
    let src_cols = if rows > 0 && colors.len().is_multiple_of(rows) && !colors.is_empty() {
        colors.len() / rows
    } else {
        cols
    };
    let mut out = if src_cols != cols {
        let mut laid = Vec::with_capacity(total);
        for r in 0..rows {
            for c in 0..cols {
                let idx = r * src_cols + c;
                if c < src_cols && idx < colors.len() {
                    laid.push(colors[idx]);
                } else {
                    laid.push([0, 0, 0]);
                }
            }
        }
        laid
    } else {
        colors.to_vec()
    };
    while out.len() < total {
        out.push([0, 0, 0]);
    }
    out.truncate(total);
    out
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RapidTriggerSpec {
    pub enabled: bool,
    pub press_mm: f32,
    pub release_mm: f32,
}

#[allow(dead_code)]
impl RapidTriggerSpec {
    #[allow(dead_code)]
    pub fn from_device(rt: &RapidTrigger) -> Self {
        Self {
            enabled: rt.enabled,
            press_mm: rt.press_mm,
            release_mm: rt.release_mm,
        }
    }

    fn identity_key(&self) -> (bool, i32, i32) {
        (
            self.enabled,
            (self.press_mm * 100.0).round() as i32,
            (self.release_mm * 100.0).round() as i32,
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActuationSection {
    pub default_mm: f32,
    #[serde(default)]
    pub overrides_mm: BTreeMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RapidTriggerSection {
    pub default: RapidTriggerSpec,
    #[serde(default)]
    pub overrides: BTreeMap<String, RapidTriggerSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct TriggerRule {
    #[serde(default)]
    pub exe: String,
    #[serde(default)]
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PerformanceSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wasd_switch: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mac_switch: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win_lock: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nkro_switch: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rgb_area: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bottom_optimize: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_mode: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_band_top: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_band_bottom: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    #[serde(default = "default_profile_version")]
    pub profile_version: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub actuation: ActuationSection,
    pub rapid_trigger: RapidTriggerSection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keymap_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_colors: Option<Vec<[u8; 3]>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub light: Option<LightInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advanced_keys: Option<Vec<AdvancedKey>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<PerformanceSettings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tap_dance: Option<Vec<TapDance>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dks: Option<Vec<Dks>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<TriggerRule>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_exe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_title: Option<String>,
}

fn default_profile_version() -> u32 {
    PROFILE_VERSION
}

#[derive(Debug, Clone)]
pub struct KeymapStatus {
    pub has_keymap: bool,
    pub matches: bool,
    pub keys_differ: usize,
    pub incompatible: bool,
    pub reason: String,
}

impl Profile {
    pub fn actuation_for(&self, row: usize, col: usize) -> f32 {
        if self.actuation.overrides_mm.is_empty() {
            return self.actuation.default_mm;
        }
        self.actuation
            .overrides_mm
            .get(&key_str(row, col))
            .copied()
            .unwrap_or(self.actuation.default_mm)
    }

    pub fn rapid_trigger_for(&self, row: usize, col: usize) -> RapidTriggerSpec {
        if self.rapid_trigger.overrides.is_empty() {
            return self.rapid_trigger.default.clone();
        }
        self.rapid_trigger
            .overrides
            .get(&key_str(row, col))
            .cloned()
            .unwrap_or_else(|| self.rapid_trigger.default.clone())
    }

    pub fn trigger_list(&self) -> Vec<TriggerRule> {
        let mut raw = if let Some(ref list) = self.triggers {
            list.clone()
        } else {
            let exe = self.trigger_exe.as_deref().unwrap_or("").trim().to_string();
            let title = self
                .trigger_title
                .as_deref()
                .unwrap_or("")
                .trim()
                .to_string();
            if !exe.is_empty() || !title.is_empty() {
                vec![TriggerRule { exe, title }]
            } else {
                vec![]
            }
        };
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for t in raw.drain(..) {
            let exe = t.exe.trim().to_string();
            let title = t.title.trim().to_string();
            if exe.is_empty() && title.is_empty() {
                continue;
            }
            let key = (exe.to_lowercase(), title.to_lowercase());
            if seen.insert(key) {
                out.push(TriggerRule { exe, title });
            }
        }
        out
    }

    pub fn set_triggers(&mut self, list: Vec<TriggerRule>) {
        self.triggers = Some(list.clone());
        if list.len() == 1 {
            self.trigger_exe = Some(list[0].exe.clone());
            self.trigger_title = Some(list[0].title.clone());
        } else {
            self.trigger_exe = None;
            self.trigger_title = None;
        }
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if meta.len() > 16 * 1024 * 1024 {
            return Err("profile file exceeds 16 MiB limit".to_string());
        }
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let stripped = raw.trim_start_matches('\u{feff}');
        let prof: Self = serde_json::from_str(stripped).map_err(|e| e.to_string())?;
        if prof.profile_version != 1 && prof.profile_version != PROFILE_VERSION {
            return Err(format!(
                "unsupported profile_version {}, expected 1 or {}",
                prof.profile_version, PROFILE_VERSION
            ));
        }
        Ok(prof)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let mut copy = self.clone();
        copy.profile_version = PROFILE_VERSION;
        let triggers = copy.trigger_list();
        if triggers.is_empty() {
            copy.triggers = None;
            copy.trigger_exe = None;
            copy.trigger_title = None;
        } else if triggers.len() == 1 {
            copy.trigger_exe = Some(triggers[0].exe.clone());
            copy.trigger_title = Some(triggers[0].title.clone());
            copy.triggers = Some(triggers);
        } else {
            copy.trigger_exe = None;
            copy.trigger_title = None;
            copy.triggers = Some(triggers);
        }
        let text = serde_json::to_string_pretty(&copy).map_err(|e| e.to_string())?;
        crate::paths::atomic_write(path, text.as_bytes())
    }

    #[allow(dead_code)]
    pub fn from_device(
        kb: &Mad68,
        name: &str,
        include_keymap: bool,
        include_lighting: bool,
        include_advanced: bool,
        description: String,
    ) -> Result<Self, String> {
        let keys: Vec<(usize, usize)> = kb.iter_keys().collect();
        let act_vals = kb.read_actuation_bulk(0, None)?;
        let rt_vals = kb.read_rapid_trigger_bulk(0, None)?;

        let mut act_counts: HashMap<i32, usize> = HashMap::new();
        for &v in &act_vals {
            *act_counts.entry((v * 100.0).round() as i32).or_insert(0) += 1;
        }
        let act_default_centi = act_counts
            .into_iter()
            .max_by_key(|&(_, count)| count)
            .map(|(k, _)| k)
            .unwrap_or(150);
        let act_default = act_default_centi as f32 / 100.0;

        let mut act_overrides = BTreeMap::new();
        for (&(r, c), &v) in keys.iter().zip(act_vals.iter()) {
            if (v * 100.0).round() as i32 != act_default_centi {
                act_overrides.insert(key_str(r, c), v);
            }
        }

        let mut rt_counts: HashMap<(bool, i32, i32), (usize, RapidTriggerSpec)> = HashMap::new();
        for rt in &rt_vals {
            let spec = RapidTriggerSpec::from_device(rt);
            let k = spec.identity_key();
            let entry = rt_counts.entry(k).or_insert((0, spec));
            entry.0 += 1;
        }
        let rt_default = rt_counts
            .into_values()
            .max_by_key(|(count, _)| *count)
            .map(|(_, spec)| spec)
            .unwrap_or(RapidTriggerSpec {
                enabled: false,
                press_mm: 0.50,
                release_mm: 0.50,
            });
        let rt_default_id = rt_default.identity_key();

        let mut rt_overrides = BTreeMap::new();
        for rt in &rt_vals {
            let spec = RapidTriggerSpec::from_device(rt);
            if spec.identity_key() != rt_default_id {
                rt_overrides.insert(key_str(rt.row as usize, rt.col as usize), spec);
            }
        }

        let (key_colors, light) = if include_lighting {
            match (kb.read_all_key_colors(), kb.read_light_info()) {
                (Ok(kc), Ok(li)) => (Some(kc), Some(li)),
                _ => (None, None),
            }
        } else {
            (None, None)
        };

        let advanced_keys = if include_advanced {
            let mut aks = Vec::with_capacity(ADVANCED_KEY_SLOTS);
            let mut ok = true;
            for i in 0..ADVANCED_KEY_SLOTS {
                match kb.read_advanced_key(i as u8) {
                    Ok(ak) => aks.push(ak),
                    Err(_) => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                Some(aks)
            } else {
                None
            }
        } else {
            None
        };

        let keymap_hex = if include_keymap {
            Some(hex::encode(kb.read_keymap()?))
        } else {
            None
        };

        Ok(Self {
            profile_version: PROFILE_VERSION,
            name: name.to_string(),
            description,
            actuation: ActuationSection {
                default_mm: act_default,
                overrides_mm: act_overrides,
            },
            rapid_trigger: RapidTriggerSection {
                default: rt_default,
                overrides: rt_overrides,
            },
            keymap_hex,
            key_colors,
            light,
            advanced_keys,
            performance: None,
            tap_dance: None,
            dks: None,
            triggers: None,
            trigger_exe: None,
            trigger_title: None,
        })
    }

    pub fn target_actuation(&self, kb: &Mad68) -> Vec<f32> {
        kb.iter_keys()
            .map(|(r, c)| self.actuation_for(r, c))
            .collect()
    }

    pub fn target_rapid_trigger(&self, kb: &Mad68) -> Vec<RapidTrigger> {
        kb.iter_keys()
            .map(|(r, c)| {
                let spec = self.rapid_trigger_for(r, c);
                RapidTrigger {
                    row: r as u8,
                    col: c as u8,
                    enabled: spec.enabled,
                    release_mm: spec.release_mm,
                    press_mm: spec.press_mm,
                }
            })
            .collect()
    }

    pub fn target_key_colors(&self, kb: &Mad68) -> Option<Vec<[u8; 3]>> {
        self.key_colors
            .as_ref()
            .map(|kc| fit_key_colors(kc, kb.matrix_rows(), kb.matrix_cols()))
    }

    pub fn keymap_status(&self, kb: &Mad68) -> KeymapStatus {
        let Some(ref hex_str) = self.keymap_hex else {
            return KeymapStatus {
                has_keymap: false,
                matches: true,
                keys_differ: 0,
                incompatible: false,
                reason: String::new(),
            };
        };
        let Ok(want) = hex::decode(hex_str) else {
            return KeymapStatus {
                has_keymap: true,
                matches: false,
                keys_differ: 0,
                incompatible: true,
                reason: "stored keymap hex is invalid".into(),
            };
        };
        if want.len() != kb.keymap_size() {
            let src_cols =
                want.len() / (KEYCODE_SIZE * kb.layer_count_spec() * kb.matrix_rows()).max(1);
            return KeymapStatus {
                has_keymap: true,
                matches: false,
                keys_differ: 0,
                incompatible: true,
                reason: format!(
                    "this profile's key bindings were captured from a {}-column board, and the {} has {}. Key bindings cannot be moved between board sizes, so they will not be applied.",
                    src_cols, kb.spec.name, kb.matrix_cols()
                ),
            };
        }
        let Ok(have) = kb.read_keymap() else {
            return KeymapStatus {
                has_keymap: true,
                matches: false,
                keys_differ: 0,
                incompatible: false,
                reason: "could not read keymap from device".into(),
            };
        };
        if have == want {
            return KeymapStatus {
                has_keymap: true,
                matches: true,
                keys_differ: 0,
                incompatible: false,
                reason: String::new(),
            };
        }
        let differ = have
            .as_chunks::<KEYCODE_SIZE>()
            .0
            .iter()
            .zip(want.as_chunks::<KEYCODE_SIZE>().0.iter())
            .filter(|(a, b)| a != b)
            .count();
        KeymapStatus {
            has_keymap: true,
            matches: false,
            keys_differ: differ,
            incompatible: false,
            reason: String::new(),
        }
    }

    pub fn apply_keymap(&self, kb: &mut Mad68) -> Result<usize, String> {
        let Some(ref hex_str) = self.keymap_hex else {
            return Ok(0);
        };
        let want = hex::decode(hex_str).map_err(|e| format!("invalid keymap hex: {e}"))?;
        if want.len() != kb.keymap_size() {
            return Err(self.keymap_status(kb).reason);
        }
        if kb.read_keymap()? == want {
            return Ok(0);
        }
        kb.write_keymap(&want)?;
        Ok(want.len().div_ceil(MAX_BUFFER_CHUNK))
    }

    pub fn plan(&self, kb: &mut Mad68, include_keymap: bool) -> Result<ApplyPlan, String> {
        let have_act = kb.read_actuation_bulk(0, None)?;
        let have_rt = kb.read_rapid_trigger_bulk(0, None)?;
        let want_act = self.target_actuation(kb);
        let want_rt = self.target_rapid_trigger(kb);

        let act_changes = have_act
            .iter()
            .zip(want_act.iter())
            .filter(|(a, b)| (*a - *b).abs() > 1e-4)
            .count();
        let rt_changes = have_rt
            .iter()
            .zip(want_rt.iter())
            .filter(|(a, b)| {
                a.enabled != b.enabled
                    || (a.press_mm - b.press_mm).abs() > 1e-4
                    || (a.release_mm - b.release_mm).abs() > 1e-4
            })
            .count();

        let mut keymap = None;
        if include_keymap {
            if let Some(ref hex_str) = self.keymap_hex {
                if let Ok(want_km) = hex::decode(hex_str) {
                    if want_km.len() == kb.keymap_size()
                        && kb.read_keymap().ok().as_ref() != Some(&want_km)
                    {
                        keymap = Some(want_km);
                    }
                }
            }
        }

        let mut key_colors = None;
        if let Some(want_kc) = self.target_key_colors(kb) {
            let effect = self.light.as_ref().map(|l| l.effect).unwrap_or(0);
            if effect == PER_KEY_EFFECT {
                let live = kb.populated_mask();
                let differs = match kb.read_all_key_colors() {
                    Ok(have) => {
                        have.len() != want_kc.len()
                            || have
                                .iter()
                                .zip(want_kc.iter())
                                .enumerate()
                                .any(|(i, (hc, wc))| {
                                    i < live.len()
                                        && live[i]
                                        && ((hc[0] as i32 - wc[0] as i32).abs() > COLOR_TOLERANCE
                                            || (hc[1] as i32 - wc[1] as i32).abs()
                                                > COLOR_TOLERANCE
                                            || (hc[2] as i32 - wc[2] as i32).abs()
                                                > COLOR_TOLERANCE)
                                })
                    }
                    Err(_) => true,
                };
                if differs {
                    key_colors = Some(want_kc);
                }
            }
        }

        let mut light = None;
        if let Some(ref li) = self.light {
            let mut want_li = li.clone();
            want_li.brightness = want_li.brightness.min(BRIGHTNESS_MAX);
            if ANIMATED_EFFECTS.contains(&want_li.effect) && want_li.speed == 0 {
                want_li.speed = DEFAULT_EFFECT_SPEED;
            }
            if COLOUR_EFFECTS.contains(&want_li.effect)
                && want_li.r == 0
                && want_li.g == 0
                && want_li.b == 0
            {
                want_li.r = DEFAULT_EFFECT_COLOUR.0;
                want_li.g = DEFAULT_EFFECT_COLOUR.1;
                want_li.b = DEFAULT_EFFECT_COLOUR.2;
            }
            let differs = match kb.read_light_info() {
                Ok(have_li) => {
                    (have_li.effect, have_li.speed, have_li.brightness)
                        != (want_li.effect, want_li.speed, want_li.brightness)
                        || (COLOUR_EFFECTS.contains(&want_li.effect)
                            && ((have_li.r as i32 - want_li.r as i32).abs() > COLOR_TOLERANCE
                                || (have_li.g as i32 - want_li.g as i32).abs() > COLOR_TOLERANCE
                                || (have_li.b as i32 - want_li.b as i32).abs() > COLOR_TOLERANCE))
                }
                Err(_) => true,
            };
            if differs {
                light = Some(want_li);
            }
        }

        let mut performance_patch = None;
        if let Some(ref perf) = self.performance {
            let differs = match (
                kb.read_feature(),
                kb.read_bottom_optimize(),
                kb.read_game_mode(),
                kb.read_dead_band(),
            ) {
                (Ok(feat), Ok(bot), Ok(gm), Ok(db)) => {
                    let scalar_diff = [
                        (perf.wasd_switch, feat.wasd_switch),
                        (perf.mac_switch, feat.mac_switch),
                        (perf.win_lock, feat.win_lock),
                        (perf.nkro_switch, feat.nkro_switch),
                        (perf.rgb_area, feat.rgb_area),
                        (perf.bottom_optimize, bot),
                        (perf.game_mode, gm),
                    ]
                    .iter()
                    .any(|&(want, have)| want.is_some_and(|w| w != have));
                    let db_diff = perf
                        .dead_band_top
                        .is_some_and(|w| (w - db.top_mm).abs() > 1e-4)
                        || perf
                            .dead_band_bottom
                            .is_some_and(|w| (w - db.bottom_mm).abs() > 1e-4);
                    scalar_diff || db_diff
                }
                _ => true,
            };
            if differs {
                performance_patch = Some(perf.clone());
            }
        }

        let mut advanced_keys = Vec::new();
        if let Some(ref aks) = self.advanced_keys {
            for want_ak in aks {
                let differs = match kb.read_advanced_key(want_ak.index) {
                    Ok(have_ak) => &have_ak != want_ak,
                    Err(_) => true,
                };
                if differs {
                    advanced_keys.push(want_ak.clone());
                }
            }
        }

        let mut tap_dance = Vec::new();
        if let Some(ref tds) = self.tap_dance {
            for want_td in tds {
                let differs = match kb.read_tap_dance(want_td.index) {
                    Ok(have_td) => &have_td != want_td,
                    Err(_) => true,
                };
                if differs {
                    tap_dance.push(want_td.clone());
                }
            }
        }

        let mut dks_writes = Vec::new();
        if let Some(ref dkss) = self.dks {
            for want_dks in dkss {
                let norm = Dks {
                    index: want_dks.index,
                    actions: (0..4)
                        .map(|i| {
                            want_dks
                                .actions
                                .get(i)
                                .map(|a| DksAction::from_keycode(a.keycode, a.status))
                                .unwrap_or_else(|| DksAction::from_keycode(0, 0))
                        })
                        .collect(),
                };
                let differs = match kb.read_dks(norm.index) {
                    Ok(have_dks) => have_dks != norm,
                    Err(_) => true,
                };
                if differs {
                    dks_writes.push(norm);
                }
            }
        }

        Ok(ApplyPlan {
            profile_name: self.name.clone(),
            // Writing an advanced key resets actuation on its bound keys in firmware, so
            // always re-apply the actuation table whenever any advanced key will be written.
            actuation: if act_changes > 0 || !advanced_keys.is_empty() {
                Some(want_act)
            } else {
                None
            },
            rapid_trigger: if rt_changes > 0 { Some(want_rt) } else { None },
            keymap,
            actuation_changes: act_changes,
            rapid_trigger_changes: rt_changes,
            key_colors,
            light,
            has_lighting: self.light.is_some() || self.key_colors.is_some(),
            advanced_keys,
            performance_patch,
            tap_dance,
            dks: dks_writes,
        })
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ApplyPlan {
    pub profile_name: String,
    pub actuation: Option<Vec<f32>>,
    pub rapid_trigger: Option<Vec<RapidTrigger>>,
    pub keymap: Option<Vec<u8>>,
    pub actuation_changes: usize,
    pub rapid_trigger_changes: usize,
    pub key_colors: Option<Vec<[u8; 3]>>,
    pub light: Option<LightInfo>,
    pub has_lighting: bool,
    pub advanced_keys: Vec<AdvancedKey>,
    pub performance_patch: Option<PerformanceSettings>,
    pub tap_dance: Vec<TapDance>,
    pub dks: Vec<Dks>,
}

impl ApplyPlan {
    /// Returns a copy containing only volatile RAM settings (actuation, rapid trigger,
    /// and lighting) — dropping keymap, advanced keys, tap dance, DKS, and performance
    /// flags which persist across power cycles on their own.
    pub fn temporary_only(&self) -> ApplyPlan {
        ApplyPlan {
            profile_name: self.profile_name.clone(),
            actuation: self.actuation.clone(),
            rapid_trigger: self.rapid_trigger.clone(),
            keymap: None,
            actuation_changes: self.actuation_changes,
            rapid_trigger_changes: self.rapid_trigger_changes,
            key_colors: self.key_colors.clone(),
            light: self.light.clone(),
            has_lighting: self.has_lighting,
            advanced_keys: Vec::new(),
            performance_patch: None,
            tap_dance: Vec::new(),
            dks: Vec::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.actuation.is_none()
            && self.rapid_trigger.is_none()
            && self.keymap.is_none()
            && self.key_colors.is_none()
            && self.light.is_none()
            && self.advanced_keys.is_empty()
            && self.performance_patch.is_none()
            && self.tap_dance.is_empty()
            && self.dks.is_empty()
    }

    pub fn packet_estimate(&self) -> usize {
        let mut n = 0;
        n += self.advanced_keys.len();
        n += self.tap_dance.len();
        n += self.dks.len();
        if self.performance_patch.is_some() {
            n += 4;
        }
        if let Some(ref act) = self.actuation {
            n += act.len().div_ceil(MAX_ACTUATION_WRITE);
        }
        if let Some(ref rt) = self.rapid_trigger {
            n += rt.len().div_ceil(MAX_RT_WRITE);
        }
        if let Some(ref km) = self.keymap {
            n += km.len().div_ceil(crate::protocol::MAX_BUFFER_CHUNK);
        }
        if let Some(ref kc) = self.key_colors {
            n += kc.len().div_ceil(9);
        }
        if self.light.is_some() {
            n += 1;
        }
        n
    }

    pub fn execute(&self, kb: &mut Mad68, persist: bool) -> Result<usize, String> {
        let mut packets = 0;

        // Advanced keys MUST precede bulk actuation writes (writing an advanced key resets
        // actuation on its bound keys in firmware).
        for ak in &self.advanced_keys {
            kb.write_advanced_key(ak)?;
            packets += 1;
        }
        for td in &self.tap_dance {
            kb.write_tap_dance(td)?;
            packets += 1;
        }
        for d in &self.dks {
            kb.write_dks(d)?;
            packets += 1;
        }
        if let Some(ref p) = self.performance_patch {
            let cur = kb.read_feature()?;
            kb.write_feature(&KeyboardFeature {
                rgb_area: p.rgb_area.unwrap_or(cur.rgb_area),
                wasd_switch: p.wasd_switch.unwrap_or(cur.wasd_switch),
                mac_switch: p.mac_switch.unwrap_or(cur.mac_switch),
                win_lock: p.win_lock.unwrap_or(cur.win_lock),
                nkro_switch: p.nkro_switch.unwrap_or(cur.nkro_switch),
            })?;
            if let Some(v) = p.bottom_optimize {
                kb.write_bottom_optimize(v)?;
            }
            if let Some(v) = p.game_mode {
                kb.write_game_mode(v)?;
            }
            if p.dead_band_top.is_some() || p.dead_band_bottom.is_some() {
                let cur_db = kb.read_dead_band().unwrap_or(DeadBand {
                    top_mm: 0.0,
                    bottom_mm: 0.0,
                });
                kb.write_dead_band(&DeadBand {
                    top_mm: p.dead_band_top.unwrap_or(cur_db.top_mm),
                    bottom_mm: p.dead_band_bottom.unwrap_or(cur_db.bottom_mm),
                })?;
            }
            packets += 4;
        }

        // On persist=true, write full actuation / RT tables directly with persist=true
        // instead of volatile-write -> readback -> flash-write; only read back live tables
        // for sections that matched in RAM (`None`).
        if persist {
            match self.actuation {
                Some(ref act) if act.len() == kb.total_keys() => {
                    packets += kb.write_actuation_bulk(act, 0, true)?;
                }
                Some(ref act) => {
                    packets += kb.write_actuation_bulk(act, 0, false)?;
                    let live = kb.read_actuation_bulk(0, None)?;
                    packets += kb.write_actuation_bulk(&live, 0, true)?;
                }
                None => {
                    let live = kb.read_actuation_bulk(0, None)?;
                    packets += kb.write_actuation_bulk(&live, 0, true)?;
                }
            }
            match self.rapid_trigger {
                Some(ref rt) if rt.len() == kb.total_keys() => {
                    packets += kb.write_rapid_trigger_bulk(rt, 0, true)?;
                }
                Some(ref rt) => {
                    packets += kb.write_rapid_trigger_bulk(rt, 0, false)?;
                    let live = kb.read_rapid_trigger_bulk(0, None)?;
                    packets += kb.write_rapid_trigger_bulk(&live, 0, true)?;
                }
                None => {
                    let live = kb.read_rapid_trigger_bulk(0, None)?;
                    packets += kb.write_rapid_trigger_bulk(&live, 0, true)?;
                }
            }
        } else {
            if let Some(ref act) = self.actuation {
                packets += kb.write_actuation_bulk(act, 0, false)?;
            }
            if let Some(ref rt) = self.rapid_trigger {
                packets += kb.write_rapid_trigger_bulk(rt, 0, false)?;
            }
        }
        if let Some(ref km) = self.keymap {
            kb.write_keymap(km)?;
            packets += km.len().div_ceil(28);
        }
        if let Some(ref kc) = self.key_colors {
            packets += kb.write_all_key_colors(kc)?;
        }
        if let Some(ref li) = self.light {
            kb.write_light_info(li)?;
            packets += 1;
        }

        if persist && (self.has_lighting || self.light.is_some() || self.key_colors.is_some()) {
            kb.save_lighting()?;
            packets += 1;
        }
        Ok(packets)
    }
}

pub fn default_profile(name: &str) -> Profile {
    Profile {
        profile_version: PROFILE_VERSION,
        name: name.to_string(),
        description:
            "Plain baseline: 1.50 mm actuation, no lighting, no rapid trigger, no advanced keys."
                .to_string(),
        actuation: ActuationSection {
            default_mm: 1.50,
            overrides_mm: BTreeMap::new(),
        },
        rapid_trigger: RapidTriggerSection {
            default: RapidTriggerSpec {
                enabled: false,
                press_mm: 0.50,
                release_mm: 0.50,
            },
            overrides: BTreeMap::new(),
        },
        keymap_hex: None,
        key_colors: Some(vec![[0, 0, 0]; TOTAL_KEYS]),
        light: Some(LightInfo::default()),
        advanced_keys: Some(
            (0..ADVANCED_KEY_SLOTS)
                .map(|i| AdvancedKey::empty(i as u8))
                .collect(),
        ),
        performance: Some(PerformanceSettings {
            wasd_switch: Some(0),
            mac_switch: Some(0),
            win_lock: Some(0),
            nkro_switch: Some(0),
            rgb_area: Some(0),
            bottom_optimize: Some(0),
            game_mode: Some(0),
            dead_band_top: None,
            dead_band_bottom: None,
        }),
        tap_dance: None,
        dks: None,
        triggers: None,
        trigger_exe: None,
        trigger_title: None,
    }
}

pub fn ensure_default_profile(profile_dir: &Path) -> bool {
    if std::fs::create_dir_all(profile_dir).is_err() {
        return false;
    }
    let has_any = std::fs::read_dir(profile_dir)
        .ok()
        .map(|rd| {
            rd.filter_map(Result::ok)
                .any(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
        })
        .unwrap_or(false);
    if has_any {
        return false;
    }
    default_profile(DEFAULT_PROFILE_NAME)
        .save(&profile_dir.join(format!("{DEFAULT_PROFILE_NAME}.json")))
        .is_ok()
}

pub fn available_profiles(profile_dir: &Path) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(profile_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .filter_map(Result::ok)
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect();
    names.sort();
    names
}
