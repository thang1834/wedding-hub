//! Import/export file formats for GĐ1 (features #20, #32).
//!
//! Guest import accepts CSV/TSV/pasted text and `.xlsx` (first sheet,
//! shared strings + inline strings). Exports produce CSV (UTF-8 BOM for
//! Excel), a real `.xlsx` workbook, and a text PDF with an embedded
//! subset of `DejaVu` Sans (Latin + Vietnamese ranges, see
//! `assets/LICENSE-DejaVu.txt`) as a `Type0`/`CIDFontType2` font with a
//! `ToUnicode` map, so Vietnamese diacritics render and copy correctly.
//! Characters outside the subset fall back to `?`.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io::{Cursor, Read, Write as _};

/// Parse delimited text (CSV with quotes, TSV, or pasted spreadsheet
/// rows). Delimiter is sniffed from the first line when not forced.
pub fn parse_delimited(content: &str, delimiter: Option<char>) -> Vec<Vec<String>> {
    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let delimiter = delimiter.unwrap_or_else(|| {
        let first = content.lines().next().unwrap_or_default();
        if first.contains('\t') {
            '\t'
        } else if first.matches(';').count() > first.matches(',').count() {
            ';'
        } else {
            ','
        }
    });
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut chars = content.chars().peekable();
    let mut in_quotes = false;
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(ch);
            }
        } else if ch == '"' && cell.is_empty() {
            in_quotes = true;
        } else if ch == delimiter {
            row.push(cell.trim().to_owned());
            cell = String::new();
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(cell.trim().to_owned());
            cell = String::new();
            if row.iter().any(|value| !value.is_empty()) {
                rows.push(row);
            }
            row = Vec::new();
        } else {
            cell.push(ch);
        }
    }
    row.push(cell.trim().to_owned());
    if row.iter().any(|value| !value.is_empty()) {
        rows.push(row);
    }
    rows
}

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Extract all `<t ...>...</t>` text runs from an XML fragment.
fn xml_text_runs(fragment: &str) -> String {
    let mut out = String::new();
    let mut rest = fragment;
    while let Some(start) = rest.find("<t") {
        let Some(tag_end) = rest[start..].find('>') else {
            break;
        };
        let after = &rest[start + tag_end + 1..];
        let Some(end) = after.find("</t>") else { break };
        out.push_str(&xml_unescape(&after[..end]));
        rest = &after[end + 4..];
    }
    out
}

fn column_index(cell_ref: &str) -> usize {
    let mut index = 0usize;
    for ch in cell_ref.chars() {
        if ch.is_ascii_alphabetic() {
            index = index * 26
                + (usize::from(u8::try_from(ch.to_ascii_uppercase()).unwrap_or(b'A') - b'A') + 1);
        } else {
            break;
        }
    }
    index.saturating_sub(1)
}

