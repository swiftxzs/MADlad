use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::ffi::CString;
use std::time::{Duration, Instant};

use crate::devices::{self, BoardSpec};
use crate::features::{
    decode_macro, encode_macro, split_macro_buffer, AdvancedKey, BoxLight, DeadBand, Dks,
    KeyboardFeature, LightInfo, MacroStep, TapDance, DKS_ACTION_COUNT, DKS_ACTION_SIZE,
};
use crate::protocol::{
    build, build_buffer_read, build_buffer_write, build_vendor, decode_rgb, decode_rgb_with_gain,
    encode_rgb, encode_rgb_with_gain, get_led_gain, keymap_size, travel_bytes, travel_from_bytes,
    AdvancedKeyMode, Cmd, FlashOp, Reply, SubField, Vendor, ACTUATION_ENTRY_V2, BRIGHTNESS_MAX,
    BULK_FLASH_OP_AT, BULK_OFFSET_AT, BULK_READ_DATA_AT, BULK_SIZE_AT, BULK_WRITE_DATA_AT,
    CUSTOM_CHANNEL, KEYCODE_SIZE, KNOWN_PROTOCOL_VERSION, MAX_ACTUATION_READ, MAX_ACTUATION_WRITE,
    MAX_BUFFER_CHUNK, MAX_PAYLOAD, MAX_RT_READ, MAX_RT_WRITE, RAPID_TRIGGER_ENTRY_V2, REPORT_SIZE,
    USAGE, USAGE_PAGE, VENDOR_ID,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RapidTrigger {
    pub row: u8,
    pub col: u8,
    pub enabled: bool,
    pub release_mm: f32,
    pub press_mm: f32,
}

#[derive(Debug, Clone)]
pub struct HidInterfaceInfo {
    pub path: CString,
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer_string: Option<String>,
    pub product_string: Option<String>,
    pub serial_number: Option<String>,
    pub release_number: u16,
    pub interface_number: i32,
    pub usage_page: u16,
    pub usage: u16,
}

fn from_hidapi_info(d: &hidapi::DeviceInfo) -> HidInterfaceInfo {
    HidInterfaceInfo {
        path: d.path().to_owned(),
        vendor_id: d.vendor_id(),
        product_id: d.product_id(),
        manufacturer_string: d.manufacturer_string().map(|s| s.to_string()),
        product_string: d.product_string().map(|s| s.to_string()),
        serial_number: d.serial_number().map(|s| s.to_string()),
        release_number: d.release_number(),
        interface_number: d.interface_number(),
        usage_page: d.usage_page(),
        usage: d.usage(),
    }
}

#[allow(dead_code)]
pub fn find_interfaces() -> Result<Vec<HidInterfaceInfo>, String> {
    let api = HidApi::new().map_err(|e| format!("HID init failed: {e}"))?;
    let mut list: Vec<HidInterfaceInfo> = api
        .device_list()
        .filter(|d| d.vendor_id() == VENDOR_ID)
        .map(from_hidapi_info)
        .collect();
    list.sort_by(|a, b| {
        (a.product_id, a.interface_number, a.usage_page).cmp(&(
            b.product_id,
            b.interface_number,
            b.usage_page,
        ))
    });
    Ok(list)
}

fn in_bootloader_with(api: &HidApi) -> bool {
    api.device_list()
        .any(|d| d.vendor_id() == VENDOR_ID && devices::is_bootloader_pid(d.product_id()))
}

pub fn in_bootloader() -> bool {
    let Ok(api) = HidApi::new() else {
        return false;
    };
    in_bootloader_with(&api)
}

fn find_config_interface_with(
    api: &HidApi,
    product_id: Option<u16>,
) -> Result<HidInterfaceInfo, String> {
    let mut candidates: Vec<HidInterfaceInfo> = api
        .device_list()
        .filter(|d| {
            d.vendor_id() == VENDOR_ID
                && d.usage_page() == USAGE_PAGE
                && d.usage() == USAGE
                && match product_id {
                    Some(pid) => d.product_id() == pid,
                    None => devices::is_known_pid(d.product_id()),
                }
        })
        .map(from_hidapi_info)
        .collect();

    // Fall back to unlisted 0x373B boards exposing the vendor HID config interface
    // so they can reach the read-only diagnostic / board-report flow.
    if candidates.is_empty() && product_id.is_none() {
        candidates = api
            .device_list()
            .filter(|d| {
                d.vendor_id() == VENDOR_ID
                    && d.usage_page() == USAGE_PAGE
                    && d.usage() == USAGE
                    && !devices::is_bootloader_pid(d.product_id())
            })
            .map(from_hidapi_info)
            .collect();
    }

    if candidates.is_empty() {
        if in_bootloader_with(api) {
            return Err(
                "Keyboard is in bootloader mode. Unplug and replug the USB cable to return to normal mode."
                    .to_string(),
            );
        }
        return Err(format!(
            "No compatible Madlions keyboard found (VID {:#06x}, usage page {:#06x} / usage {:#04x}). Connect it directly rather than through a hub or KVM that filters HID, then click Re-scan.",
            VENDOR_ID, USAGE_PAGE, USAGE
        ));
    }

    candidates
        .sort_by(|a, b| (a.product_id, a.path.as_bytes()).cmp(&(b.product_id, b.path.as_bytes())));
    Ok(candidates.remove(0))
}

pub fn find_config_interface(product_id: Option<u16>) -> Result<HidInterfaceInfo, String> {
    let api = HidApi::new().map_err(|e| format!("HID init failed: {e}"))?;
    find_config_interface_with(&api, product_id)
}

#[derive(Debug, Clone, Copy)]
pub struct OpenOptions {
    pub writes: bool,
    pub dangerous: bool,
    pub timeout_ms: i32,
    pub product_id: Option<u16>,
    pub allow_unverified: bool,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            writes: false,
            dangerous: false,
            timeout_ms: 1000,
            product_id: None,
            allow_unverified: false,
        }
    }
}

pub trait HidTransport: Send {
    fn write_report(&self, data: &[u8]) -> Result<usize, String>;
    fn read_report(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String>;
}

struct RealHidTransport(HidDevice);

impl HidTransport for RealHidTransport {
    fn write_report(&self, data: &[u8]) -> Result<usize, String> {
        self.0
            .write(data)
            .map_err(|e| format!("HID write failed: {e}"))
    }

