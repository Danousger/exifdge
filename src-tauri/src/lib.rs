use std::fs;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════
//  Types
// ═══════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifEntry {
    pub tag: String,
    pub value: String,
}

// ═══════════════════════════════════════════
//  EXIF Tag Definitions
// ═══════════════════════════════════════════

#[derive(Clone, Copy, PartialEq)]
enum Ifd { Ifd0, Exif, Gps }

struct TagInfo { id: u16, ifd: Ifd }

fn get_tag_info(name: &str) -> Option<TagInfo> {
    match name {
        "Make"                    => Some(TagInfo { id: 0x010F, ifd: Ifd::Ifd0 }),
        "Model"                   => Some(TagInfo { id: 0x0110, ifd: Ifd::Ifd0 }),
        "Software"                => Some(TagInfo { id: 0x0131, ifd: Ifd::Ifd0 }),
        "ImageDescription"        => Some(TagInfo { id: 0x010E, ifd: Ifd::Ifd0 }),
        "Description"             => Some(TagInfo { id: 0x010E, ifd: Ifd::Ifd0 }),
        "DocumentName"            => Some(TagInfo { id: 0x010D, ifd: Ifd::Ifd0 }),
        "ReelName"                => Some(TagInfo { id: 0x010D, ifd: Ifd::Ifd0 }),
        "Artist"                  => Some(TagInfo { id: 0x013B, ifd: Ifd::Ifd0 }),
        "DateTimeOriginal"        => Some(TagInfo { id: 0x9003, ifd: Ifd::Exif }),
        "ExposureTime"            => Some(TagInfo { id: 0x829A, ifd: Ifd::Exif }),
        "FNumber"                 => Some(TagInfo { id: 0x829D, ifd: Ifd::Exif }),
        "ISO"                     => Some(TagInfo { id: 0x8827, ifd: Ifd::Exif }),
        "ISOSpeed"                => Some(TagInfo { id: 0x8827, ifd: Ifd::Exif }),
        "FocalLength"             => Some(TagInfo { id: 0x920A, ifd: Ifd::Exif }),
        "FocalLengthIn35mmFormat" => Some(TagInfo { id: 0xA405, ifd: Ifd::Exif }),
        "LensMake"                => Some(TagInfo { id: 0xA433, ifd: Ifd::Exif }),
        "LensModel"               => Some(TagInfo { id: 0xA434, ifd: Ifd::Exif }),
        "MaxApertureValue"        => Some(TagInfo { id: 0x9205, ifd: Ifd::Exif }),
        "FileSource"              => Some(TagInfo { id: 0xA300, ifd: Ifd::Exif }),
        "ImageUniqueID"           => Some(TagInfo { id: 0xA420, ifd: Ifd::Exif }),
        "SensitivityType"         => Some(TagInfo { id: 0x8830, ifd: Ifd::Exif }),
        "SpectralSensitivity"     => Some(TagInfo { id: 0x8824, ifd: Ifd::Exif }),
        "UserComment"             => Some(TagInfo { id: 0x9286, ifd: Ifd::Exif }),
        "Notes"                   => Some(TagInfo { id: 0x9286, ifd: Ifd::Exif }),
        "GPSLatitudeRef"          => Some(TagInfo { id: 0x0001, ifd: Ifd::Gps }),
        "GPSLatitude"             => Some(TagInfo { id: 0x0002, ifd: Ifd::Gps }),
        "GPSLongitudeRef"         => Some(TagInfo { id: 0x0003, ifd: Ifd::Gps }),
        "GPSLongitude"            => Some(TagInfo { id: 0x0004, ifd: Ifd::Gps }),
        _ => None,
    }
}

fn tag_id_to_name(id: u16) -> &'static str {
    match id {
        0x010F => "Make",           0x0110 => "Model",
        0x0131 => "Software",       0x010E => "ImageDescription",
        0x010D => "DocumentName",   0x013B => "Artist",
        0x0100 => "ImageWidth",     0x0101 => "ImageLength",
        0x0112 => "Orientation",
        0x9003 => "DateTimeOriginal", 0x829A => "ExposureTime",
        0x829D => "FNumber",        0x8827 => "ISO",
        0x920A => "FocalLength",    0xA405 => "FocalLengthIn35mmFormat",
        0xA433 => "LensMake",       0xA434 => "LensModel",
        0x9205 => "MaxApertureValue", 0xA300 => "FileSource",
        0xA420 => "ImageUniqueID",  0x8830 => "SensitivityType",
        0x9286 => "UserComment",    0x8824 => "SpectralSensitivity",
        0x0001 => "GPSLatitudeRef", 0x0002 => "GPSLatitude",
        0x0003 => "GPSLongitudeRef", 0x0004 => "GPSLongitude",
        _ => "",
    }
}

