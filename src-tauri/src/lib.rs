use std::fs;
use serde::{Deserialize, Serialize};

// ═══════════════════════════════════════════ Types ═══════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifEntry { pub tag: String, pub value: String }

// ═══════════════════════════════════════════ Tag map ═══════════════════════

#[derive(Clone, Copy, PartialEq)]
enum Ifd { Ifd0, Exif, Gps }
struct TagInfo { id: u16, ifd: Ifd }

fn get_tag_info(name: &str) -> Option<TagInfo> {
    match name {
        "Make"=>Some(TagInfo{id:0x010F,ifd:Ifd::Ifd0}), "Model"=>Some(TagInfo{id:0x0110,ifd:Ifd::Ifd0}),
        "Software"=>Some(TagInfo{id:0x0131,ifd:Ifd::Ifd0}),
        "ImageDescription"|"Description"=>Some(TagInfo{id:0x010E,ifd:Ifd::Ifd0}),
        "DocumentName"|"ReelName"=>Some(TagInfo{id:0x010D,ifd:Ifd::Ifd0}),
        "Artist"=>Some(TagInfo{id:0x013B,ifd:Ifd::Ifd0}),
        "DateTimeOriginal"=>Some(TagInfo{id:0x9003,ifd:Ifd::Exif}),
        "ExposureTime"=>Some(TagInfo{id:0x829A,ifd:Ifd::Exif}),
        "FNumber"=>Some(TagInfo{id:0x829D,ifd:Ifd::Exif}),
        "ISO"|"ISOSpeed"=>Some(TagInfo{id:0x8827,ifd:Ifd::Exif}),
        "FocalLength"=>Some(TagInfo{id:0x920A,ifd:Ifd::Exif}),
        "FocalLengthIn35mmFormat"=>Some(TagInfo{id:0xA405,ifd:Ifd::Exif}),
        "LensMake"=>Some(TagInfo{id:0xA433,ifd:Ifd::Exif}),
        "LensModel"=>Some(TagInfo{id:0xA434,ifd:Ifd::Exif}),
        "MaxApertureValue"=>Some(TagInfo{id:0x9205,ifd:Ifd::Exif}),
        "FileSource"=>Some(TagInfo{id:0xA300,ifd:Ifd::Exif}),
        "ImageUniqueID"=>Some(TagInfo{id:0xA420,ifd:Ifd::Exif}),
        "SensitivityType"=>Some(TagInfo{id:0x8830,ifd:Ifd::Exif}),
        "SpectralSensitivity"=>Some(TagInfo{id:0x8824,ifd:Ifd::Exif}),
        "UserComment"|"Notes"=>Some(TagInfo{id:0x9286,ifd:Ifd::Exif}),
        "GPSLatitudeRef"=>Some(TagInfo{id:0x0001,ifd:Ifd::Gps}),
        "GPSLatitude"=>Some(TagInfo{id:0x0002,ifd:Ifd::Gps}),
        "GPSLongitudeRef"=>Some(TagInfo{id:0x0003,ifd:Ifd::Gps}),
        "GPSLongitude"=>Some(TagInfo{id:0x0004,ifd:Ifd::Gps}),
        _ => None,
    }
}

fn tag_id_to_name(id: u16) -> &'static str {
    match id {
        0x010F=>"Make",0x0110=>"Model",0x0131=>"Software",0x010E=>"ImageDescription",
        0x010D=>"DocumentName",0x013B=>"Artist",0x0100=>"ImageWidth",0x0101=>"ImageLength",
        0x0112=>"Orientation",0x9003=>"DateTimeOriginal",0x829A=>"ExposureTime",
        0x829D=>"FNumber",0x8827=>"ISO",0x920A=>"FocalLength",0xA405=>"FocalLengthIn35mmFormat",
        0xA433=>"LensMake",0xA434=>"LensModel",0x9205=>"MaxApertureValue",
        0xA300=>"FileSource",0xA420=>"ImageUniqueID",0x8830=>"SensitivityType",
        0x9286=>"UserComment",0x8824=>"SpectralSensitivity",
        0x0001=>"GPSLatitudeRef",0x0002=>"GPSLatitude",0x0003=>"GPSLongitudeRef",0x0004=>"GPSLongitude",
        _=>"",
    }
}