    fn read_report(&self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        self.0
            .read_timeout(buf, timeout_ms)
            .map_err(|e| format!("HID read failed: {e}"))
    }
}

pub const FLASH_SETTLE: Duration = Duration::from_millis(200);

pub struct Mad68 {
    writes: bool,
    dangerous: bool,
    timeout_ms: i32,
    allow_unverified: bool,
    flash_settle: Duration,
    dev: Box<dyn HidTransport>,
    pub info: HidInterfaceInfo,
    pub spec: BoardSpec,
    protocol_version_cached: Option<u16>,
    populated_cache: Option<Vec<bool>>,
    populated_known: bool,
}

impl Mad68 {
    #[cfg(test)]
    pub(crate) fn from_transport(
        dev: Box<dyn HidTransport>,
        opts: OpenOptions,
        spec: BoardSpec,
    ) -> Self {
        let info = HidInterfaceInfo {
            path: CString::new("mock://mad68").unwrap(),
            vendor_id: VENDOR_ID,
            product_id: spec.product_id,
            manufacturer_string: Some("Mock".into()),
            product_string: Some(spec.name.clone()),
            serial_number: Some("MOCK-0001".into()),
            release_number: 0,
            interface_number: 1,
            usage_page: USAGE_PAGE,
            usage: USAGE,
        };
        let mut kb = Self {
            writes: opts.writes,
            dangerous: opts.dangerous,
            timeout_ms: opts.timeout_ms,
            allow_unverified: opts.allow_unverified,
            flash_settle: Duration::ZERO,
            dev,
            info,
            spec,
            protocol_version_cached: Some(KNOWN_PROTOCOL_VERSION),
            populated_cache: None,
            populated_known: false,
        };
        if let Ok(v) = kb.protocol_version() {
            kb.protocol_version_cached = Some(v);
        }
        kb
    }

    pub fn open(opts: OpenOptions) -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HID init failed: {e}"))?;
        let iface = find_config_interface_with(&api, opts.product_id)?;
        let dev = api
            .open_path(&iface.path)
            .map_err(|e| format!("could not open HID device: {e}"))?;
        let _ = dev.set_blocking_mode(true);
        let pid = iface.product_id;
        let spec = devices::describe(pid, iface.product_string.as_deref());
        let allow_unverified = opts.allow_unverified || devices::is_unlocked(pid);

        let mut kb = Self {
            writes: opts.writes,
            dangerous: opts.dangerous,
            timeout_ms: opts.timeout_ms,
            allow_unverified,
            flash_settle: FLASH_SETTLE,
            dev: Box::new(RealHidTransport(dev)),
            info: iface,
            spec,
            protocol_version_cached: None,
            populated_cache: None,
            populated_known: false,
        };
        kb.protocol_version_cached = kb.protocol_version().ok();
        Ok(kb)
    }

    pub fn total_keys(&self) -> usize {
        self.spec.total_keys()
    }

    pub fn matrix_rows(&self) -> usize {
        self.spec.rows
    }

    pub fn matrix_cols(&self) -> usize {
        self.spec.cols
    }

    pub fn layer_count_spec(&self) -> usize {
        self.spec.layers
    }

    pub fn keymap_size(&self) -> usize {
        keymap_size(self.spec.rows, self.spec.cols, self.spec.layers)
    }

    pub fn firmware_version(&self) -> Option<u16> {
        self.protocol_version_cached
    }

    /// Temporarily permits an unverified single-key write probe on the already-open
    /// handle so diagnostics never open a second concurrent HID handle.
    pub(crate) fn with_write_probe_override<R>(&mut self, f: impl FnOnce(&Mad68) -> R) -> R {
        let prev_writes = self.writes;
        let prev_unverified = self.allow_unverified;
        self.writes = true;
        self.allow_unverified = true;
        let res = f(self);
        self.writes = prev_writes;
        self.allow_unverified = prev_unverified;
        res
    }

    /// Temporarily permits a user-confirmed dangerous command (calibration start /
    /// factory reset) on the already-open handle without opening a second HID handle.
    pub(crate) fn with_dangerous_override<R>(&mut self, f: impl FnOnce(&Mad68) -> R) -> R {
        let prev_writes = self.writes;
        let prev_dangerous = self.dangerous;
        self.writes = true;
        self.dangerous = true;
        let res = f(self);
        self.writes = prev_writes;
        self.dangerous = prev_dangerous;
        res
    }

    pub fn firmware_verified(&self) -> bool {
        self.protocol_version_cached == Some(KNOWN_PROTOCOL_VERSION)
    }

    pub fn set_allow_unverified(&mut self, allow: bool) {
        self.allow_unverified = allow;
    }

    pub fn writes_allowed(&self) -> bool {
        (self.firmware_verified() && self.spec.verified) || self.allow_unverified
    }

    #[allow(dead_code)]
    pub fn key_index(&self, row: usize, col: usize) -> usize {
        row * self.spec.cols + col
    }

    pub fn key_rowcol(&self, index: usize) -> (usize, usize) {
        (index / self.spec.cols, index % self.spec.cols)
    }

    pub fn iter_keys(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let rows = self.spec.rows;
        let cols = self.spec.cols;
        (0..rows).flat_map(move |r| (0..cols).map(move |c| (r, c)))
    }