// ═══════════════════════════════════════════
//  Byte helpers
// ═══════════════════════════════════════════

fn rd_u16(data: &[u8], le: bool) -> u16 {
    if le { u16::from_le_bytes(data[..2].try_into().unwrap()) }
    else  { u16::from_be_bytes(data[..2].try_into().unwrap()) }
}

fn rd_u32(data: &[u8], le: bool) -> u32 {
    if le { u32::from_le_bytes(data[..4].try_into().unwrap()) }
    else  { u32::from_be_bytes(data[..4].try_into().unwrap()) }
}

fn wr_u16(v: u16, le: bool) -> [u8; 2] {
    if le { v.to_le_bytes() } else { v.to_be_bytes() }
}

fn wr_u32(v: u32, le: bool) -> [u8; 4] {
    if le { v.to_le_bytes() } else { v.to_be_bytes() }
}

// ═══════════════════════════════════════════
//  Float → Rational
// ═══════════════════════════════════════════

fn to_rational(v: f64) -> (u32, u32) {
    if v == 0.0 { return (0, 1); }
    if (v - v.round()).abs() < 1e-9 { return (v.round() as u32, 1); }
    let mut best_n = 1u32;
    let mut best_d = 1u32;
    let mut best_e = f64::MAX;
    for d in 1..10001u32 {
        let n = (v * d as f64).round() as u32;
        let e = (n as f64 / d as f64 - v).abs();
        if e < best_e { best_e = e; best_n = n; best_d = d; if e < 1e-8 { break; } }
    }
    (best_n, best_d)
}

// ═══════════════════════════════════════════
//  GPS DMS string parsing
//  "24deg 5' 25.54\" N" → ((24, 5, 25.54), "N")
// ═══════════════════════════════════════════

fn parse_gps_dms(s: &str) -> Option<((f64, f64, f64), String)> {
    let s = s.trim();
    let lower = s.to_lowercase();

    let direction = if lower.contains('n') || lower.contains("north") { "N".to_string() }
               else if lower.contains('s') || lower.contains("south") { "S".to_string() }
               else if lower.contains('e') || lower.contains("east") { "E".to_string() }
               else if lower.contains('w') || lower.contains("west") { "W".to_string() }
               else { String::new() };

    // Extract numeric parts
    let mut nums: Vec<f64> = Vec::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() && nums.len() < 3 {
        while i < chars.len() && !chars[i].is_ascii_digit() && chars[i] != '.' { i += 1; }
        if i >= chars.len() { break; }
        let start = i;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') { i += 1; }
        if i > start {
            let num_str: String = chars[start..i].iter().collect();
            if let Ok(v) = num_str.parse::<f64>() { nums.push(v); }
        }
    }

    if nums.len() >= 3 {
        Some(((nums[0], nums[1], nums[2]), direction))
    } else {
        None
    }
}

// ═══════════════════════════════════════════
//  Encode EXIF value → (TIFF type, bytes)
// ═══════════════════════════════════════════