/// Read the first worksheet of an `.xlsx` file into rows of strings.
/// Supports shared strings, inline strings, plain values and booleans;
/// formulas yield their cached value when present.
pub fn parse_xlsx(bytes: &[u8]) -> Result<Vec<Vec<String>>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.to_vec()))
        .map_err(|error| format!("không đọc được file Excel: {error}"))?;
    let read_entry = |archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str| {
        let mut entry = archive.by_name(name).ok()?;
        let mut text = String::new();
        entry.read_to_string(&mut text).ok()?;
        Some(text)
    };
    let mut shared: Vec<String> = Vec::new();
    if let Some(xml) = read_entry(&mut archive, "xl/sharedStrings.xml") {
        for item in xml.split("<si>").skip(1) {
            let end = item.find("</si>").unwrap_or(item.len());
            shared.push(xml_text_runs(&item[..end]));
        }
    }
    // First worksheet: prefer sheet1.xml, else any xl/worksheets/*.xml.
    let sheet_name = if archive.by_name("xl/worksheets/sheet1.xml").is_ok() {
        "xl/worksheets/sheet1.xml".to_owned()
    } else {
        archive
            .file_names()
            .filter_map(Result::ok)
            .find(|name| name.starts_with("xl/worksheets/") && name.ends_with(".xml"))
            .map(std::borrow::Cow::into_owned)
            .ok_or_else(|| "file Excel không có sheet dữ liệu".to_owned())?
    };
    let sheet = read_entry(&mut archive, &sheet_name)
        .ok_or_else(|| "không đọc được sheet đầu tiên của file Excel".to_owned())?;

    let mut rows = Vec::new();
    for row_fragment in sheet.split("<row").skip(1) {
        let Some(row_end) = row_fragment.find("</row>") else {
            continue;
        };
        let row_xml = &row_fragment[..row_end];
        let mut cells: HashMap<usize, String> = HashMap::new();
        let mut max_col = 0usize;
        for cell_fragment in row_xml.split("<c ").skip(1) {
            let Some(tag_end) = cell_fragment.find('>') else {
                continue;
            };
            let attrs = &cell_fragment[..tag_end];
            let body = &cell_fragment[tag_end + 1..];
            let cell_ref = attrs
                .split("r=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or_default();
            let col = column_index(cell_ref);
            let cell_type = attrs
                .split("t=\"")
                .nth(1)
                .and_then(|rest| rest.split('"').next())
                .unwrap_or_default();
            let value = if cell_type == "inlineStr" {
                xml_text_runs(body)
            } else if let Some(raw) = body
                .split("<v>")
                .nth(1)
                .and_then(|rest| rest.split("</v>").next())
            {
                let raw = xml_unescape(raw.trim());
                if cell_type == "s" {
                    raw.parse::<usize>()
                        .ok()
                        .and_then(|index| shared.get(index).cloned())
                        .unwrap_or_default()
                } else if cell_type == "b" {
                    if raw == "1" {
                        "TRUE".to_owned()
                    } else {
                        "FALSE".to_owned()
                    }
                } else {
                    // Trim a trailing ".0" Excel adds to integer cells.
                    raw.strip_suffix(".0").map_or(raw.clone(), str::to_owned)
                }
            } else {
                String::new()
            };
            max_col = max_col.max(col);
            cells.insert(col, value.trim().to_owned());
        }
        let row: Vec<String> = (0..=max_col)
            .map(|col| cells.get(&col).cloned().unwrap_or_default())
            .collect();
        if row.iter().any(|value| !value.is_empty()) {
            rows.push(row);
        }
    }
    Ok(rows)
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn column_name(mut index: usize) -> String {
    let mut name = String::new();
    loop {
        name.insert(0, char::from(b'A' + u8::try_from(index % 26).unwrap_or(0)));
        if index < 26 {
            break;
        }
        index = index / 26 - 1;
    }
    name
}

/// Build a minimal but valid `.xlsx` workbook (one sheet, inline strings).
pub fn build_xlsx(sheet_title: &str, rows: &[Vec<String>]) -> Result<Vec<u8>, String> {
    let mut sheet = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
    );
    for (row_index, row) in rows.iter().enumerate() {
        let _ = write!(sheet, "<row r=\"{}\">", row_index + 1);
        for (col_index, value) in row.iter().enumerate() {
            let cell_ref = format!("{}{}", column_name(col_index), row_index + 1);
            if let Ok(number) = value.parse::<f64>() {
                // Leading-zero values (phone numbers) stay text.
                let numeric = value
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
                    && !(value.len() > 1 && value.starts_with('0') && !value.starts_with("0."));
                if numeric {
                    let _ = write!(sheet, "<c r=\"{cell_ref}\"><v>{number}</v></c>");
                    continue;
                }
            }
            let _ =
                write!(sheet,
                "<c r=\"{cell_ref}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                xml_escape(value)
            );
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");

    let workbook = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
         <sheets><sheet name=\"{}\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>",
        xml_escape(sheet_title)
    );
    let workbook_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/></Relationships>";
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
        <Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/></Types>";
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>";

    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, content) in [
        ("[Content_Types].xml", content_types),
        ("_rels/.rels", root_rels),
        ("xl/workbook.xml", workbook.as_str()),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ] {
        writer
            .start_file(name, options)
            .map_err(|error| error.to_string())?;
        writer
            .write_all(content.as_bytes())
            .map_err(|error| error.to_string())?;
    }
    let cursor = writer.finish().map_err(|error| error.to_string())?;
    Ok(cursor.into_inner())
}