// ═══════════════════════════════════════════ Byte helpers ══════════════════

fn rd_u16(d: &[u8], le: bool) -> u16 { if le {u16::from_le_bytes(d[..2].try_into().unwrap())} else {u16::from_be_bytes(d[..2].try_into().unwrap())} }
fn rd_u32(d: &[u8], le: bool) -> u32 { if le {u32::from_le_bytes(d[..4].try_into().unwrap())} else {u32::from_be_bytes(d[..4].try_into().unwrap())} }
fn wr_u16(v: u16, le: bool) -> [u8;2] { if le {v.to_le_bytes()} else {v.to_be_bytes()} }
fn wr_u32(v: u32, le: bool) -> [u8;4] { if le {v.to_le_bytes()} else {v.to_be_bytes()} }

// ═══════════════════════════════════════════ Float→Rational ════════════════

fn to_rational(v: f64) -> (u32,u32) {
    if v==0.0 {return (0,1)}
    if (v-v.round()).abs()<1e-9 {return (v.round() as u32,1)}
    let(mut bn,mut bd,mut be)=(1u32,1u32,f64::MAX);
    for d in 1..10001u32 {
        let n=(v*d as f64).round() as u32;
        let e=(n as f64/d as f64-v).abs();
        if e<be {be=e;bn=n;bd=d;if e<1e-8 {break}}
    }
    (bn,bd)
}

fn write_rational(num:u32,den:u32,le:bool) -> [u8;8] {
    let mut b=[0u8;8];
    let nb=wr_u32(num,le); let db=wr_u32(den,le);
    b[..4].copy_from_slice(&nb); b[4..].copy_from_slice(&db);
    b
}

// ═══════════════════════════════════════════ GPS parsing ═══════════════════

fn parse_gps_dms(s: &str) -> Option<((f64,f64,f64),String)> {
    let s=s.trim(); let lo=s.to_lowercase();
    let dir = if lo.contains('n')||lo.contains("north") {"N".into()}
         else if lo.contains('s')||lo.contains("south") {"S".into()}
         else if lo.contains('e')||lo.contains("east") {"E".into()}
         else if lo.contains('w')||lo.contains("west") {"W".into()}
         else {String::new()};
    let mut nums=Vec::new(); let chars:Vec<char>=s.chars().collect();
    let mut i=0;
    while i<chars.len()&&nums.len()<3 {
        while i<chars.len()&&!chars[i].is_ascii_digit()&&chars[i]!='.' {i+=1}
        if i>=chars.len() {break}
        let start=i;
        while i<chars.len()&&(chars[i].is_ascii_digit()||chars[i]=='.') {i+=1}
        if i>start {if let Ok(v)=chars[start..i].iter().collect::<String>().parse::<f64>() {nums.push(v)}}
    }
    if nums.len()>=3 {Some(((nums[0],nums[1],nums[2]),dir))} else {None}
}

// ═══════════════════════════════════════════ Encode value (endian-aware) ═══

fn encode_value(tag_id:u16, value_str:&str, le:bool) -> (u16,Vec<u8>) {
    match tag_id {
        0x0002|0x0004 => { // GPS coords: 3×RATIONAL
            if let Some(((deg,min,sec),_))=parse_gps_dms(value_str) {
                let mut b=Vec::with_capacity(24);
                let(nd,dd)=to_rational(deg); let(nm,dm)=to_rational(min); let(ns,ds)=to_rational(sec);
                b.extend_from_slice(&write_rational(nd,dd,le));
                b.extend_from_slice(&write_rational(nm,dm,le));
                b.extend_from_slice(&write_rational(ns,ds,le));
                (5,b)
            } else {(5,vec![0u8;24])}
        }
        0x0001|0x0003 => { // GPS ref
            let letter = if value_str.trim().to_lowercase().starts_with('n') {"N"}
                    else if value_str.trim().to_lowercase().starts_with('s') {"S"}
                    else if value_str.trim().to_lowercase().starts_with('e') {"E"}
                    else if value_str.trim().to_lowercase().starts_with('w') {"W"}
                    else {value_str.trim()};
            let mut b=letter.as_bytes().to_vec(); b.push(0);
            (2,b)
        }
        0x829A|0x829D|0x920A|0x9205 => { // RATIONAL
            let v:f64=value_str.trim().parse().unwrap_or(0.0);
            let(n,d)=to_rational(v);
            (5,write_rational(n,d,le).to_vec())
        }
        0x8827|0x8830|0xA405 => { // SHORT
            let v:u16=value_str.trim().parse().unwrap_or(0);
            (3,wr_u16(v,le).to_vec())
        }
        0xA300 => { let v:u8=value_str.trim().parse().unwrap_or(0); (7,vec![v]) }
        0x9286 => { // UserComment
            let mut b=vec![0x41,0x53,0x43,0x49,0x49,0x00,0x00,0x00];
            b.extend_from_slice(value_str.as_bytes()); (7,b)
        }
        _ => { let mut b=value_str.as_bytes().to_vec(); b.push(0); (2,b) } // ASCII
    }
}