fn encode_value(tag_id: u16, value_str: &str) -> (u16, Vec<u8>) {
    match tag_id {
        // ── GPS coordinates: 3 × RATIONAL = 24 bytes ──
        0x0002 | 0x0004 => {
            if let Some(((deg, min, sec), _)) = parse_gps_dms(value_str) {
                let mut b = Vec::with_capacity(24);
                let (nd, dd) = to_rational(deg);
                let (nm, dm) = to_rational(min);
                let (ns, ds) = to_rational(sec);
                b.extend_from_slice(&nd.to_le_bytes());
                b.extend_from_slice(&dd.to_le_bytes());
                b.extend_from_slice(&nm.to_le_bytes());
                b.extend_from_slice(&dm.to_le_bytes());
                b.extend_from_slice(&ns.to_le_bytes());
                b.extend_from_slice(&ds.to_le_bytes());
                (5, b) // RATIONAL, count=3
            } else {
                // Fallback: three 0/1 rationals
                (5, vec![0u8; 24])
            }
        }
        // ── GPS ref: just the letter ──
        0x0001 | 0x0003 => {
            // Value is like "North" or "N" → extract first letter
            let letter = if value_str.trim().to_lowercase().starts_with('n') { "N" }
                    else if value_str.trim().to_lowercase().starts_with('s') { "S" }
                    else if value_str.trim().to_lowercase().starts_with('e') { "E" }
                    else if value_str.trim().to_lowercase().starts_with('w') { "W" }
                    else { value_str.trim() };
            let mut b = letter.as_bytes().to_vec();
            b.push(0); // null terminator
            (2, b) // ASCII
        }
        // ── RATIONAL ──
        0x829A | 0x829D | 0x920A | 0x9205 => {
            let v: f64 = value_str.trim().parse().unwrap_or(0.0);
            let (n, d) = to_rational(v);
            let mut b = Vec::with_capacity(8);
            b.extend_from_slice(&n.to_le_bytes());
            b.extend_from_slice(&d.to_le_bytes());
            (5, b)
        }
        // ── SHORT ──
        0x8827 | 0x8830 | 0xA405 => {
            let v: u16 = value_str.trim().parse().unwrap_or(0);
            (3, v.to_le_bytes().to_vec())
        }
        // ── UNDEFINED: FileSource (1 byte) ──
        0xA300 => {
            let v: u8 = value_str.trim().parse().unwrap_or(0);
            (7, vec![v])
        }
        // ── UNDEFINED: UserComment (with encoding prefix) ──
        0x9286 => {
            let mut b = vec![0x41, 0x53, 0x43, 0x49, 0x49, 0x00, 0x00, 0x00];
            b.extend_from_slice(value_str.as_bytes());
            (7, b)
        }
        // ── ASCII (default) ──
        _ => {
            let mut b = value_str.as_bytes().to_vec();
            b.push(0);
            (2, b)
        }
    }
}

// ═══════════════════════════════════════════
//  TIFF IFD structures
// ═══════════════════════════════════════════

fn tiff_type_size(ftype: u16) -> u32 {
    match ftype { 1|2|6|7 => 1, 3|8 => 2, 4|9|11 => 4, 5|10|12 => 8, _ => 1 }
}

fn value_bytes(ftype: u16, count: u32) -> u32 { count * tiff_type_size(ftype) }

#[derive(Clone, Debug)]
struct IfdEntry {
    tag: u16,
    ftype: u16,
    count: u32,
    data: Vec<u8>,
}

// ═══════════════════════════════════════════
//  Read an IFD from TIFF binary
// ═══════════════════════════════════════════

fn read_ifd(data: &[u8], offset: usize, le: bool) -> Result<Vec<IfdEntry>, String> {
    if offset + 2 > data.len() { return Err("IFD offset out of range".into()); }
    let count = rd_u16(&data[offset..offset+2], le) as usize;
    let mut entries = Vec::with_capacity(count);

    for i in 0..count {
        let pos = offset + 2 + i * 12;
        if pos + 12 > data.len() { break; }
        let tag   = rd_u16(&data[pos..pos+2], le);
        let ftype = rd_u16(&data[pos+2..pos+4], le);
        let cnt   = rd_u32(&data[pos+4..pos+8], le);
        let raw   = rd_u32(&data[pos+8..pos+12], le);

        let size = value_bytes(ftype, cnt);
        let entry_data = if size > 4 {
            let off = raw as usize;
            if off + size as usize <= data.len() {
                data[off..off + size as usize].to_vec()
            } else {
                vec![0u8; size as usize]
            }
        } else {
            wr_u32(raw, le)[..size as usize].to_vec()
        };
        entries.push(IfdEntry { tag, ftype, count: cnt, data: entry_data });
    }
    Ok(entries)
}

// ═══════════════════════════════════════════
//  Build an IFD block (returns ifd_bytes, extra_bytes)
//  `base` = absolute file position where this IFD starts
// ═══════════════════════════════════════════