/// CSV with UTF-8 BOM so Excel renders Vietnamese correctly.
pub fn build_csv(rows: &[Vec<String>]) -> Vec<u8> {
    let mut out = String::from("\u{feff}");
    for row in rows {
        let cells: Vec<String> = row
            .iter()
            .map(|value| {
                if value.contains([',', '"', '\n']) {
                    format!("\"{}\"", value.replace('"', "\"\""))
                } else {
                    value.clone()
                }
            })
            .collect();
        out.push_str(&cells.join(","));
        out.push_str("\r\n");
    }
    out.into_bytes()
}

/// Strip Vietnamese diacritics for the built-in PDF font.
pub fn transliterate(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
            | 'ẩ' | 'ẫ' | 'ậ' => 'a',
            'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ầ' | 'Ấ'
            | 'Ẩ' | 'Ẫ' | 'Ậ' => 'A',
            'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => {
                'e'
            }
            'È' | 'É' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ề' | 'Ế' | 'Ể' | 'Ễ' | 'Ệ' => {
                'E'
            }
            'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
            'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => 'I',
            'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
            | 'ở' | 'ỡ' | 'ợ' => 'o',
            'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ồ' | 'Ố' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ờ' | 'Ớ'
            | 'Ở' | 'Ỡ' | 'Ợ' => 'O',
            'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => {
                'u'
            }
            'Ù' | 'Ú' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ử' | 'Ữ' | 'Ự' => {
                'U'
            }
            'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
            'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'Y',
            'đ' => 'd',
            'Đ' => 'D',
            other if other.is_ascii() => other,
            _ => '?',
        })
        .collect()
}

/// Embedded subset font (`DejaVu` Sans, Latin + Vietnamese). Subset with
/// `fontTools` from the system `DejaVu` Sans; license in
/// `assets/LICENSE-DejaVu.txt` (Bitstream Vera / `DejaVu` permissive).
static PDF_FONT: &[u8] = include_bytes!("../assets/DejaVuSans-vi.ttf");

/// Minimal TrueType reader: cmap (format 4), hmtx widths, head/hhea/
/// maxp metrics — everything the PDF writer needs, nothing more.
struct TtfFont {
    units_per_em: u16,
    num_glyphs: u16,
    bbox: [i16; 4],
    ascender: i16,
    descender: i16,
    widths: Vec<u16>,
    cmap_offset: usize,
}

fn be_u16(bytes: &[u8], offset: usize) -> u16 {
    bytes
        .get(offset..offset + 2)
        .map_or(0, |slice| u16::from_be_bytes([slice[0], slice[1]]))
}
fn be_i16(bytes: &[u8], offset: usize) -> i16 {
    be_u16(bytes, offset).cast_signed()
}
fn be_u32(bytes: &[u8], offset: usize) -> u32 {
    bytes.get(offset..offset + 4).map_or(0, |slice| {
        u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]])
    })
}