// ═══════════════════════════════════════════ IFD structures ═══════════════

fn tiff_type_size(ft:u16)->u32 { match ft {1|2|6|7=>1,3|8=>2,4|9|11=>4,5|10|12=>8,_=>1} }
fn value_bytes(ft:u16,cnt:u32)->u32 { cnt*tiff_type_size(ft) }

#[derive(Clone,Debug)]
struct IfdEntry { tag:u16, ftype:u16, count:u32, data:Vec<u8> }

fn read_ifd(data:&[u8], offset:usize, le:bool) -> Result<Vec<IfdEntry>,String> {
    if offset+2>data.len() {return Err("IFD offset out of range".into())}
    let count=rd_u16(&data[offset..offset+2],le) as usize;
    let mut entries=Vec::with_capacity(count);
    for i in 0..count {
        let pos=offset+2+i*12;
        if pos+12>data.len() {break}
        let tag=rd_u16(&data[pos..pos+2],le);
        let ft=rd_u16(&data[pos+2..pos+4],le);
        let cnt=rd_u32(&data[pos+4..pos+8],le);
        let raw=rd_u32(&data[pos+8..pos+12],le);
        let sz=value_bytes(ft,cnt);
        let d=if sz>4 {
            let off=raw as usize;
            if off+sz as usize<=data.len() {data[off..off+sz as usize].to_vec()} else {vec![0u8;sz as usize]}
        } else {wr_u32(raw,le)[..sz as usize].to_vec()};
        entries.push(IfdEntry{tag,ftype:ft,count:cnt,data:d});
    }
    Ok(entries)
}

fn build_ifd(entries:&[IfdEntry], le:bool, base:usize) -> (Vec<u8>,Vec<u8>) {
    let count=entries.len();
    let hdr_sz=2+count*12+4;
    let extra_start=base+hdr_sz;
    let mut ifd=Vec::with_capacity(hdr_sz);
    ifd.extend_from_slice(&wr_u16(count as u16,le));
    let mut extra=Vec::new();
    let mut ec=extra_start;
    for e in entries {
        ifd.extend_from_slice(&wr_u16(e.tag,le));
        ifd.extend_from_slice(&wr_u16(e.ftype,le));
        ifd.extend_from_slice(&wr_u32(e.count,le));
        let sz=value_bytes(e.ftype,e.count) as usize;
        if sz<=4 {
            let mut p=[0u8;4]; let cl=e.data.len().min(4);
            p[..cl].copy_from_slice(&e.data[..cl]); ifd.extend_from_slice(&p);
        } else {
            ifd.extend_from_slice(&wr_u32(ec as u32,le));
            extra.extend_from_slice(&e.data);
            if e.data.len()%2!=0 {extra.push(0);}
            ec+=(e.data.len()+1)/2*2;
        }
    }
    ifd.extend_from_slice(&wr_u32(0,le)); // next IFD = 0
    (ifd,extra)
}

// ═══════════════════════════════════════════ Build complete TIFF EXIF blob ═