fn build_ifd(entries: &[IfdEntry], le: bool, base: usize) -> (Vec<u8>, Vec<u8>) {
    let count = entries.len();
    let ifd_header_size = 2 + count * 12 + 4; // count(u16) + entries + next_ifd(u32)
    let extra_data_start = base + ifd_header_size;

    let mut ifd = Vec::with_capacity(ifd_header_size);
    ifd.extend_from_slice(&wr_u16(count as u16, le));

    let mut extra = Vec::new();
    let mut extra_cursor = extra_data_start;

    for entry in entries {
        ifd.extend_from_slice(&wr_u16(entry.tag, le));
        ifd.extend_from_slice(&wr_u16(entry.ftype, le));
        ifd.extend_from_slice(&wr_u32(entry.count, le));

        let size = value_bytes(entry.ftype, entry.count) as usize;
        if size <= 4 {
            let mut padded = [0u8; 4];
            let copy_len = entry.data.len().min(4);
            padded[..copy_len].copy_from_slice(&entry.data[..copy_len]);
            ifd.extend_from_slice(&padded);
        } else {
            ifd.extend_from_slice(&wr_u32(extra_cursor as u32, le));
            extra.extend_from_slice(&entry.data);
            // word-align
            if entry.data.len() % 2 != 0 { extra.push(0); }
            extra_cursor += (entry.data.len() + 1) / 2 * 2;
        }
    }

    ifd.extend_from_slice(&wr_u32(0, le)); // next IFD = 0 (end)
    (ifd, extra)
}

// ═══════════════════════════════════════════
//  Write EXIF to TIFF (main logic)
// ═══════════════════════════════════════════

fn write_exif_to_tiff_impl(
    input: &str, output: &str, entries: &[ExifEntry],
) -> Result<(), String> {
    // 1. Read original file
    let data = fs::read(input).map_err(|e| format!("读取文件失败: {}", e))?;
    if data.len() < 8 { return Err("TIFF 文件太小".into()); }

    let le = data[0] == 0x49; // II
    let magic = rd_u16(&data[2..4], le);
    if magic != 0x002A { return Err("不是有效的 TIFF 文件".into()); }

    let ifd0_off = rd_u32(&data[4..8], le) as usize;
    let existing = read_ifd(&data, ifd0_off, le)?;

    // 2. Classify user entries by IFD
    let mut ifd0_new: Vec<&ExifEntry> = Vec::new();
    let mut exif_new: Vec<&ExifEntry> = Vec::new();
    let mut gps_new: Vec<&ExifEntry> = Vec::new();

    for e in entries {
        if let Some(info) = get_tag_info(&e.tag) {
            match info.ifd {
                Ifd::Ifd0 => ifd0_new.push(e),
                Ifd::Exif => exif_new.push(e),
                Ifd::Gps  => gps_new.push(e),
            }
        }
    }

    let has_exif = !exif_new.is_empty();
    let has_gps  = !gps_new.is_empty();

    // Helper: encode ExifEntry → IfdEntry
    let enc = |e: &&ExifEntry| {
        let info = get_tag_info(&e.tag).unwrap();
        let (ftype, data) = encode_value(info.id, &e.value);
        let cnt = match ftype {
            2 => data.len() as u32,       // ASCII: count = bytes incl null
            5 => (data.len() / 8) as u32, // RATIONAL: pairs
            3 => (data.len() / 2) as u32, // SHORT: 2-byte units
            _ => data.len() as u32,
        };
        IfdEntry { tag: info.id, ftype, count: cnt, data }
    };

    let ifd0_enc: Vec<IfdEntry> = ifd0_new.iter().map(enc).collect();
    let exif_enc: Vec<IfdEntry> = exif_new.iter().map(enc).collect();
    let gps_enc: Vec<IfdEntry>  = gps_new.iter().map(enc).collect();

    // 3. Calculate positions
    // Structure appended:
    //   [ExifIFD] [ExifIFD_extra] [GPSIFD] [GPSIFD_extra] [newIFD0] [newIFD0_extra]
    let file_len = data.len();
    let exif_base = file_len;
    let (exif_ifd, exif_extra) = build_ifd(&exif_enc, le, exif_base);

    let gps_base = file_len + exif_ifd.len() + exif_extra.len();
    let (gps_ifd, gps_extra) = if has_gps {
        build_ifd(&gps_enc, le, gps_base)
    } else {
        (Vec::new(), Vec::new())
    };

    let new_ifd0_base = file_len + exif_ifd.len() + exif_extra.len()
                                 + gps_ifd.len() + gps_extra.len();

    // 4. Build new IFD0: preserve ALL existing entries + merge user changes
    let mut merged = existing.clone();

    // Update/add user IFD0 entries
    for e in &ifd0_enc {
        if let Some(pos) = merged.iter().position(|x| x.tag == e.tag) {
            merged[pos] = e.clone();
        } else {
            merged.push(e.clone());
        }
    }

    // Add/update ExifIFD pointer (tag 0x8769)
    if has_exif {
        let ptr = IfdEntry { tag: 0x8769, ftype: 4, count: 1,
            data: (exif_base as u32).to_le_bytes().to_vec() };
        if let Some(pos) = merged.iter().position(|x| x.tag == 0x8769) {
            merged[pos] = ptr;
        } else {
            merged.push(ptr);
        }
    }

    // Add/update GPSInfo pointer (tag 0x8825)
    if has_gps {
        let ptr = IfdEntry { tag: 0x8825, ftype: 4, count: 1,
            data: (gps_base as u32).to_le_bytes().to_vec() };
        if let Some(pos) = merged.iter().position(|x| x.tag == 0x8825) {
            merged[pos] = ptr;
        } else {
            merged.push(ptr);
        }
    }

    let (new_ifd0, new_ifd0_extra) = build_ifd(&merged, le, new_ifd0_base);

    // 5. Assemble output
    let mut out = Vec::with_capacity(data.len() + exif_ifd.len() + exif_extra.len()
        + gps_ifd.len() + gps_extra.len() + new_ifd0.len() + new_ifd0_extra.len() + 8);
    out.extend_from_slice(&data);
    out.extend_from_slice(&exif_ifd);
    out.extend_from_slice(&exif_extra);
    out.extend_from_slice(&gps_ifd);
    out.extend_from_slice(&gps_extra);
    out.extend_from_slice(&new_ifd0);
    out.extend_from_slice(&new_ifd0_extra);

    // 6. Update header to point to new IFD0
    let hdr_ptr = &mut out[4..8];
    hdr_ptr.copy_from_slice(&wr_u32(new_ifd0_base as u32, le));

    // 7. Write
    fs::write(output, &out).map_err(|e| format!("写入文件失败: {}", e))?;
    Ok(())
}