    pub(crate) fn check_packet(&self, packet: &[u8; REPORT_SIZE]) -> Result<(), String> {
        Self::check_packet_policy(
            packet,
            self.writes,
            self.dangerous,
            self.allow_unverified,
            self.firmware_verified(),
            self.spec.verified,
            self.protocol_version_cached,
            &self.spec.name,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn check_packet_policy(
        packet: &[u8; REPORT_SIZE],
        writes: bool,
        dangerous: bool,
        allow_unverified: bool,
        firmware_verified: bool,
        spec_verified: bool,
        protocol_version_cached: Option<u16>,
        board_name: &str,
    ) -> Result<(), String> {
        let cmd = Cmd::from_u8(packet[0])
            .ok_or_else(|| format!("refusing to send unknown command {:#04x}", packet[0]))?;

        if cmd == Cmd::Unhandled {
            return Err("refusing to send Cmd::Unhandled (0xFF)".to_string());
        }

        let vendor_sub = if matches!(cmd, Cmd::GetKeyboardValue | Cmd::SetKeyboardValue)
            && packet[1] == CUSTOM_CHANNEL
        {
            let sub = Vendor::from_u8(packet[2]).ok_or_else(|| {
                format!(
                    "refusing to send unknown vendor sub-command {:#04x}",
                    packet[2]
                )
            })?;
            Some(sub)
        } else {
            None
        };

        if let Some(sub) = vendor_sub {
            if sub.is_dangerous() && !dangerous {
                return Err(format!(
                    "vendor sub-command {} is destructive (calibration / reset / firmware flash) and needs dangerous=true.",
                    sub.name()
                ));
            }
        }

        let is_vial_write = if cmd == Cmd::VialPrefix {
            if packet[1] == Vendor::ENTRY_OP {
                match packet[2] {
                    x if x == Vendor::TapDanceGet as u8 => false,
                    x if x == Vendor::TapDanceSet as u8 => true,
                    other => {
                        return Err(format!(
                            "refusing to send unknown VialPrefix entry op {:#04x}",
                            other
                        ));
                    }
                }
            } else {
                return Err(format!(
                    "refusing to send unknown VialPrefix sub-command {:#04x}",
                    packet[1]
                ));
            }
        } else {
            false
        };

        let is_write = cmd.is_write() || is_vial_write;

        if cmd.is_dangerous() && !dangerous {
            return Err(format!(
                "{:?} wipes onboard state or reboots to bootloader; needs dangerous=true.",
                cmd
            ));
        }

        if is_write && writes && !allow_unverified && !(firmware_verified && spec_verified) {
            let got = protocol_version_cached
                .map(|v| v.to_string())
                .unwrap_or_else(|| "no answer".to_string());
            let why = if !firmware_verified {
                format!(
                    "it reports protocol version {}, and this driver's packet layouts were only confirmed against version {}",
                    got, KNOWN_PROTOCOL_VERSION
                )
            } else {
                format!(
                    "the {} has never been run against this driver -- its support is inferred from sharing a controller with a board that has",
                    board_name
                )
            };
            return Err(format!(
                "Writing is locked because {}. Open the Device tab and choose Enable writing to unlock it.",
                why
            ));
        }

        if is_write && !writes {
            return Err(format!(
                "{:?} mutates onboard memory and this handle is read-only.",
                cmd
            ));
        }

        Ok(())
    }

    fn check_key_coords(&self, row: u8, col: u8) -> Result<(), String> {
        if (row as usize) >= self.spec.rows || (col as usize) >= self.spec.cols {
            return Err(format!(
                "key ({}, {}) out of bounds for {} ({}x{})",
                row, col, self.spec.name, self.spec.rows, self.spec.cols
            ));
        }
        Ok(())
    }

    fn check_layer(&self, layer: u8) -> Result<(), String> {
        if (layer as usize) >= self.spec.layers {
            return Err(format!(
                "layer {} out of bounds for {} ({} layers)",
                layer, self.spec.name, self.spec.layers
            ));
        }
        Ok(())
    }

    pub fn send(&self, packet: [u8; REPORT_SIZE]) -> Result<Reply, String> {
        self.check_packet(&packet)?;

        let mut out_buf = [0u8; REPORT_SIZE + 1];
        out_buf[0] = 0x00;
        out_buf[1..].copy_from_slice(&packet);
        let written = self.dev.write_report(&out_buf)?;
        if written != out_buf.len() {
            return Err(format!(
                "HID partial write: sent {} of {} bytes",
                written,
                out_buf.len()
            ));
        }

        let want = packet[0];
        let want_vendor: Option<(u8, Option<u8>)> = if (want == Cmd::GetKeyboardValue as u8
            || want == Cmd::SetKeyboardValue as u8)
            && packet[1] == CUSTOM_CHANNEL
        {
            Some((packet[1], Some(packet[2])))
        } else if want == Cmd::CustomGetValue as u8 || want == Cmd::CustomSetValue as u8 {
            Some((packet[1], None))
        } else {
            None
        };

        let deadline = Instant::now() + Duration::from_millis(self.timeout_ms.max(1) as u64);
        let mut in_buf = [0u8; REPORT_SIZE];
        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let remaining_ms = (deadline - now).as_millis();
            let remaining = remaining_ms.clamp(1, i32::MAX as u128) as i32;
            let n = self.dev.read_report(&mut in_buf, remaining)?;
            if n == 0 {
                continue;
            }
            if n < REPORT_SIZE {
                return Err(format!(
                    "HID truncated read: got {} of {} bytes",
                    n, REPORT_SIZE
                ));
            }
            let mut raw = [0u8; REPORT_SIZE];
            raw.copy_from_slice(&in_buf[..REPORT_SIZE]);
            let reply = Reply::new(raw);

            let matches = if reply.command_id() != want {
                false
            } else if let Some((b1, b2_opt)) = want_vendor {
                if reply.raw[1] != b1 {
                    false
                } else if let Some(b2) = b2_opt {
                    reply.raw[2] == b2
                } else {
                    true
                }
            } else {
                true
            };

            if matches {
                return Ok(reply);
            }
            if reply.is_unhandled() {
                return Err(format!(
                    "firmware reported command {:#04x} as unhandled (reply {:02x} {:02x} {:02x} {:02x})",
                    want, reply.raw[0], reply.raw[1], reply.raw[2], reply.raw[3]
                ));
            }
        }

        let mut detail = format!("command {:#04x}", want);
        if let Some((_, Some(sub))) = want_vendor {
            detail.push_str(&format!(" vendor {:#04x}", sub));
        }
        Err(format!("timed out waiting for reply to {}", detail))
    }

    pub fn cmd(&self, cmd: Cmd, payload: &[u8]) -> Result<Reply, String> {
        self.send(build(cmd, payload)?)
    }

    pub fn vendor(&self, cmd: Cmd, sub: Vendor, payload: &[u8]) -> Result<Reply, String> {
        self.send(build_vendor(cmd, sub, payload)?)
    }

    pub fn vendor_get(&self, sub: Vendor, payload: &[u8]) -> Result<Reply, String> {
        self.vendor(Cmd::GetKeyboardValue, sub, payload)
    }

    pub fn vendor_set(&self, sub: Vendor, payload: &[u8]) -> Result<Reply, String> {
        self.vendor(Cmd::SetKeyboardValue, sub, payload)
    }

    // basic queries

    pub fn protocol_version(&self) -> Result<u16, String> {
        let r = self.cmd(Cmd::GetProtocolVersion, &[])?;
        let p = r.payload();
        Ok(u16::from_be_bytes([p[0], p[1]]))
    }

    pub fn layer_count(&self) -> Result<u8, String> {
        Ok(self.cmd(Cmd::DynamicKeymapGetLayerCount, &[])?.payload()[0])
    }

    pub fn macro_count(&self) -> Result<u8, String> {
        Ok(self.cmd(Cmd::DynamicKeymapMacroGetCount, &[])?.payload()[0])
    }

    pub fn macro_buffer_size(&self) -> Result<u16, String> {
        let r = self.cmd(Cmd::DynamicKeymapMacroGetBufferSize, &[])?;
        let p = r.payload();
        Ok(u16::from_be_bytes([p[0], p[1]]))
    }

    pub fn keyboard_value(&self, value: u8) -> Result<Reply, String> {
        self.cmd(Cmd::GetKeyboardValue, &[value])
    }

    // buffer I/O

    pub fn read_buffer(&self, cmd: Cmd, size: usize, base: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::with_capacity(size);
        while out.len() < size {
            let want = MAX_BUFFER_CHUNK.min(size - out.len());
            let off = base
                .checked_add(out.len())
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| {
                    format!(
                        "buffer read offset overflow at base={base} len={}",
                        out.len()
                    )
                })?;
            let pkt = build_buffer_read(cmd, off, want as u8)?;
            let reply = self.send(pkt)?;
            let chunk = reply.buffer_data();
            if chunk.is_empty() {
                return Err(format!(
                    "{:?} at offset {:#06x} returned no data",
                    cmd,
                    base + out.len()
                ));
            }
            let take = want.min(chunk.len());
            out.extend_from_slice(&chunk[..take]);
        }
        out.truncate(size);
        Ok(out)
    }

