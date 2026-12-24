use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::device::{Mad68, RapidTrigger};
use crate::features::{
    AdvancedKey, BoxLight, DeadBand, Dks, DksAction, KeyboardFeature, LightInfo,
};
use crate::profile::COLOR_TOLERANCE;
use crate::protocol::{Cmd, KeyboardValue, Vendor};

pub const BACKUP_VERSION: u32 = 2;
pub const ADVANCED_KEY_SLOTS: usize = 16;
pub const DKS_SLOTS: usize = 16;

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupBlob {
    pub size: usize,
    pub sha256: String,
    pub hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupActuationEntry {
    pub row: usize,
    pub col: usize,
    pub mm: f32,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRtEntry {
    pub row: usize,
    pub col: usize,
    pub enabled: bool,
    pub press_mm: f32,
    pub release_mm: f32,
    pub raw: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupGeometry {
    pub board: String,
    pub layers: usize,
    pub rows: usize,
    pub cols: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupDeviceInfo {
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial: Option<String>,
    pub protocol_version: u16,
    pub layer_count: u8,
    pub macro_count: u8,
    pub macro_buffer_size: u16,
}

pub fn capture_backup(kb: &Mad68) -> Result<serde_json::Value, String> {
    let keymap = kb.read_keymap()?;
    let macro_buffer_size = kb.macro_buffer_size()?;
    let macros = kb.read_macros()?;

    let act_bulk = kb.read_actuation_bulk(0, None)?;
    let rt_bulk = kb.read_rapid_trigger_bulk(0, None)?;
    let actuation: Vec<BackupActuationEntry> = act_bulk
        .into_iter()
        .enumerate()
        .map(|(i, mm)| {
            let (row, col) = kb.key_rowcol(i);
            BackupActuationEntry {
                row,
                col,
                mm,
                raw: String::new(),
            }
        })
        .collect();
    let rapid_trigger: Vec<BackupRtEntry> = rt_bulk
        .into_iter()
        .map(|rt| BackupRtEntry {
            row: rt.row as usize,
            col: rt.col as usize,
            enabled: rt.enabled,
            press_mm: rt.press_mm,
            release_mm: rt.release_mm,
            raw: String::new(),
        })
        .collect();

    let mut keyboard_values = BTreeMap::new();
    let mut volatile_observations = BTreeMap::new();
    for kv in KeyboardValue::ALL {
        let val = match kb.keyboard_value(kv as u8) {
            Ok(r) => hex::encode(r.payload()),
            Err(e) => format!("ERROR: {e}"),
        };
        if kv.is_volatile() {
            volatile_observations.insert(kv.name().to_string(), val);
        } else {
            keyboard_values.insert(kv.name().to_string(), val);
        }
    }

    let scalar_vendor = [
        Vendor::DeadBand,
        Vendor::Feature,
        Vendor::GameMode,
        Vendor::BottomOptimizeSwitch,
        Vendor::LightInfo,
        Vendor::Layer,
        Vendor::Rs,
        Vendor::BoxLight,
        Vendor::MixAxle,
        Vendor::GetCustomLamplight,
    ];
    let mut vendor_scalars = BTreeMap::new();
    for sub in scalar_vendor {
        let val = match kb.vendor_get(sub, &[]) {
            Ok(r) => hex::encode(r.payload()),
            Err(e) => format!("ERROR: {e}"),
        };
        vendor_scalars.insert(sub.name().to_string(), val);
    }

    let mut dks_probe = Vec::new();
    for (row, col) in kb.iter_keys() {
        match kb.vendor_get(Vendor::Dks, &[row as u8, col as u8]) {
            Ok(r) => dks_probe.push(serde_json::json!({
                "row": row, "col": col, "raw": hex::encode(r.payload())
            })),
            Err(e) => dks_probe.push(serde_json::json!({
                "row": row, "col": col, "error": e
            })),
        }
    }

    let mut features = serde_json::Map::new();
    features.insert(
        "dead_band".into(),
        match kb.read_dead_band() {
            Ok(v) => serde_json::to_value(v).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "feature_flags".into(),
        match kb.read_feature() {
            Ok(v) => serde_json::to_value(v).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "game_mode".into(),
        match kb.read_game_mode() {
            Ok(v) => serde_json::json!(v),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "bottom_optimize".into(),
        match kb.read_bottom_optimize() {
            Ok(v) => serde_json::json!(v),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "box_light".into(),
        match kb.read_box_light() {
            Ok(v) => serde_json::to_value(v).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "light_info".into(),
        match kb.read_light_info() {
            Ok(v) => serde_json::to_value(v).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );
    features.insert(
        "key_colors".into(),
        match kb.read_all_key_colors() {
            Ok(v) => serde_json::to_value(v).unwrap_or_default(),
            Err(e) => serde_json::json!({ "error": e }),
        },
    );

    let mut advanced_keys = Vec::new();
    for i in 0..ADVANCED_KEY_SLOTS {
        match kb.read_advanced_key(i as u8) {
            Ok(v) => advanced_keys.push(serde_json::to_value(v).unwrap_or_default()),
            Err(e) => advanced_keys.push(serde_json::json!({ "index": i, "error": e })),
        }
    }

    let mut dks_entries = Vec::new();
    for i in 0..DKS_SLOTS {
        match kb.read_dks(i as u8) {
            Ok(v) => dks_entries.push(serde_json::to_value(v).unwrap_or_default()),
            Err(e) => dks_entries.push(serde_json::json!({ "index": i, "error": e })),
        }
    }

    let macros_decoded = match kb.read_macro_steps() {
        Ok(m) => serde_json::to_value(m).unwrap_or_default(),
        Err(e) => serde_json::json!([{ "error": e }]),
    };

    Ok(serde_json::json!({
        "backup_version": BACKUP_VERSION,
        "captured_utc": Utc::now().to_rfc3339(),
        "host": {
            "platform": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
        },
        "device": BackupDeviceInfo {
            vendor_id: kb.info.vendor_id,
            product_id: kb.info.product_id,
            manufacturer: kb.info.manufacturer_string.clone(),
            product: kb.info.product_string.clone(),
            serial: kb.info.serial_number.clone(),
            protocol_version: kb.protocol_version().unwrap_or(0),
            layer_count: kb.layer_count().unwrap_or(4),
            macro_count: kb.macro_count().unwrap_or(16),
            macro_buffer_size,
        },
        "geometry": BackupGeometry {
            board: kb.spec.name.clone(),
            layers: kb.spec.layers,
            rows: kb.matrix_rows(),
            cols: kb.matrix_cols(),
        },
        "keymap": BackupBlob {
            size: keymap.len(),
            sha256: sha256_hex(&keymap),
            hex: hex::encode(&keymap),
        },
        "macros": BackupBlob {
            size: macros.len(),
            sha256: sha256_hex(&macros),
            hex: hex::encode(&macros),
        },
        "actuation": actuation,
        "rapid_trigger": rapid_trigger,
        "keyboard_values": keyboard_values,
        "volatile_observations": volatile_observations,
        "vendor_scalars": vendor_scalars,
        "features": features,
        "advanced_keys": advanced_keys,
        "dks": dks_entries,
        "macros_decoded": macros_decoded,
        "dks_probe": dks_probe,
    }))
}

pub fn save_backup_to_dir(kb: &Mad68, backups_dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(backups_dir).map_err(|e| e.to_string())?;
    let stamp = Utc::now().format("%Y%m%dT%H%M%S%.3fZ");
    let dest = backups_dir.join(format!("MADlad-backup-{stamp}.json"));
    let data = capture_backup(kb)?;
    let text = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    crate::paths::atomic_write(&dest, text.as_bytes())?;
    Ok(dest)
}

pub fn emergency_backup(kb: &Mad68, backups_dir: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(backups_dir).map_err(|e| e.to_string())?;
    let stamp = Utc::now().format("%Y%m%dT%H%M%S%.3fZ");
    let dest = backups_dir.join(format!("pre-factory-reset-{stamp}.json"));
    let keymap = kb.read_keymap()?;
    let macros = kb.read_macros()?;
    let act_bulk = kb.read_actuation_bulk(0, None)?;
    let actuation: Vec<serde_json::Value> = act_bulk
        .iter()
        .enumerate()
        .map(|(i, &mm)| {
            let (row, col) = kb.key_rowcol(i);
            serde_json::json!({ "row": row, "col": col, "mm": mm })
        })
        .collect();
    let rapid_trigger = kb.read_rapid_trigger_bulk(0, None)?;
    let advanced_keys: Vec<AdvancedKey> = (0..ADVANCED_KEY_SLOTS)
        .filter_map(|i| kb.read_advanced_key(i as u8).ok())
        .collect();
    let key_colors = kb.read_all_key_colors()?;
    let light_info = kb.read_light_info()?;
    let data = serde_json::json!({
        "backup_version": BACKUP_VERSION,
        "captured_utc": Utc::now().to_rfc3339(),
        "note": "taken automatically immediately before a factory reset",
        "device": {
            "name": kb.spec.name,
            "vendor_id": kb.info.vendor_id,
            "product_id": kb.info.product_id,
            "serial": kb.info.serial_number,
        },
        "keymap": {
            "size": keymap.len(),
            "sha256": sha256_hex(&keymap),
            "hex": hex::encode(&keymap),
        },
        "macros": {
            "size": macros.len(),
            "sha256": sha256_hex(&macros),
            "hex": hex::encode(&macros),
        },
        "actuation": actuation,
        "rapid_trigger": rapid_trigger,
        "advanced_keys": advanced_keys,
        "features": {
            "light_info": light_info,
            "key_colors": key_colors,
        },
    });
    let text = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
    crate::paths::atomic_write(&dest, text.as_bytes())?;
    Ok(dest)
}

#[derive(Default)]
pub struct RestoreChanges {
    pub keymap: Option<Vec<u8>>,
    pub macros: Option<Vec<u8>>,
    pub actuation: Vec<(u8, u8, f32)>,
    pub rapid_trigger: Vec<RapidTrigger>,
    pub dead_band: Option<DeadBand>,
    pub feature_flags: Option<KeyboardFeature>,
    pub game_mode: Option<u8>,
    pub bottom_optimize: Option<u8>,
    pub box_light: Option<BoxLight>,
    pub light_info: Option<LightInfo>,
    pub key_colors: Option<Vec<[u8; 3]>>,
    pub advanced_keys: Vec<AdvancedKey>,
    pub dks: Vec<Dks>,
}

impl RestoreChanges {
    pub fn total(&self) -> usize {
        let mut n = 0;
        if self.keymap.is_some() {
            n += 1;
        }
        if self.macros.is_some() {
            n += 1;
        }
        n += self.actuation.len();
        n += self.rapid_trigger.len();
        if self.dead_band.is_some() {
            n += 1;
        }
        if self.feature_flags.is_some() {
            n += 1;
        }
        if self.game_mode.is_some() {
            n += 1;
        }
        if self.bottom_optimize.is_some() {
            n += 1;
        }
        if self.box_light.is_some() {
            n += 1;
        }
        if self.light_info.is_some() {
            n += 1;
        }
        if self.key_colors.is_some() {
            n += 1;
        }
        n += self.advanced_keys.len();
        n += self.dks.len();
        n
    }
}

pub fn plan_restore(kb: &Mad68, backup: &serde_json::Value) -> Result<RestoreChanges, String> {
    let mut changes = RestoreChanges::default();

    if let Some(ver) = backup.get("backup_version").and_then(|v| v.as_u64()) {
        if ver != 1 && ver != BACKUP_VERSION as u64 {
            return Err(format!(
                "unsupported backup_version {ver}, expected 1 or {BACKUP_VERSION}"
            ));
        }
    }

    let km_hex = backup
        .get("keymap")
        .and_then(|k| k.get("hex"))
        .and_then(|v| v.as_str())
        .ok_or("backup missing keymap.hex")?;
    let want_keymap = hex::decode(km_hex).map_err(|e| format!("bad keymap hex: {e}"))?;
    if let Some(want_sha) = backup
        .get("keymap")
        .and_then(|k| k.get("sha256"))
        .and_then(|v| v.as_str())
    {
        if sha256_hex(&want_keymap) != want_sha {
            return Err("backup keymap sha256 mismatch (file may be corrupted)".to_string());
        }
    }
    if want_keymap.len() != kb.keymap_size() {
        return Err(format!(
            "backup keymap is {} bytes, but the {} expects {}; this backup is from a different board",
            want_keymap.len(),
            kb.spec.name,
            kb.keymap_size()
        ));
    }
    if kb.read_keymap()? != want_keymap {
        changes.keymap = Some(want_keymap);
    }

    let mac_hex = backup
        .get("macros")
        .and_then(|m| m.get("hex"))
        .and_then(|v| v.as_str())
        .ok_or("backup missing macros.hex")?;
    let want_macros = hex::decode(mac_hex).map_err(|e| format!("bad macros hex: {e}"))?;
    if let Some(want_sha) = backup
        .get("macros")
        .and_then(|m| m.get("sha256"))
        .and_then(|v| v.as_str())
    {
        if sha256_hex(&want_macros) != want_sha {
            return Err("backup macros sha256 mismatch (file may be corrupted)".to_string());
        }
    }
    let have_macros = kb.read_macros()?;
    if want_macros.len() != have_macros.len() {
        return Err(format!(
            "backup macro buffer is {} bytes but device reports {}; refusing mismatched buffer",
            want_macros.len(),
            have_macros.len()
        ));
    }
    if have_macros != want_macros {
        changes.macros = Some(want_macros);
    }

    let mut all_actuation = Vec::new();
    if let Some(arr) = backup.get("actuation").and_then(|v| v.as_array()) {
        let have_act = kb.read_actuation_bulk(0, None)?;
        for entry in arr {
            let row = entry
                .get("row")
                .and_then(|v| v.as_u64())
                .ok_or("actuation entry missing row")?;
            let col = entry
                .get("col")
                .and_then(|v| v.as_u64())
                .ok_or("actuation entry missing col")?;
            if row as usize >= kb.spec.rows || col as usize >= kb.spec.cols {
                return Err(format!(
                    "actuation entry ({row},{col}) out of bounds for {} ({}x{})",
                    kb.spec.name, kb.spec.rows, kb.spec.cols
                ));
            }
            let mm = entry
                .get("mm")
                .and_then(|v| v.as_f64())
                .ok_or("actuation entry missing mm")? as f32;
            if !mm.is_finite() || !(0.0..=5.0).contains(&mm) {
                return Err(format!("invalid actuation travel {mm} mm at ({row},{col})"));
            }
            all_actuation.push((row as u8, col as u8, mm));
            let idx = (row as usize) * kb.spec.cols + (col as usize);
            let cur = have_act.get(idx).copied().unwrap_or(1.5);
            if (cur - mm).abs() > 1e-4 {
                changes.actuation.push((row as u8, col as u8, mm));
            }
        }
    }

    if let Some(arr) = backup.get("rapid_trigger").and_then(|v| v.as_array()) {
        let have_rt = kb.read_rapid_trigger_bulk(0, None)?;
        for entry in arr {
            let row = entry
                .get("row")
                .and_then(|v| v.as_u64())
                .ok_or("rapid_trigger entry missing row")?;
            let col = entry
                .get("col")
                .and_then(|v| v.as_u64())
                .ok_or("rapid_trigger entry missing col")?;
            if row as usize >= kb.spec.rows || col as usize >= kb.spec.cols {
                return Err(format!(
                    "rapid_trigger entry ({row},{col}) out of bounds for {} ({}x{})",
                    kb.spec.name, kb.spec.rows, kb.spec.cols
                ));
            }
            let enabled = entry
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let release_mm = entry
                .get("release_mm")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.5) as f32;
            let press_mm = entry
                .get("press_mm")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.5) as f32;
            if !release_mm.is_finite()
                || !press_mm.is_finite()
                || !(0.0..=5.0).contains(&release_mm)
                || !(0.0..=5.0).contains(&press_mm)
            {
                return Err(format!(
                    "invalid rapid_trigger values at ({row},{col}): press={press_mm} release={release_mm}"
                ));
            }
            let want = RapidTrigger {
                row: row as u8,
                col: col as u8,
                enabled,
                release_mm,
                press_mm,
            };
            let idx = (row as usize) * kb.spec.cols + (col as usize);
            let differs = have_rt.get(idx).is_none_or(|cur| {
                cur.enabled != want.enabled
                    || (cur.release_mm - want.release_mm).abs() > 1e-4
                    || (cur.press_mm - want.press_mm).abs() > 1e-4
            });
            if differs {
                changes.rapid_trigger.push(want);
            }
        }
    }

    if let Some(feats) = backup.get("features").and_then(|v| v.as_object()) {
        let valid = |name: &str| -> Option<&serde_json::Value> {
            let v = feats.get(name)?;
            if v.is_null() || v.get("error").is_some() {
                None
            } else {
                Some(v)
            }
        };

        if let Some(v) = valid("dead_band") {
            if let Ok(want) = serde_json::from_value::<DeadBand>(v.clone()) {
                if kb.read_dead_band().ok().as_ref() != Some(&want) {
                    changes.dead_band = Some(want);
                }
            }
        }
        if let Some(v) = valid("feature_flags") {
            if let Ok(want) = serde_json::from_value::<KeyboardFeature>(v.clone()) {
                if kb.read_feature().ok().as_ref() != Some(&want) {
                    changes.feature_flags = Some(want);
                }
            }
        }
        if let Some(v) = valid("game_mode").and_then(|v| v.as_u64()) {
            let want = v as u8;
            if kb.read_game_mode().ok() != Some(want) {
                changes.game_mode = Some(want);
            }
        }
        if let Some(v) = valid("bottom_optimize").and_then(|v| v.as_u64()) {
            let want = v as u8;
            if kb.read_bottom_optimize().ok() != Some(want) {
                changes.bottom_optimize = Some(want);
            }
        }
        if let Some(v) = valid("box_light") {
            if let Ok(want) = serde_json::from_value::<BoxLight>(v.clone()) {
                if kb.read_box_light().ok().as_ref() != Some(&want) {
                    changes.box_light = Some(want);
                }
            }
        }
        if let Some(v) = valid("light_info") {
            if let Ok(want) = serde_json::from_value::<LightInfo>(v.clone()) {
                let differs = match kb.read_light_info() {
                    Ok(have) => {
                        (have.effect, have.speed, have.brightness)
                            != (want.effect, want.speed, want.brightness)
                            || (have.r as i32 - want.r as i32).abs() > COLOR_TOLERANCE
                            || (have.g as i32 - want.g as i32).abs() > COLOR_TOLERANCE
                            || (have.b as i32 - want.b as i32).abs() > COLOR_TOLERANCE
                    }
                    Err(_) => true,
                };
                if differs {
                    changes.light_info = Some(want);
                }
            }
        }
        if let Some(v) = valid("key_colors") {
            if let Ok(want) = serde_json::from_value::<Vec<[u8; 3]>>(v.clone()) {
                if want.len() != kb.total_keys() {
                    return Err(format!(
                        "backup key_colors has {} entries, but {} expects {}; this backup is from a different board",
                        want.len(),
                        kb.spec.name,
                        kb.total_keys()
                    ));
                }
                let differs = match kb.read_all_key_colors() {
                    Ok(have) => {
                        have.len() != want.len()
                            || have.iter().zip(want.iter()).any(|(hc, wc)| {
                                (hc[0] as i32 - wc[0] as i32).abs() > COLOR_TOLERANCE
                                    || (hc[1] as i32 - wc[1] as i32).abs() > COLOR_TOLERANCE
                                    || (hc[2] as i32 - wc[2] as i32).abs() > COLOR_TOLERANCE
                            })
                    }
                    Err(_) => true,
                };
                if differs {
                    changes.key_colors = Some(want);
                }
            }
        }
    }

    if let Some(arr) = backup.get("advanced_keys").and_then(|v| v.as_array()) {
        for entry in arr {
            if entry.get("error").is_some() {
                continue;
            }
            if let Ok(want) = serde_json::from_value::<AdvancedKey>(entry.clone()) {
                if (want.index as usize) >= ADVANCED_KEY_SLOTS {
                    return Err(format!(
                        "advanced_key index {} out of range 0..{}",
                        want.index,
                        ADVANCED_KEY_SLOTS - 1
                    ));
                }
                if kb.read_advanced_key(want.index).ok().as_ref() != Some(&want) {
                    changes.advanced_keys.push(want);
                }
            }
        }
    }

    if let Some(arr) = backup.get("dks").and_then(|v| v.as_array()) {
        for entry in arr {
            if entry.get("error").is_some() {
                continue;
            }
            if let Ok(raw_dks) = serde_json::from_value::<Dks>(entry.clone()) {
                if (raw_dks.index as usize) >= DKS_SLOTS {
                    return Err(format!(
                        "dks index {} out of range 0..{}",
                        raw_dks.index,
                        DKS_SLOTS - 1
                    ));
                }
                let want = Dks {
                    index: raw_dks.index,
                    actions: raw_dks
                        .actions
                        .into_iter()
                        .map(|a| DksAction::from_keycode(a.keycode, a.status))
                        .collect(),
                };
                if kb.read_dks(want.index).ok().as_ref() != Some(&want) {
                    changes.dks.push(want);
                }
            }
        }
    }

    // Writing an advanced key resets actuation on its bound keys in firmware, so
    // re-apply the backup's actuation table whenever any advanced key will be written.
    if !changes.advanced_keys.is_empty() && !all_actuation.is_empty() {
        changes.actuation = all_actuation;
    }

    Ok(changes)
}

pub fn apply_restore(kb: &mut Mad68, changes: &RestoreChanges) -> Result<(), String> {
    if let Some(ref km) = changes.keymap {
        kb.write_keymap(km)?;
    }
    if let Some(ref mac) = changes.macros {
        kb.write_buffer(Cmd::DynamicKeymapMacroSetBuffer, mac, 0)?;
    }
    // If advanced keys will be written without an explicit actuation table in the
    // backup, snapshot live actuation first so bound keys are restored afterwards.
    let preserved_actuation = if !changes.advanced_keys.is_empty() && changes.actuation.is_empty() {
        Some(kb.read_actuation_bulk(0, None)?)
    } else {
        None
    };
    for ak in &changes.advanced_keys {
        kb.write_advanced_key(ak)?;
    }
    if let Some(ref act) = preserved_actuation {
        kb.write_actuation_bulk(act, 0, false)?;
    } else {
        for &(row, col, mm) in &changes.actuation {
            kb.write_actuation_mm(row, col, mm)?;
        }
    }
    for rt in &changes.rapid_trigger {
        kb.write_rapid_trigger(rt)?;
    }
    if let Some(ref db) = changes.dead_band {
        kb.write_dead_band(db)?;
    }
    if let Some(ref ff) = changes.feature_flags {
        kb.write_feature(ff)?;
    }
    if let Some(gm) = changes.game_mode {
        kb.write_game_mode(gm)?;
    }
    if let Some(bo) = changes.bottom_optimize {
        kb.write_bottom_optimize(bo)?;
    }
    if let Some(ref bl) = changes.box_light {
        kb.write_box_light(bl)?;
    }
    if let Some(ref li) = changes.light_info {
        kb.write_light_info(li)?;
    }
    if let Some(ref kc) = changes.key_colors {
        kb.write_all_key_colors(kc)?;
    }
    for d in &changes.dks {
        kb.write_dks(d)?;
    }
    if !changes.actuation.is_empty()
        || !changes.rapid_trigger.is_empty()
        || !changes.advanced_keys.is_empty()
    {
        kb.commit_to_flash()?;
    }
    if changes.light_info.is_some() || changes.key_colors.is_some() || changes.box_light.is_some() {
        kb.save_lighting()?;
    }
    kb.invalidate_populated_cache();
    Ok(())
}