/// Build a self-contained TIFF EXIF blob (for JPEG APP1 or TIFF).
/// Returns (tiff_header_8bytes, ifd0_block, extra_data, exif_ifd_block, exif_extra, gps_ifd_block, gps_extra)
/// All offsets are relative to the start of the TIFF header.
fn build_exif_blob(entries:&[ExifEntry], le:bool) -> Vec<u8> {
    let mut ifd0_new=Vec::new(); let mut exif_new=Vec::new(); let mut gps_new=Vec::new();
    for e in entries {
        if let Some(info)=get_tag_info(&e.tag) {
            match info.ifd { Ifd::Ifd0=>ifd0_new.push(e), Ifd::Exif=>exif_new.push(e), Ifd::Gps=>gps_new.push(e) }
        }
    }
    let has_exif=!exif_new.is_empty(); let has_gps=!gps_new.is_empty();

    let enc=|e:&&ExifEntry|{
        let info=get_tag_info(&e.tag).unwrap();
        let(ft,d)=encode_value(info.id,&e.value,le);
        let cnt=match ft {2=>d.len() as u32,5=>(d.len()/8) as u32,3=>(d.len()/2) as u32,_=>d.len() as u32};
        IfdEntry{tag:info.id,ftype:ft,count:cnt,data:d}
    };
    let ifd0_enc:Vec<_>=ifd0_new.iter().map(enc).collect();
    let exif_enc:Vec<_>=exif_new.iter().map(enc).collect();
    let gps_enc:Vec<_>=gps_new.iter().map(enc).collect();

    // Lay out: TIFF header(8) + IFD0 + extra + ExifIFD + extra + GPSIFD + extra
    let hdr_sz=8usize;
    let ifd0_base=hdr_sz;
    let (ifd0_blk,ifd0_ext)=build_ifd(&ifd0_enc,le,ifd0_base);
    let exif_base=hdr_sz+ifd0_blk.len()+ifd0_ext.len();
    let (exif_blk,exif_ext)=build_ifd(&exif_enc,le,exif_base);
    let gps_base=hdr_sz+ifd0_blk.len()+ifd0_ext.len()+exif_blk.len()+exif_ext.len();
    let (gps_blk,gps_ext)=build_ifd(&gps_enc,le,gps_base);

    // Build merged IFD0 with ExifIFD/GPSInfo pointers
    let mut merged=ifd0_enc.clone();
    if has_exif {
        let d=wr_u32(exif_base as u32,le).to_vec();
        if let Some(p)=merged.iter().position(|x|x.tag==0x8769) {merged[p].data=d;merged[p].ftype=4;merged[p].count=1;}
        else {merged.push(IfdEntry{tag:0x8769,ftype:4,count:1,data:d});}
    }
    if has_gps {
        let d=wr_u32(gps_base as u32,le).to_vec();
        if let Some(p)=merged.iter().position(|x|x.tag==0x8825) {merged[p].data=d;merged[p].ftype=4;merged[p].count=1;}
        else {merged.push(IfdEntry{tag:0x8825,ftype:4,count:1,data:d});}
    }
    let (ifd0_final,ifd0_final_ext)=build_ifd(&merged,le,ifd0_base);

    // Build TIFF header
    let mut hdr=Vec::with_capacity(8);
    if le {hdr.extend_from_slice(b"II");} else {hdr.extend_from_slice(b"MM");}
    hdr.extend_from_slice(&wr_u16(0x002A,le));
    hdr.extend_from_slice(&wr_u32(ifd0_base as u32,le));

    // Concat: header + IFD0 + extra + ExifIFD + extra + GPSIFD + extra
    let mut out=Vec::new();
    out.extend_from_slice(&hdr);
    out.extend_from_slice(&ifd0_final); out.extend_from_slice(&ifd0_final_ext);
    out.extend_from_slice(&exif_blk); out.extend_from_slice(&exif_ext);
    out.extend_from_slice(&gps_blk); out.extend_from_slice(&gps_ext);
    out
}

// ═══════════════════════════════════════════ Format IFD value ═════════════