impl TtfFont {
    fn parse(bytes: &[u8]) -> Option<Self> {
        let num_tables = usize::from(be_u16(bytes, 4));
        let mut tables: HashMap<&str, (usize, usize)> = HashMap::new();
        for index in 0..num_tables {
            let record = 12 + index * 16;
            let tag = std::str::from_utf8(bytes.get(record..record + 4)?).ok()?;
            let offset = usize::try_from(be_u32(bytes, record + 8)).ok()?;
            let length = usize::try_from(be_u32(bytes, record + 12)).ok()?;
            tables.insert(tag, (offset, length));
        }
        let (head, _) = *tables.get("head")?;
        let (hhea, _) = *tables.get("hhea")?;
        let (maxp, _) = *tables.get("maxp")?;
        let (hmtx, _) = *tables.get("hmtx")?;
        let (cmap, _) = *tables.get("cmap")?;
        let num_glyphs = be_u16(bytes, maxp + 4);
        let num_h_metrics = usize::from(be_u16(bytes, hhea + 34));
        let mut widths = Vec::with_capacity(usize::from(num_glyphs));
        for glyph in 0..usize::from(num_glyphs) {
            let metric = glyph.min(num_h_metrics.saturating_sub(1));
            widths.push(be_u16(bytes, hmtx + metric * 4));
        }
        // Pick a Unicode BMP cmap subtable (platform 3/1 or 0/*, format 4).
        let num_subtables = usize::from(be_u16(bytes, cmap + 2));
        let mut cmap_offset = None;
        for index in 0..num_subtables {
            let record = cmap + 4 + index * 8;
            let platform = be_u16(bytes, record);
            let encoding = be_u16(bytes, record + 2);
            let offset = cmap + usize::try_from(be_u32(bytes, record + 4)).ok()?;
            if be_u16(bytes, offset) == 4 && ((platform == 3 && encoding == 1) || platform == 0) {
                cmap_offset = Some(offset);
                break;
            }
        }
        Some(Self {
            units_per_em: be_u16(bytes, head + 18),
            num_glyphs,
            bbox: [
                be_i16(bytes, head + 36),
                be_i16(bytes, head + 38),
                be_i16(bytes, head + 40),
                be_i16(bytes, head + 42),
            ],
            ascender: be_i16(bytes, hhea + 4),
            descender: be_i16(bytes, hhea + 6),
            widths,
            cmap_offset: cmap_offset?,
        })
    }

    /// Glyph id for a BMP codepoint via cmap format 4; 0 = .notdef.
    fn glyph_id(&self, bytes: &[u8], codepoint: u32) -> u16 {
        if codepoint > 0xFFFF {
            return 0;
        }
        let code = u16::try_from(codepoint).unwrap_or(0);
        let base = self.cmap_offset;
        let seg_count = usize::from(be_u16(bytes, base + 6)) / 2;
        let end_codes = base + 14;
        let start_codes = end_codes + 2 * seg_count + 2;
        let id_deltas = start_codes + 2 * seg_count;
        let id_range_offsets = id_deltas + 2 * seg_count;
        for segment in 0..seg_count {
            let end = be_u16(bytes, end_codes + segment * 2);
            if code > end {
                continue;
            }
            let start = be_u16(bytes, start_codes + segment * 2);
            if code < start {
                return 0;
            }
            let delta = be_i16(bytes, id_deltas + segment * 2);
            let range_offset = be_u16(bytes, id_range_offsets + segment * 2);
            if range_offset == 0 {
                return code.wrapping_add(delta.cast_unsigned());
            }
            let glyph_index_offset = id_range_offsets
                + segment * 2
                + usize::from(range_offset)
                + usize::from(code - start) * 2;
            let glyph = be_u16(bytes, glyph_index_offset);
            if glyph == 0 {
                return 0;
            }
            return glyph.wrapping_add(delta.cast_unsigned());
        }
        0
    }

    fn width_1000(&self, glyph: u16) -> u32 {
        let advance = self
            .widths
            .get(usize::from(glyph))
            .copied()
            .unwrap_or(self.units_per_em);
        u32::from(advance) * 1000 / u32::from(self.units_per_em.max(1))
    }
}

/// Encode one line as CID hex (glyph ids), collecting the
/// CID -> Unicode mapping for the `ToUnicode` `CMap`. Characters outside
/// the embedded subset render as `?`.
fn pdf_encode_line(
    font: &TtfFont,
    line: &str,
    to_unicode: &mut std::collections::BTreeMap<u16, char>,
) -> String {
    let mut hex = String::with_capacity(line.len() * 4);
    for ch in line.chars().take(130) {
        let mut glyph = font.glyph_id(PDF_FONT, u32::from(ch));
        let shown = if glyph == 0 && ch != '\0' {
            glyph = font.glyph_id(PDF_FONT, u32::from('?'));
            '?'
        } else {
            ch
        };
        to_unicode.entry(glyph).or_insert(shown);
        let _ = write!(hex, "{glyph:04X}");
    }
    hex
}