    pub fn write_buffer(&self, cmd: Cmd, data: &[u8], base: usize) -> Result<(), String> {
        for (i, chunk) in data.chunks(MAX_BUFFER_CHUNK).enumerate() {
            let off = base
                .checked_add(i * MAX_BUFFER_CHUNK)
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| format!("buffer write offset overflow at base={base} chunk={i}"))?;
            let pkt = build_buffer_write(cmd, off, chunk)?;
            self.send(pkt)?;
        }
        Ok(())
    }

    // keymap

    pub fn read_keymap(&self) -> Result<Vec<u8>, String> {
        self.read_buffer(Cmd::DynamicKeymapGetBuffer, self.keymap_size(), 0)
    }

    pub fn write_keymap(&mut self, data: &[u8]) -> Result<(), String> {
        let want = self.keymap_size();
        if data.len() != want {
            return Err(format!(
                "keymap for the {} must be {} bytes ({} layers x {} x {} x {}), got {}",
                self.spec.name,
                want,
                self.spec.layers,
                self.spec.rows,
                self.spec.cols,
                KEYCODE_SIZE,
                data.len()
            ));
        }
        let res = self.write_buffer(Cmd::DynamicKeymapSetBuffer, data, 0);
        self.invalidate_populated_cache();
        res
    }

    #[allow(dead_code)]
    pub fn read_keycode(&self, layer: u8, row: u8, col: u8) -> Result<u16, String> {
        self.check_layer(layer)?;
        self.check_key_coords(row, col)?;
        let r = self.cmd(Cmd::DynamicKeymapGetKeycode, &[layer, row, col])?;
        let p = r.payload();
        Ok(u16::from_be_bytes([p[3], p[4]]))
    }

    pub fn write_keycode(
        &mut self,
        layer: u8,
        row: u8,
        col: u8,
        keycode: u16,
    ) -> Result<(), String> {
        self.check_layer(layer)?;
        self.check_key_coords(row, col)?;
        let [hi, lo] = keycode.to_be_bytes();
        self.cmd(Cmd::DynamicKeymapSetKeycode, &[layer, row, col, hi, lo])?;
        self.invalidate_populated_cache();
        Ok(())
    }

    pub fn read_macros(&self) -> Result<Vec<u8>, String> {
        let sz = self.macro_buffer_size()? as usize;
        self.read_buffer(Cmd::DynamicKeymapMacroGetBuffer, sz, 0)
    }

    // HE features (single)

    #[allow(dead_code)]
    pub fn read_actuation_mm(&self, row: u8, col: u8) -> Result<f32, String> {
        self.check_key_coords(row, col)?;
        let r = self.vendor_get(Vendor::OneTogTh, &[row, col])?;
        Ok(travel_from_bytes(&r.payload()[4..6]))
    }

    pub fn write_actuation_mm(&self, row: u8, col: u8, mm: f32) -> Result<(), String> {
        self.check_key_coords(row, col)?;
        let tb = travel_bytes(mm);
        self.vendor_set(Vendor::OneTogTh, &[row, col, tb[0], tb[1]])?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn read_rapid_trigger(&self, row: u8, col: u8) -> Result<RapidTrigger, String> {
        self.check_key_coords(row, col)?;
        let r = self.vendor_get(Vendor::OneRt, &[row, col])?;
        let p = r.payload();
        Ok(RapidTrigger {
            row: p[2],
            col: p[3],
            enabled: p[4] != 0,
            release_mm: travel_from_bytes(&p[5..7]),
            press_mm: travel_from_bytes(&p[7..9]),
        })
    }

    pub fn write_rapid_trigger(&self, rt: &RapidTrigger) -> Result<(), String> {
        self.check_key_coords(rt.row, rt.col)?;
        let rel = travel_bytes(rt.release_mm);
        let prs = travel_bytes(rt.press_mm);
        self.vendor_set(
            Vendor::OneRt,
            &[
                rt.row,
                rt.col,
                if rt.enabled { 1 } else { 0 },
                rel[0],
                rel[1],
                prs[0],
                prs[1],
            ],
        )?;
        Ok(())
    }

    // HE features (bulk)

    fn bulk_request(
        &self,
        sub: Vendor,
        offset: u16,
        count: u8,
    ) -> Result<[u8; REPORT_SIZE], String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = sub as u8;
        let [hi, lo] = offset.to_be_bytes();
        payload[BULK_OFFSET_AT - 1] = hi;
        payload[BULK_OFFSET_AT] = lo;
        payload[BULK_SIZE_AT - 1] = count;
        build(Cmd::GetKeyboardValue, &payload)
    }

    fn bulk_write(
        &self,
        sub: Vendor,
        offset: u16,
        count: u8,
        data: &[u8],
        flash_op: FlashOp,
    ) -> Result<(), String> {
        let start = BULK_WRITE_DATA_AT - 1;
        if data.len() > MAX_PAYLOAD - start {
            return Err(format!(
                "bulk_write payload {} exceeds max {}",
                data.len(),
                MAX_PAYLOAD - start
            ));
        }
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = sub as u8;
        let [hi, lo] = offset.to_be_bytes();
        payload[BULK_OFFSET_AT - 1] = hi;
        payload[BULK_OFFSET_AT] = lo;
        payload[BULK_SIZE_AT - 1] = count;
        payload[BULK_FLASH_OP_AT - 1] = flash_op as u8;
        payload[start..start + data.len()].copy_from_slice(data);
        self.send(build(Cmd::SetKeyboardValue, &payload)?)?;
        Ok(())
    }

    pub fn read_actuation_bulk(
        &self,
        offset: usize,
        count: Option<usize>,
    ) -> Result<Vec<f32>, String> {
        let total = count.unwrap_or_else(|| self.total_keys().saturating_sub(offset));
        let mut out = Vec::with_capacity(total);
        while out.len() < total {
            let want = MAX_ACTUATION_READ.min(total - out.len());
            let off = offset
                .checked_add(out.len())
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| "actuation bulk read offset overflow".to_string())?;
            let pkt = self.bulk_request(Vendor::BufferTogTh, off, want as u8)?;
            let reply = self.send(pkt)?;
            let span = want * ACTUATION_ENTRY_V2;
            let data = &reply.raw[BULK_READ_DATA_AT..BULK_READ_DATA_AT + span];
            for i in 0..want {
                out.push(travel_from_bytes(&data[i * 2..i * 2 + 2]));
            }
        }
        Ok(out)
    }

    pub fn read_rapid_trigger_bulk(
        &self,
        offset: usize,
        count: Option<usize>,
    ) -> Result<Vec<RapidTrigger>, String> {
        let total = count.unwrap_or_else(|| self.total_keys().saturating_sub(offset));
        let mut out = Vec::with_capacity(total);
        while out.len() < total {
            let want = MAX_RT_READ.min(total - out.len());
            let base = offset
                .checked_add(out.len())
                .ok_or_else(|| "rapid trigger bulk read offset overflow".to_string())?;
            let off = u16::try_from(base)
                .map_err(|_| "rapid trigger bulk read offset overflow".to_string())?;
            let pkt = self.bulk_request(Vendor::BufferRt, off, want as u8)?;
            let reply = self.send(pkt)?;
            let span = want * RAPID_TRIGGER_ENTRY_V2;
            let data = &reply.raw[BULK_READ_DATA_AT..BULK_READ_DATA_AT + span];
            for i in 0..want {
                let e = &data[i * 5..i * 5 + 5];
                let (row, col) = self.key_rowcol(base + i);
                out.push(RapidTrigger {
                    row: row as u8,
                    col: col as u8,
                    enabled: e[0] != 0,
                    release_mm: travel_from_bytes(&e[1..3]),
                    press_mm: travel_from_bytes(&e[3..5]),
                });
            }
        }
        Ok(out)
    }

    fn flash_ops(
        &self,
        chunk_count: usize,
        offset: usize,
        keys: usize,
    ) -> Result<Vec<FlashOp>, String> {
        if offset != 0 || keys != self.total_keys() {
            return Err(format!(
                "a flash save must cover the whole table ({} keys from 0), not {} from {}: the erase clears all of it",
                self.total_keys(),
                keys,
                offset
            ));
        }
        if chunk_count == 0 {
            return Ok(Vec::new());
        }
        if chunk_count == 1 {
            return Ok(vec![FlashOp::EraseAndWrite]);
        }
        let mut ops = Vec::with_capacity(chunk_count);
        ops.push(FlashOp::Erase);
        ops.resize(chunk_count - 1, FlashOp::Normal);
        ops.push(FlashOp::Write);
        Ok(ops)
    }

    pub fn write_actuation_bulk(
        &self,
        values: &[f32],
        offset: usize,
        persist: bool,
    ) -> Result<usize, String> {
        let end_key = offset
            .checked_add(values.len())
            .ok_or_else(|| "actuation bulk write range overflow".to_string())?;
        if end_key > self.total_keys() {
            return Err(format!(
                "actuation bulk write range {}..{} exceeds {} keys",
                offset,
                end_key,
                self.total_keys()
            ));
        }
        let chunk_count = values.len().div_ceil(MAX_ACTUATION_WRITE);
        let ops = if persist {
            self.flash_ops(chunk_count, offset, values.len())?
        } else {
            vec![FlashOp::Normal; chunk_count]
        };
        let mut packets = 0;
        let mut i = 0;
        for (chunk_idx, op) in ops.into_iter().enumerate() {
            let end = (i + MAX_ACTUATION_WRITE).min(values.len());
            let chunk = &values[i..end];
            let mut data = [0u8; MAX_ACTUATION_WRITE * 2];
            for (j, &v) in chunk.iter().enumerate() {
                let tb = travel_bytes(v);
                data[j * 2] = tb[0];
                data[j * 2 + 1] = tb[1];
            }
            let off = u16::try_from(offset + i)
                .map_err(|_| "actuation bulk write offset overflow".to_string())?;
            self.bulk_write(
                Vendor::BufferTogTh,
                off,
                chunk.len() as u8,
                &data[..chunk.len() * 2],
                op,
            )?;
            if persist
                && !self.flash_settle.is_zero()
                && (chunk_idx == 0 || chunk_idx + 1 == chunk_count)
            {
                std::thread::sleep(self.flash_settle);
            }
            packets += 1;
            i = end;
        }
        Ok(packets)
    }

    pub fn write_rapid_trigger_bulk(
        &self,
        specs: &[RapidTrigger],
        offset: usize,
        persist: bool,
    ) -> Result<usize, String> {
        let end_key = offset
            .checked_add(specs.len())
            .ok_or_else(|| "rapid trigger bulk write range overflow".to_string())?;
        if end_key > self.total_keys() {
            return Err(format!(
                "rapid trigger bulk write range {}..{} exceeds {} keys",
                offset,
                end_key,
                self.total_keys()
            ));
        }
        let chunk_count = specs.len().div_ceil(MAX_RT_WRITE);
        let ops = if persist {
            self.flash_ops(chunk_count, offset, specs.len())?
        } else {
            vec![FlashOp::Normal; chunk_count]
        };
        let mut packets = 0;
        let mut i = 0;
        for (chunk_idx, op) in ops.into_iter().enumerate() {
            let end = (i + MAX_RT_WRITE).min(specs.len());
            let chunk = &specs[i..end];
            let mut data = [0u8; MAX_RT_WRITE * 5];
            for (j, rt) in chunk.iter().enumerate() {
                let rel = travel_bytes(rt.release_mm);
                let prs = travel_bytes(rt.press_mm);
                let b = j * 5;
                data[b] = if rt.enabled { 1 } else { 0 };
                data[b + 1] = rel[0];
                data[b + 2] = rel[1];
                data[b + 3] = prs[0];
                data[b + 4] = prs[1];
            }
            let off = u16::try_from(offset + i)
                .map_err(|_| "rapid trigger bulk write offset overflow".to_string())?;
            self.bulk_write(
                Vendor::BufferRt,
                off,
                chunk.len() as u8,
                &data[..chunk.len() * 5],
                op,
            )?;
            if persist
                && !self.flash_settle.is_zero()
                && (chunk_idx == 0 || chunk_idx + 1 == chunk_count)
            {
                std::thread::sleep(self.flash_settle);
            }
            packets += 1;
            i = end;
        }
        Ok(packets)
    }

    // telemetry

    const TELEMETRY_ENTRY: usize = 2;
    const MAX_TELEMETRY_READ: usize = (REPORT_SIZE - BULK_READ_DATA_AT) / Self::TELEMETRY_ENTRY; // 12

    fn read_u16_bulk(&self, sub: Vendor, count: usize, offset: usize) -> Result<Vec<u16>, String> {
        let mut out = Vec::with_capacity(count);
        while out.len() < count {
            let want = Self::MAX_TELEMETRY_READ.min(count - out.len());
            let off = offset
                .checked_add(out.len())
                .and_then(|v| u16::try_from(v).ok())
                .ok_or_else(|| "telemetry bulk read offset overflow".to_string())?;
            let mut last_err = String::new();
            let mut reply_opt = None;
            for _attempt in 0..3 {
                let pkt = self.bulk_request(sub, off, want as u8)?;
                match self.send(pkt) {
                    Ok(r) => {
                        reply_opt = Some(r);
                        break;
                    }
                    Err(e) => {
                        let is_timeout = e.contains("timed out");
                        last_err = e;
                        if !is_timeout {
                            break;
                        }
                    }
                }
            }
            let reply = reply_opt.ok_or(last_err)?;
            let span = want * Self::TELEMETRY_ENTRY;
            let data = &reply.raw[BULK_READ_DATA_AT..BULK_READ_DATA_AT + span];
            for i in 0..want {
                out.push(u16::from_be_bytes([data[i * 2], data[i * 2 + 1]]));
            }
        }
        Ok(out)
    }

    pub fn read_adc_raw(&self) -> Result<Vec<u16>, String> {
        self.read_u16_bulk(Vendor::RealtimeAdcAxleBuffer, self.total_keys(), 0)
    }

    pub fn read_trip_raw(&self) -> Result<Vec<u16>, String> {
        self.read_u16_bulk(Vendor::RealtimeTripAxleBuffer, self.total_keys(), 0)
    }

    pub fn read_trip_mm(&self, row: u8, col: u8) -> Result<f32, String> {
        let r = self.vendor_get(Vendor::RealtimeTripAxle, &[row, col])?;
        let p = r.payload();
        let raw = u16::from_be_bytes([p[4], p[5]]);
        Ok(((raw as f32 * 0.01) * 100.0).round() / 100.0)
    }

    pub fn read_calibration_status(&self) -> Result<Vec<u8>, String> {
        let total = self.total_keys();
        let mut out = Vec::with_capacity(total);
        let per_packet = REPORT_SIZE - BULK_READ_DATA_AT;
        while out.len() < total {
            let want = per_packet.min(total - out.len());
            let pkt = self.bulk_request(Vendor::Calibration, out.len() as u16, want as u8)?;
            let reply = self.send(pkt)?;
            out.extend_from_slice(&reply.raw[BULK_READ_DATA_AT..BULK_READ_DATA_AT + want]);
        }
        out.truncate(total);
        Ok(out)
    }

    pub fn calibration_mask(&self) -> Option<Vec<bool>> {
        self.read_calibration_status()
            .ok()
            .map(|v| v.into_iter().map(|b| b != 0).collect())
    }

    pub fn keymap_mask(&self, keymap: Option<&[u8]>) -> Option<Vec<bool>> {
        let owned;
        let km = match keymap {
            Some(buf) => buf,
            None => {
                owned = self.read_keymap().ok()?;
                &owned
            }
        };
        let total = self.total_keys();
        let mut out = vec![false; total];
        for layer in 0..self.spec.layers {
            let base = layer * total * KEYCODE_SIZE;
            for (i, slot) in out.iter_mut().enumerate() {
                let off = base + i * KEYCODE_SIZE;
                if off + 1 < km.len() && u16::from_be_bytes([km[off], km[off + 1]]) > 1 {
                    *slot = true;
                }
            }
        }
        Some(out)
    }

    pub fn populated_known(&self) -> bool {
        self.populated_known
    }

    pub fn invalidate_populated_cache(&mut self) {
        self.populated_cache = None;
        self.populated_known = false;
    }

    pub fn populated_mask(&mut self) -> Vec<bool> {
        self.populated_mask_with(None)
    }

    pub fn populated_mask_with(&mut self, keymap: Option<&[u8]>) -> Vec<bool> {
        if let Some(ref mask) = self.populated_cache {
            return mask.clone();
        }
        let total = self.total_keys();
        let cal = self.calibration_mask();
        let km = self.keymap_mask(keymap);
        let mut merged = vec![false; total];
        if let Some(ref c) = cal {
            for (dst, &src) in merged.iter_mut().zip(c.iter()) {
                *dst |= src;
            }
        }
        if let Some(ref k) = km {
            for (dst, &src) in merged.iter_mut().zip(k.iter()) {
                *dst |= src;
            }
        }
        // Some firmware answers with all zeros for calibration, or only calibrates
        // pressed keys. Merging calibration + keymap handles partial calibration;
        // if neither yields any populated slot, fall back to the board layout table.
        let (mask, known) = if merged.iter().any(|&b| b) {
            (merged, true)
        } else {
            (
                crate::ui::keyboard::layout_mask(self.spec.rows, self.spec.cols),
                false,
            )
        };
        self.populated_cache = Some(mask.clone());
        self.populated_known = known;
        mask
    }

    // DKS

    pub fn read_dks(&self, index: u8) -> Result<Dks, String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = Vendor::Dks as u8;
        payload[4] = SubField::Get as u8;
        payload[5] = index;
        let reply = self.send(build(Cmd::GetKeyboardValue, &payload)?)?;
        let body = &reply.raw[7..7 + DKS_ACTION_COUNT * DKS_ACTION_SIZE];
        Ok(Dks::from_bytes(index, body))
    }

    pub fn write_dks(&self, dks: &Dks) -> Result<(), String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = Vendor::Dks as u8;
        payload[4] = SubField::Set as u8;
        payload[5] = dks.index;
        let body = dks.to_bytes();
        payload[6..6 + body.len()].copy_from_slice(&body);
        self.send(build(Cmd::SetKeyboardValue, &payload)?)?;
        Ok(())
    }

    // Tap dance (MT)

    pub fn read_tap_dance(&self, index: u8) -> Result<TapDance, String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = Vendor::ENTRY_OP;
        payload[1] = Vendor::TapDanceGet as u8;
        payload[2] = index;
        let r = self.send(build(Cmd::VialPrefix, &payload)?)?;
        let raw = &r.raw;
        Ok(TapDance {
            index: raw[3],
            tap: u16::from_be_bytes([raw[4], raw[5]]),
            hold: u16::from_be_bytes([raw[6], raw[7]]),
            timer_ms: u16::from_be_bytes([raw[8], raw[9]]),
        })
    }

    pub fn write_tap_dance(&self, td: &TapDance) -> Result<(), String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = Vendor::ENTRY_OP;
        payload[1] = Vendor::TapDanceSet as u8;
        payload[2] = td.index;
        let [t_hi, t_lo] = td.tap.to_be_bytes();
        let [h_hi, h_lo] = td.hold.to_be_bytes();
        let [tm_hi, tm_lo] = td.timer_ms.to_be_bytes();
        payload[3] = t_hi;
        payload[4] = t_lo;
        payload[5] = h_hi;
        payload[6] = h_lo;
        payload[7] = tm_hi;
        payload[8] = tm_lo;
        self.send(build(Cmd::VialPrefix, &payload)?)?;
        Ok(())
    }

    // Advanced keys (RS / SOCD / OKS)

    pub fn read_advanced_key(&self, index: u8) -> Result<AdvancedKey, String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = Vendor::Rs as u8;
        payload[4] = SubField::Get as u8;
        payload[5] = index;
        payload[6] = index;
        let r = self.send(build(Cmd::GetKeyboardValue, &payload)?)?;
        let raw = &r.raw;
        let mode = AdvancedKeyMode::from_u8(raw[7]).unwrap_or(AdvancedKeyMode::None);
        Ok(AdvancedKey {
            index: raw[6],
            mode: mode.as_str().to_string(),
            id: raw[8],
            rs_apc_lv: u16::from_be_bytes([raw[9], raw[10]]),
            gapc_sw: raw[11],
            rt_sw: raw[12],
            key1_row: raw[13],
            key1_col: raw[14],
            key2_row: raw[15],
            key2_col: raw[16],
            layer: raw[17],
        })
    }

    pub fn write_advanced_key(&self, key: &AdvancedKey) -> Result<(), String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = CUSTOM_CHANNEL;
        payload[1] = Vendor::Rs as u8;
        payload[4] = SubField::Set as u8;
        payload[5] = key.index;
        payload[6] = key.mode_enum() as u8;
        payload[7] = if key.id >= 0x1A {
            key.id - 0x1A
        } else {
            key.id
        };
        let [ap_hi, ap_lo] = key.rs_apc_lv.to_be_bytes();
        payload[8] = ap_hi;
        payload[9] = ap_lo;
        payload[10] = key.gapc_sw;
        payload[11] = key.rt_sw;
        payload[12] = key.key1_row;
        payload[13] = key.key1_col;
        payload[14] = key.key2_row;
        payload[15] = key.key2_col;
        payload[16] = key.layer;
        self.send(build(Cmd::SetKeyboardValue, &payload)?)?;
        Ok(())
    }

    // Per-key RGB

    const MAX_RGB_PER_PACKET: usize = (REPORT_SIZE - 5) / 3;

    pub fn read_key_colors(&self, row: u8, col: u8, count: usize) -> Result<Vec<[u8; 3]>, String> {
        self.check_key_coords(row, col)?;
        let n = count.min(Self::MAX_RGB_PER_PACKET);
        let r = self.send(build(
            Cmd::CustomGetValue,
            &[Vendor::GetCustomLamplight as u8, row, col, n as u8],
        )?)?;
        let gain = get_led_gain();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let base = 5 + i * 3;
            let (red, green, blue) = decode_rgb_with_gain(&r.raw[base..base + 3], gain);
            out.push([red, green, blue]);
        }
        Ok(out)
    }

    pub fn write_key_colors(&self, row: u8, col: u8, colors: &[[u8; 3]]) -> Result<(), String> {
        self.check_key_coords(row, col)?;
        if colors.len() > Self::MAX_RGB_PER_PACKET {
            return Err(format!(
                "at most {} colors per packet, got {}",
                Self::MAX_RGB_PER_PACKET,
                colors.len()
            ));
        }
        let gain = get_led_gain();
        let mut body = [0u8; 4 + Self::MAX_RGB_PER_PACKET * 3];
        body[0] = Vendor::SetCustomLamplight as u8;
        body[1] = row;
        body[2] = col;
        body[3] = colors.len() as u8;
        for (i, &[r, g, b]) in colors.iter().enumerate() {
            let enc = encode_rgb_with_gain(r, g, b, gain);
            let off = 4 + i * 3;
            body[off..off + 3].copy_from_slice(&enc);
        }
        self.send(build(Cmd::CustomSetValue, &body[..4 + colors.len() * 3])?)?;
        Ok(())
    }

    pub fn read_all_key_colors(&self) -> Result<Vec<[u8; 3]>, String> {
        let total = self.total_keys();
        let mut out = Vec::with_capacity(total);
        while out.len() < total {
            let idx = out.len();
            let want = Self::MAX_RGB_PER_PACKET.min(total - idx);
            let (row, col) = self.key_rowcol(idx);
            out.extend(self.read_key_colors(row as u8, col as u8, want)?);
        }
        out.truncate(total);
        Ok(out)
    }

    pub fn write_all_key_colors(&self, colors: &[[u8; 3]]) -> Result<usize, String> {
        let limit = colors.len().min(self.total_keys());
        let mut packets = 0;
        let mut i = 0;
        while i < limit {
            let end = (i + Self::MAX_RGB_PER_PACKET).min(limit);
            let (row, col) = self.key_rowcol(i);
            self.write_key_colors(row as u8, col as u8, &colors[i..end])?;
            packets += 1;
            i = end;
        }
        Ok(packets)
    }

    pub fn save_lighting(&self) -> Result<(), String> {
        self.vendor_set(Vendor::SaveLamplight, &[])?;
        Ok(())
    }

    // Global lighting

    pub fn read_light_info(&self) -> Result<LightInfo, String> {
        let r = self.send(build(Cmd::CustomGetValue, &[Vendor::LightInfo as u8])?)?;
        let (red, green, blue) = decode_rgb(&r.raw[5..8]);
        Ok(LightInfo {
            effect: r.raw[2],
            speed: r.raw[4],
            r: red,
            g: green,
            b: blue,
            brightness: r.raw[8],
        })
    }

    pub fn write_light_info(&self, info: &LightInfo) -> Result<(), String> {
        let mut payload = [0u8; MAX_PAYLOAD];
        payload[0] = Vendor::LightInfo as u8;
        payload[1] = info.effect;
        payload[3] = info.speed;
        let enc = encode_rgb(info.r, info.g, info.b);
        payload[4..7].copy_from_slice(&enc);
        payload[7] = info.brightness.min(BRIGHTNESS_MAX);
        self.send(build(Cmd::CustomSetValue, &payload)?)?;
        Ok(())
    }

    // Vendor scalars

    fn scalar_get(&self, sub: Vendor) -> Result<Vec<u8>, String> {
        Ok(self.vendor_get(sub, &[])?.payload()[2..].to_vec())
    }

    fn scalar_set(&self, sub: Vendor, values: &[u8]) -> Result<(), String> {
        self.vendor_set(sub, values)?;
        Ok(())
    }

    pub fn read_dead_band(&self) -> Result<DeadBand, String> {
        let d = self.scalar_get(Vendor::DeadBand)?;
        Ok(DeadBand {
            top_mm: (u16::from_be_bytes([d[0], d[1]]) as f32 * 0.01 * 100.0).round() / 100.0,
            bottom_mm: (u16::from_be_bytes([d[2], d[3]]) as f32 * 0.01 * 100.0).round() / 100.0,
        })
    }

    pub fn write_dead_band(&self, band: &DeadBand) -> Result<(), String> {
        let top = ((band.top_mm * 100.0).round().clamp(0.0, 65535.0) as u16).to_be_bytes();
        let bot = ((band.bottom_mm * 100.0).round().clamp(0.0, 65535.0) as u16).to_be_bytes();
        self.scalar_set(Vendor::DeadBand, &[top[0], top[1], bot[0], bot[1]])
    }

    pub fn read_feature(&self) -> Result<KeyboardFeature, String> {
        let d = self.scalar_get(Vendor::Feature)?;
        Ok(KeyboardFeature {
            rgb_area: d[0],
            wasd_switch: d[1],
            mac_switch: d[2],
            win_lock: d[3],
            nkro_switch: d[4],
        })
    }

    pub fn write_feature(&self, f: &KeyboardFeature) -> Result<(), String> {
        self.scalar_set(
            Vendor::Feature,
            &[
                f.rgb_area,
                f.wasd_switch,
                f.mac_switch,
                f.win_lock,
                f.nkro_switch,
            ],
        )
    }

    pub fn read_game_mode(&self) -> Result<u8, String> {
        Ok(self.scalar_get(Vendor::GameMode)?[0])
    }

    pub fn write_game_mode(&self, mode: u8) -> Result<(), String> {
        self.scalar_set(Vendor::GameMode, &[mode])
    }

    pub fn read_bottom_optimize(&self) -> Result<u8, String> {
        Ok(self.scalar_get(Vendor::BottomOptimizeSwitch)?[0])
    }

    pub fn write_bottom_optimize(&self, opt: u8) -> Result<(), String> {
        self.scalar_set(Vendor::BottomOptimizeSwitch, &[opt])
    }

    pub fn read_box_light(&self) -> Result<BoxLight, String> {
        let d = self.scalar_get(Vendor::BoxLight)?;
        Ok(BoxLight {
            mode: d[0],
            colorful: d[1],
            brightness: d[2],
            speed: d[3],
        })
    }

    pub fn write_box_light(&self, box_light: &BoxLight) -> Result<(), String> {
        self.scalar_set(
            Vendor::BoxLight,
            &[
                box_light.mode,
                box_light.colorful,
                box_light.brightness,
                box_light.speed,
            ],
        )
    }

    #[allow(dead_code)]
    pub fn read_layer_setting(&self) -> Result<u8, String> {
        Ok(self.scalar_get(Vendor::Layer)?[0])
    }

    // Macros

    pub fn read_macro_steps(&self) -> Result<Vec<Vec<MacroStep>>, String> {
        let count = self.macro_count()? as usize;
        let buffer = self.read_macros()?;
        Ok(split_macro_buffer(&buffer, count)
            .into_iter()
            .map(|m| decode_macro(&m))
            .collect())
    }

    pub fn write_macro_steps(
        &self,
        macros: &[Vec<MacroStep>],
        preserve_tail: bool,
    ) -> Result<(), String> {
        let size = self.macro_buffer_size()? as usize;
        let mut body = Vec::new();
        for steps in macros {
            body.extend_from_slice(&encode_macro(steps)?);
            body.push(0x00);
        }
        if body.len() > size {
            return Err(format!(
                "macros need {} bytes, buffer is {}",
                body.len(),
                size
            ));
        }

        let mut tail = vec![0u8; size - body.len()];
        if preserve_tail {
            let current = self.read_macros()?;
            let mut pos = 0usize;
            let mut seen = 0usize;
            while seen < macros.len() && pos < current.len() {
                if let Some(rel) = current[pos..].iter().position(|&b| b == 0x00) {
                    pos += rel + 1;
                    seen += 1;
                } else {
                    pos = current.len();
                    break;
                }
            }
            let keep = &current[pos..];
            if keep.len() > tail.len() {
                return Err(format!(
                    "macros exceed buffer when preserving tail slots ({} bytes needed, {} available)",
                    body.len() + keep.len(),
                    size
                ));
            }
            tail[..keep.len()].copy_from_slice(keep);
        }

        body.extend_from_slice(&tail);
        self.write_buffer(Cmd::DynamicKeymapMacroSetBuffer, &body, 0)
    }

    pub fn write_macro_slot(&self, index: usize, steps: Vec<MacroStep>) -> Result<(), String> {
        let mut macros = self.read_macro_steps()?;
        if index >= macros.len() {
            return Err(format!(
                "macro index {} out of range 0..{}",
                index,
                macros.len().saturating_sub(1)
            ));
        }
        macros[index] = steps;
        // `macros` already holds every slot returned by `read_macro_steps()`, so no tail needs preserving.
        self.write_macro_steps(&macros, false)
    }

    pub fn commit_to_flash(&self) -> Result<usize, String> {
        let actuation = self.read_actuation_bulk(0, None)?;
        let triggers = self.read_rapid_trigger_bulk(0, None)?;
        let p1 = self.write_actuation_bulk(&actuation, 0, true)?;
        let p2 = self.write_rapid_trigger_bulk(&triggers, 0, true)?;
        Ok(p1 + p2)
    }

    pub fn iter_probe_reads(&self) -> Vec<(&'static str, Result<Vec<u8>, String>)> {
        let safe = [
            Vendor::DeadBand,
            Vendor::Feature,
            Vendor::GameMode,
            Vendor::BottomOptimizeSwitch,
            Vendor::LightInfo,
            Vendor::Layer,
            Vendor::Rs,
            Vendor::BoxLight,
            Vendor::MixAxle,
        ];
        safe.into_iter()
            .map(|sub| {
                (
                    sub.name(),
                    self.vendor_get(sub, &[]).map(|r| r.payload().to_vec()),
                )
            })
            .collect()
    }
}