fn format_ifd_value(ft:u16, cnt:u32, data:&[u8], le:bool) -> String {
    match ft {
        2=>{let end=data.iter().position(|&b|b==0).unwrap_or(data.len());String::from_utf8_lossy(&data[..end]).into()}
        3=>{if cnt==1&&data.len()>=2{format!("{}",rd_u16(data,le))}else{data.chunks(2).take(cnt as usize).map(|b|format!("{}",rd_u16(b,le))).collect::<Vec<_>>().join(", ")}}
        4=>{if cnt==1&&data.len()>=4{format!("{}",rd_u32(data,le))}else{data.chunks(4).take(cnt as usize).map(|b|format!("{}",rd_u32(b,le))).collect::<Vec<_>>().join(", ")}}
        5=>{let mut v=Vec::new();for c in data.chunks(8){if c.len()>=8{let n=rd_u32(&c[..4],le);let d=rd_u32(&c[4..],le);v.push(if d==0{"0".into()}else if d==1{format!("{}",n)}else{format!("{:.6}",n as f64/d as f64)});}}v.join(", ")}
        7=>{if data.len()<=16{data.iter().map(|b|format!("{:02X}",b)).collect::<Vec<_>>().join(" ")}else{format!("<{} bytes>",data.len())}}
        _=>format!("<type {}>",ft)
    }
}

// ═══════════════════════════════════════════ Detect format ════════════════

#[derive(PartialEq)]
enum ImgFmt { Tiff, Jpeg, Unknown }

fn detect_format(data:&[u8]) -> ImgFmt {
    if data.len()<3 {return ImgFmt::Unknown}
    if &data[..2]==b"\xFF\xD8" {return ImgFmt::Jpeg}
    if &data[..2]==b"II"||&data[..2]==b"MM" {
        let le=data[0]==0x49;
        if data.len()>=4 && rd_u16(&data[2..4],le)==0x002A {return ImgFmt::Tiff}
    }
    ImgFmt::Unknown
}

// ═══════════════════════════════════════════ Read EXIF ════════════════════

/// Read EXIF from TIFF data
fn read_tiff_exif_from_bytes(data:&[u8]) -> Result<Vec<ExifEntry>,String> {
    let le=data[0]==0x49;
    if rd_u16(&data[2..4],le)!=0x002A {return Err("Bad TIFF magic".into())}
    let ifd0_off=rd_u32(&data[4..8],le) as usize;
    let ifd0=read_ifd(data,ifd0_off,le)?;
    let mut r=Vec::new();
    for e in &ifd0 {
        let n=tag_id_to_name(e.tag);
        if !n.is_empty()&&e.tag!=0x8769&&e.tag!=0x8825 {
            r.push(ExifEntry{tag:n.into(),value:format_ifd_value(e.ftype,e.count,&e.data,le)});
        }
    }
    if let Some(p)=ifd0.iter().find(|e|e.tag==0x8769) {
        if p.data.len()>=4 { if let Ok(sub)=read_ifd(data,rd_u32(&p.data[..4],le) as usize,le) {
            for e in &sub { let n=tag_id_to_name(e.tag); if !n.is_empty() {r.push(ExifEntry{tag:n.into(),value:format_ifd_value(e.ftype,e.count,&e.data,le)});} }
        }}
    }
    if let Some(p)=ifd0.iter().find(|e|e.tag==0x8825) {
        if p.data.len()>=4 { if let Ok(sub)=read_ifd(data,rd_u32(&p.data[..4],le) as usize,le) {
            for e in &sub { let n=tag_id_to_name(e.tag); if !n.is_empty() {r.push(ExifEntry{tag:n.into(),value:format_ifd_value(e.ftype,e.count,&e.data,le)});} }
        }}
    }
    Ok(r)
}

/// Read EXIF from JPEG data (scan for APP1 "Exif\0\0")
fn read_jpeg_exif_from_bytes(data:&[u8]) -> Result<Vec<ExifEntry>,String> {
    let mut pos=2usize; // skip SOI
    while pos+4<=data.len() {
        if data[pos]!=0xFF {pos+=1; continue}
        let m=data[pos+1];
        if m==0xE1 {
            let len=((data[pos+2] as usize)<<8)|(data[pos+3] as usize);
            if pos+2+len<=data.len() && len>=10 && &data[pos+4..pos+10]==b"Exif\x00\x00" {
                return read_tiff_exif_from_bytes(&data[pos+10..pos+2+len]);
            }
            pos+=2+len;
        } else if m==0xD8||m==0xD9||(m>=0xD0&&m<=0xD7)||m==0x01 {pos+=2}
        else if m==0xDA { // SOS: scan data follows, skip to EOI
            if let Some(eoi)=data[pos..].windows(2).position(|w|w==[0xFF,0xD9]) {pos+=eoi+2} else {break}
        } else {
            if pos+4>data.len() {break}
            let slen=((data[pos+2] as usize)<<8)|(data[pos+3] as usize);
            pos+=2+if slen<2{2}else{slen};
        }
    }
    Ok(Vec::new()) // No EXIF found
}