/// Minimal multi-page text PDF (A4 landscape) with the embedded
/// Vietnamese subset font; diacritics are preserved, not stripped.
pub fn build_pdf(title: &str, rows: &[Vec<String>]) -> Vec<u8> {
    let mut lines: Vec<String> = vec![title.to_owned(), String::new()];
    for row in rows {
        lines.push(row.join(" | "));
    }
    let lines_per_page = 42usize;
    let pages: Vec<&[String]> = lines.chunks(lines_per_page).collect();
    let page_count = pages.len().max(1);
    let font = TtfFont::parse(PDF_FONT);
    let Some(font) = font else {
        // Embedded asset is corrupt (build problem); fall back to an
        // empty but valid PDF rather than panicking in a request.
        return b"%PDF-1.4\n%%EOF\n".to_vec();
    };

    // Encode content streams first so ToUnicode covers every glyph used.
    let mut to_unicode: std::collections::BTreeMap<u16, char> = std::collections::BTreeMap::new();
    let mut streams: Vec<String> = Vec::new();
    for index in 0..page_count {
        let mut stream = String::from("BT /F1 10 Tf 36 559 Td 13 TL\n");
        if let Some(page_lines) = pages.get(index) {
            for (line_index, line) in page_lines.iter().enumerate() {
                let hex = pdf_encode_line(&font, line, &mut to_unicode);
                if line_index == 0 {
                    let _ = writeln!(stream, "<{hex}> Tj");
                } else {
                    let _ = writeln!(stream, "T* <{hex}> Tj");
                }
            }
        }
        stream.push_str("ET");
        streams.push(stream);
    }

    // ToUnicode CMap (bfchar blocks of <= 100 entries).
    let mut cmap = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let entries: Vec<(&u16, &char)> = to_unicode.iter().collect();
    for block in entries.chunks(100) {
        let _ = writeln!(cmap, "{} beginbfchar", block.len());
        for (glyph, ch) in block {
            let mut utf16 = [0_u16; 2];
            let encoded = ch.encode_utf16(&mut utf16);
            let hex: String = encoded.iter().fold(String::new(), |mut acc, unit| {
                let _ = write!(acc, "{unit:04X}");
                acc
            });
            let _ = writeln!(cmap, "<{glyph:04X}> <{hex}>");
        }
        cmap.push_str("endbfchar\n");
    }
    cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");

    let scale = |value: i16| i32::from(value) * 1000 / i32::from(font.units_per_em.max(1));
    let widths: Vec<String> = (0..font.num_glyphs)
        .map(|glyph| font.width_1000(glyph).to_string())
        .collect();
    // Object layout: 1 catalog, 2 pages, 3 Type0 font, 4 CIDFont,
    // 5 descriptor, 6 font file, 7 ToUnicode, then page/content pairs.
    let mut objects: Vec<Vec<u8>> = Vec::new();
    let kids: Vec<String> = (0..page_count)
        .map(|index| format!("{} 0 R", 8 + index * 2))
        .collect();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {page_count} >>",
            kids.join(" ")
        )
        .into_bytes(),
    );
    objects.push(
        b"<< /Type /Font /Subtype /Type0 /BaseFont /DejaVuSans-VI \
          /Encoding /Identity-H /DescendantFonts [4 0 R] /ToUnicode 7 0 R >>"
            .to_vec(),
    );
    objects.push(
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /DejaVuSans-VI \
             /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> \
             /FontDescriptor 5 0 R /DW 1000 /W [0 [{}]] /CIDToGIDMap /Identity >>",
            widths.join(" ")
        )
        .into_bytes(),
    );
    objects.push(
        format!(
            "<< /Type /FontDescriptor /FontName /DejaVuSans-VI /Flags 4 \
             /FontBBox [{} {} {} {}] /Ascent {} /Descent {} /CapHeight 729 \
             /StemV 80 /ItalicAngle 0 /FontFile2 6 0 R >>",
            scale(font.bbox[0]),
            scale(font.bbox[1]),
            scale(font.bbox[2]),
            scale(font.bbox[3]),
            scale(font.ascender),
            scale(font.descender),
        )
        .into_bytes(),
    );
    let mut font_object = format!(
        "<< /Length {} /Length1 {} >>\nstream\n",
        PDF_FONT.len(),
        PDF_FONT.len()
    )
    .into_bytes();
    font_object.extend_from_slice(PDF_FONT);
    font_object.extend_from_slice(b"\nendstream");
    objects.push(font_object);
    objects.push(format!("<< /Length {} >>\nstream\n{cmap}endstream", cmap.len()).into_bytes());
    for (index, stream) in streams.iter().enumerate() {
        let content_id = 9 + index * 2;
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] \
                 /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>"
            )
            .into_bytes(),
        );
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{stream}\nendstream",
                stream.len()
            )
            .into_bytes(),
        );
    }

    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_start = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_start}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delimited_parsing_handles_quotes_and_tabs() {
        let rows = parse_delimited("Tên,SĐT\n\"Nguyễn, Văn A\",0901234567\n", None);
        assert_eq!(rows[1], vec!["Nguyễn, Văn A", "0901234567"]);
        let rows = parse_delimited("Tên\tSĐT\nTrần B\t0912345678", None);
        assert_eq!(rows[1][0], "Trần B");
    }

    #[test]
    fn xlsx_round_trip() {
        let rows = vec![
            vec!["Tên hộ".to_owned(), "SĐT".to_owned(), "Số người".to_owned()],
            vec![
                "Hộ Nguyễn Văn A".to_owned(),
                "0901234567".to_owned(),
                "4".to_owned(),
            ],
        ];
        let bytes = build_xlsx("Khach moi", &rows).expect("build xlsx");
        let parsed = parse_xlsx(&bytes).expect("parse xlsx");
        assert_eq!(parsed[0][0], "Tên hộ");
        assert_eq!(parsed[1][1], "0901234567");
        assert_eq!(parsed[1][2], "4");
    }

    #[test]
    fn pdf_and_csv_build() {
        let rows = vec![vec!["Khách mời".to_owned(), "Số người".to_owned()]];
        let pdf = build_pdf("Danh sách khách", &rows);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        let csv = build_csv(&rows);
        assert!(String::from_utf8_lossy(&csv).contains("Khách mời"));
        assert_eq!(transliterate("Đám cưới"), "Dam cuoi");
    }

    #[test]
    fn pdf_embeds_vietnamese_font_with_tounicode() {
        let rows = vec![vec!["Nguyễn Thị Ệ".to_owned(), "Đám cưới ữ ớ ₫".to_owned()]];
        let pdf = build_pdf("Danh sách khách mời", &rows);
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Subtype /Type0"), "Type0 font");
        assert!(text.contains("/Subtype /CIDFontType2"), "CIDFontType2");
        assert!(text.contains("/FontFile2"), "embedded font file");
        assert!(text.contains("/ToUnicode"), "ToUnicode map");
        assert!(text.contains("beginbfchar"), "bfchar entries");
        // ToUnicode maps some glyph back to a Vietnamese codepoint
        // (e.g. U+1EC6 Ệ or U+0110 Đ) — diacritics survive copy/paste.
        assert!(
            text.contains("<1EC6>") || text.contains("<0110>") || text.contains("<1EEF>"),
            "Vietnamese codepoint in ToUnicode"
        );
        // Font asset itself parses and covers Vietnamese glyphs.
        let font = TtfFont::parse(PDF_FONT).expect("embedded font parses");
        for ch in ['Đ', 'á', 'ư', 'ớ', 'ữ', 'Ệ', '₫'] {
            assert_ne!(font.glyph_id(PDF_FONT, u32::from(ch)), 0, "glyph for {ch}");
        }
        assert!(pdf.len() > PDF_FONT.len(), "font embedded in output");
    }
}