// ═══════════════════════════════════════════
//  Read EXIF from TIFF (native IFD parsing)
// ═══════════════════════════════════════════

fn format_ifd_value(ftype: u16, count: u32, data: &[u8], le: bool) -> String {
    match ftype {
        2 => {
            // ASCII: remove null terminator
            let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
            String::from_utf8_lossy(&data[..end]).to_string()
        }
        3 => {
            // SHORT (u16)
            if count == 1 && data.len() >= 2 {
                format!("{}", rd_u16(data, le))
            } else {
                let vals: Vec<String> = data.chunks(2)
                    .take(count as usize)
                    .map(|b| format!("{}", rd_u16(b, le)))
                    .collect();
                vals.join(", ")
            }
        }
        4 => {
            // LONG (u32)
            if count == 1 && data.len() >= 4 {
                format!("{}", rd_u32(data, le))
            } else {
                let vals: Vec<String> = data.chunks(4)
                    .take(count as usize)
                    .map(|b| format!("{}", rd_u32(b, le)))
                    .collect();
                vals.join(", ")
            }
        }
        5 => {
            // RATIONAL (numerator u32 / denominator u32)
            let mut vals = Vec::new();
            for chunk in data.chunks(8) {
                if chunk.len() >= 8 {
                    let num = rd_u32(&chunk[0..4], le);
                    let den = rd_u32(&chunk[4..8], le);
                    if den == 0 { vals.push("0".to_string()); }
                    else if den == 1 { vals.push(format!("{}", num)); }
                    else { vals.push(format!("{:.6}", num as f64 / den as f64)); }
                }
            }
            vals.join(", ")
        }
        7 => {
            // UNDEFINED: show as hex if short, otherwise length description
            if data.len() <= 16 {
                data.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ")
            } else {
                format!("<{} bytes>", data.len())
            }
        }
        _ => {
            format!("<type {}>", ftype)
        }
    }
}