fn read_exif_impl(path:&str) -> Result<Vec<ExifEntry>,String> {
    let data=fs::read(path).map_err(|e|format!("read failed: {}",e))?;
    match detect_format(&data) {
        ImgFmt::Tiff=>read_tiff_exif_from_bytes(&data),
        ImgFmt::Jpeg=>read_jpeg_exif_from_bytes(&data),
        ImgFmt::Unknown=>Err("Unsupported image format".into()),
    }
}

// ═══════════════════════════════════════════ Write EXIF ═══════════════════

fn write_exif_to_tiff(input:&str, output:&str, entries:&[ExifEntry]) -> Result<(),String> {
    let data=fs::read(input).map_err(|e|format!("read: {}",e))?;
    let le=data[0]==0x49;
    if rd_u16(&data[2..4],le)!=0x002A {return Err("Bad TIFF".into())}
    let ifd0_off=rd_u32(&data[4..8],le) as usize;
    let existing=read_ifd(&data,ifd0_off,le)?;

    // Build new EXIF blob and prepare new IFD0
    let blob=build_exif_blob(entries,le);
    // The blob has: header(8) + IFD0 + extra + ExifIFD + extra + GPSIFD + extra
    // For TIFF we only need IFDs and extra (no header), appended at file end.
    // But we have a full self-contained blob. Extract IFD0 and sub-IFDs.
    // Simpler: parse blob's IFD0, add original TIFF's non-exif entries, rebuild.

    let blob_le=blob[0]==0x49;
    let b_ifd0_off=rd_u32(&blob[4..8],blob_le) as usize;
    let blob_ifd0=read_ifd(&blob,b_ifd0_off,blob_le)?;

    // Merge: take original TIFF entries (image data pointers etc), add/update from blob
    let mut merged=existing.clone();
    for be in &blob_ifd0 {
        if let Some(p)=merged.iter().position(|x|x.tag==be.tag) {merged[p]=be.clone();}
        else {merged.push(be.clone());}
    }

    let file_len=data.len();
    // Build sub-IFDs (Exif, GPS) from blob
    let mut exif_entries=Vec::new(); let mut gps_entries=Vec::new();
    if let Some(ep)=blob_ifd0.iter().find(|e|e.tag==0x8769) {
        if ep.data.len()>=4 {if let Ok(sub)=read_ifd(&blob,rd_u32(&ep.data[..4],blob_le) as usize,blob_le) {exif_entries=sub;}}
    }
    if let Some(gp)=blob_ifd0.iter().find(|e|e.tag==0x8825) {
        if gp.data.len()>=4 {if let Ok(sub)=read_ifd(&blob,rd_u32(&gp.data[..4],blob_le) as usize,blob_le) {gps_entries=sub;}}
    }
    let has_exif=!exif_entries.is_empty(); let has_gps=!gps_entries.is_empty();

    let exif_base=file_len;
    let(exif_blk,exif_ext)=build_ifd(&exif_entries,le,exif_base);
    let gps_base=file_len+exif_blk.len()+exif_ext.len();
    let(gps_blk,gps_ext)=if has_gps {build_ifd(&gps_entries,le,gps_base)}else{(vec![],vec![])};
    let nifd0_base=file_len+exif_blk.len()+exif_ext.len()+gps_blk.len()+gps_ext.len();

    // Update ExifIFD/GPSInfo pointers in merged
    if has_exif {
        let d=(exif_base as u32).to_le_bytes().to_vec();
        if let Some(p)=merged.iter().position(|x|x.tag==0x8769) {merged[p].data=d;merged[p].ftype=4;merged[p].count=1;}
        else {merged.push(IfdEntry{tag:0x8769,ftype:4,count:1,data:d});}
    }
    if has_gps {
        let d=(gps_base as u32).to_le_bytes().to_vec();
        if let Some(p)=merged.iter().position(|x|x.tag==0x8825) {merged[p].data=d;merged[p].ftype=4;merged[p].count=1;}
        else {merged.push(IfdEntry{tag:0x8825,ftype:4,count:1,data:d});}
    }
    let(nifd0_blk,nifd0_ext)=build_ifd(&merged,le,nifd0_base);

    let mut out=Vec::with_capacity(data.len()+nifd0_blk.len()+nifd0_ext.len()+exif_blk.len()+exif_ext.len()+gps_blk.len()+gps_ext.len()+8);
    out.extend_from_slice(&data);
    out.extend_from_slice(&exif_blk); out.extend_from_slice(&exif_ext);
    out.extend_from_slice(&gps_blk); out.extend_from_slice(&gps_ext);
    out.extend_from_slice(&nifd0_blk); out.extend_from_slice(&nifd0_ext);
    out[4..8].copy_from_slice(&wr_u32(nifd0_base as u32,le));
    fs::write(output,&out).map_err(|e|format!("write: {}",e))
}