fn read_tiff_exif_impl(path: &str) -> Result<Vec<ExifEntry>, String> {
    let data = fs::read(path).map_err(|e| format!("读取文件失败: {}", e))?;
    if data.len() < 8 { return Err("TIFF 文件太小".into()); }

    let le = data[0] == 0x49;
    let magic = rd_u16(&data[2..4], le);
    if magic != 0x002A { return Err("不是有效的 TIFF 文件".into()); }

    let ifd0_off = rd_u32(&data[4..8], le) as usize;
    let ifd0 = read_ifd(&data, ifd0_off, le)?;

    let mut result = Vec::new();

    // 1. Collect tags from IFD0
    for entry in &ifd0 {
        let name = tag_id_to_name(entry.tag);
        if !name.is_empty() && entry.tag != 0x8769 && entry.tag != 0x8825 {
            let value = format_ifd_value(entry.ftype, entry.count, &entry.data, le);
            result.push(ExifEntry { tag: name.to_string(), value });
        }
    }

    // 2. Follow ExifIFD pointer (tag 0x8769)
    if let Some(exif_ptr) = ifd0.iter().find(|e| e.tag == 0x8769) {
        if exif_ptr.data.len() >= 4 {
            let offset = rd_u32(&exif_ptr.data[..4], le) as usize;
            if let Ok(exif_ifd) = read_ifd(&data, offset, le) {
                for entry in &exif_ifd {
                    let name = tag_id_to_name(entry.tag);
                    if !name.is_empty() {
                        let value = format_ifd_value(entry.ftype, entry.count, &entry.data, le);
                        result.push(ExifEntry { tag: name.to_string(), value });
                    }
                }
            }
        }
    }

    // 3. Follow GPSInfo pointer (tag 0x8825)
    if let Some(gps_ptr) = ifd0.iter().find(|e| e.tag == 0x8825) {
        if gps_ptr.data.len() >= 4 {
            let offset = rd_u32(&gps_ptr.data[..4], le) as usize;
            if let Ok(gps_ifd) = read_ifd(&data, offset, le) {
                for entry in &gps_ifd {
                    let name = tag_id_to_name(entry.tag);
                    if !name.is_empty() {
                        let value = format_ifd_value(entry.ftype, entry.count, &entry.data, le);
                        result.push(ExifEntry { tag: name.to_string(), value });
                    }
                }
            }
        }
    }

    Ok(result)
}

// ═══════════════════════════════════════════
//  Preview: TIFF → PNG → base64
// ═══════════════════════════════════════════

fn get_preview_base64_impl(path: &str) -> Result<String, String> {
    let img = image::open(path).map_err(|e| format!("解码图片失败: {}", e))?;
    // Resize to reasonable preview
    let img = img.resize(1200, 900, image::imageops::FilterType::Lanczos3);
    let mut buf = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {}", e))?;
    Ok(BASE64.encode(&buf))
}

// ═══════════════════════════════════════════
//  Tauri Commands
// ═══════════════════════════════════════════

#[tauri::command]
fn read_tiff_exif(path: String) -> Result<Vec<ExifEntry>, String> {
    read_tiff_exif_impl(&path)
}

#[tauri::command]
fn write_tiff_exif(input_path: String, output_path: String, entries: Vec<ExifEntry>) -> Result<(), String> {
    write_exif_to_tiff_impl(&input_path, &output_path, &entries)
}

#[tauri::command]
fn get_preview_base64(path: String) -> Result<String, String> {
    get_preview_base64_impl(&path)
}

#[tauri::command]
fn read_json_file(path: String) -> Result<serde_json::Value, String> {
    let text = fs::read_to_string(&path).map_err(|e| format!("读取 JSON 文件失败: {}", e))?;
    serde_json::from_str(&text).map_err(|e| format!("解析 JSON 失败: {}", e))
}

// ═══════════════════════════════════════════
//  App Entry
// ═══════════════════════════════════════════

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            read_tiff_exif,
            write_tiff_exif,
            get_preview_base64,
            read_json_file,
        ])
        .run(tauri::generate_context!())
        .expect("启动 EXIF Editor 失败");
}