fn write_exif_to_jpeg(input:&str, output:&str, entries:&[ExifEntry]) -> Result<(),String> {
    let data=fs::read(input).map_err(|e|format!("read: {}",e))?;
    // Build EXIF blob (big-endian for JPEG)
    let exif_data=build_exif_blob(entries,false); // le=false → big-endian
    let mut app1_payload=b"Exif\x00\x00".to_vec(); app1_payload.extend_from_slice(&exif_data);
    let app1_len=app1_payload.len()+2;
    if app1_len>65535 {return Err("EXIF data too large for JPEG APP1 segment".into())}
    let app1_len_hi=((app1_len>>8)&0xFF) as u8;
    let app1_len_lo=(app1_len&0xFF) as u8;

    let mut out=Vec::with_capacity(data.len()+app1_payload.len()+10);
    out.push(0xFF); out.push(0xD8); // SOI
    let mut exif_inserted=false;
    let mut pos=2usize;
    while pos<data.len() {
        if pos+1>=data.len() {out.push(data[pos]); pos+=1; continue}
        if data[pos]!=0xFF {out.push(data[pos]); pos+=1; continue}
        let m=data[pos+1];
        // Insert EXIF after APP0/JFIF but before DQT/SOF
        if !exif_inserted && m!=0xD8 && m!=0xE0 && m!=0xE1 {
            out.push(0xFF); out.push(0xE1);
            out.push(app1_len_hi); out.push(app1_len_lo);
            out.extend_from_slice(&app1_payload);
            exif_inserted=true;
        }
        if m==0xE1 {
            let slen=if pos+4<=data.len() {((data[pos+2] as usize)<<8)|(data[pos+3] as usize)} else {0};
            if slen>=10 && pos+4+6<=data.len() && &data[pos+4..pos+10]==b"Exif\x00\x00" {
                pos+=2+slen; // skip old EXIF APP1
                continue;
            }
        }
        // Copy segment
        if m==0xD8||m==0xD9||(m>=0xD0&&m<=0xD7)||m==0x01 {out.push(0xFF);out.push(m);pos+=2}
        else if m==0xDA { // SOS: copy verbatim to EOI
            if let Some(eoi)=data[pos..].windows(2).position(|w|w==[0xFF,0xD9]) {
                out.extend_from_slice(&data[pos..pos+eoi+2]); pos+=eoi+2;
            } else {out.extend_from_slice(&data[pos..]); break}
        } else {
            let slen=if pos+4<=data.len() {((data[pos+2] as usize)<<8)|(data[pos+3] as usize)} else {2};
            if pos+2+slen<=data.len() {out.extend_from_slice(&data[pos..pos+2+slen]);pos+=2+slen}
            else {out.extend_from_slice(&data[pos..]);break}
        }
    }
    if !exif_inserted {
        out.push(0xFF); out.push(0xE1);
        out.push(app1_len_hi); out.push(app1_len_lo);
        out.extend_from_slice(&app1_payload);
    }
    fs::write(output,&out).map_err(|e|format!("write: {}",e))
}

fn write_exif_impl(input:&str, output:&str, entries:&[ExifEntry]) -> Result<(),String> {
    let data=fs::read(input).map_err(|e|format!("read: {}",e))?;
    match detect_format(&data) {
        ImgFmt::Tiff=>write_exif_to_tiff(input,output,entries),
        ImgFmt::Jpeg=>write_exif_to_jpeg(input,output,entries),
        ImgFmt::Unknown=>Err("Unsupported image format".into()),
    }
}

// ═══════════════════════════════════════════ Read TIFF dimensions (fast) ═══

fn get_tiff_dimensions(data:&[u8]) -> Option<(u32,u32)> {
    if data.len()<8 {return None}
    let le=data[0]==0x49;
    if rd_u16(&data[2..4],le)!=0x002A {return None}
    let ifd0=read_ifd(data,rd_u32(&data[4..8],le) as usize,le).ok()?;
    let w=ifd0.iter().find(|e|e.tag==0x0100)?;
    let h=ifd0.iter().find(|e|e.tag==0x0101)?;
    let width=if w.data.len()>=4 {rd_u32(&w.data,le)} else if w.data.len()>=2 {rd_u16(&w.data,le) as u32} else {return None};
    let height=if h.data.len()>=4 {rd_u32(&h.data,le)} else if h.data.len()>=2 {rd_u16(&h.data,le) as u32} else {return None};
    Some((width.max(1),height.max(1)))
}

// ═══════════════════════════════════════════ Preview (dimensions only) ═════

fn get_preview_impl(path:&str) -> Result<String,String> {
    let ext=std::path::Path::new(path).extension().and_then(|e|e.to_str()).unwrap_or("").to_lowercase();
    let data=fs::read(path).map_err(|e|format!("read: {}",e))?;

    if ext=="tif"||ext=="tiff" {
        match get_tiff_dimensions(&data) {
            Some((w,h)) => Err(format!("TIFF|{}x{}",w,h)),
            None => Err("TIFF|?".into()),
        }
    } else if ext=="jpg"||ext=="jpeg" {
        // Quick JPEG dimensions from SOF marker
        match get_jpeg_dimensions(&data) {
            Some((w,h)) => Err(format!("JPEG|{}x{}",w,h)),
            None => Err("JPEG|?".into()),
        }
    } else {
        Err("no preview".into())
    }
}

/// Quick JPEG dimension parse (reads SOF0/SOF2 marker, doesn't decode pixels)
fn get_jpeg_dimensions(data:&[u8]) -> Option<(u32,u32)> {
    let mut pos=2usize;
    while pos+8<data.len() {
        if data[pos]!=0xFF {pos+=1; continue}
        let m=data[pos+1];
        if m==0xC0||m==0xC2 {
            // SOF0/SOF2: after marker + length(2) + precision(1) = 3 bytes, then height(2) + width(2)
            if pos+9<data.len() {
                let h=((data[pos+5] as u32)<<8)|(data[pos+6] as u32);
                let w=((data[pos+7] as u32)<<8)|(data[pos+8] as u32);
                return Some((w,h));
            }
        }
        if m==0xD8||m==0xD9||(m>=0xD0&&m<=0xD7) {pos+=2; continue}
        if m==0xDA {break} // SOS: image data starts
        let slen=if pos+4<=data.len() {((data[pos+2] as usize)<<8)|(data[pos+3] as usize)} else {2};
        pos+=2+if slen<2{2}else{slen};
    }
    None
}

// ═══════════════════════════════════════════ Commands ══════════════════════

#[tauri::command]
fn read_image_exif(path:String) -> Result<Vec<ExifEntry>,String> { read_exif_impl(&path) }

#[tauri::command]
fn write_image_exif(input_path:String, output_path:String, entries:Vec<ExifEntry>) -> Result<(),String> {
    write_exif_impl(&input_path,&output_path,&entries)
}

#[tauri::command]
fn get_preview_base64(path:String) -> Result<String,String> { get_preview_impl(&path) }

#[tauri::command]
fn read_json_file(path:String) -> Result<serde_json::Value,String> {
    let text=fs::read_to_string(&path).map_err(|e|format!("read JSON: {}",e))?;
    serde_json::from_str(&text).map_err(|e|format!("parse JSON: {}",e))
}

// ═══════════════════════════════════════════ App ═══════════════════════════

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            read_image_exif, write_image_exif, get_preview_base64, read_json_file,
        ])
        .run(tauri::generate_context!())
        .expect("EXIF Editor start failed");
}
