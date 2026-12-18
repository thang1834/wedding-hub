/**
 * Minimal client-side XLSX reader (first worksheet only) so guest /
 * vendor spreadsheet imports can be parsed in the browser and sent
 * through the existing CSV/TSV import payloads — no heavy spreadsheet
 * dependency. An .xlsx is a zip of XML parts: this reads the zip
 * central directory, inflates entries with DecompressionStream, then
 * extracts shared strings + sheet cells with a small XML scanner.
 * Formulas yield their cached value; dates/numbers stay as written.
 */

const MAX_ENTRIES = 512;
const MAX_UNCOMPRESSED_BYTES = 32 * 1024 * 1024;
const MAX_ROWS = 10_000;

interface ZipEntry {
  name: string;
  method: number;
  compressedSize: number;
  uncompressedSize: number;
  localHeaderOffset: number;
}

function readZipDirectory(view: DataView, bytes: Uint8Array): ZipEntry[] {
  // End of central directory record: scan backwards for its signature.
  let eocd = -1;
  for (let i = bytes.length - 22; i >= Math.max(0, bytes.length - 65_557); i--) {
    if (view.getUint32(i, true) === 0x06054b50) {
      eocd = i;
      break;
    }
  }
  if (eocd < 0) throw new Error('File không phải định dạng XLSX (zip) hợp lệ.');
  const count = view.getUint16(eocd + 10, true);
  if (count > MAX_ENTRIES) throw new Error('File XLSX có quá nhiều thành phần.');
  let offset = view.getUint32(eocd + 16, true);
  const decoder = new TextDecoder();
  const entries: ZipEntry[] = [];
  for (let i = 0; i < count; i++) {
    if (view.getUint32(offset, true) !== 0x02014b50) {
      throw new Error('Cấu trúc file XLSX bị hỏng.');
    }
    const method = view.getUint16(offset + 10, true);
    const compressedSize = view.getUint32(offset + 20, true);
    const uncompressedSize = view.getUint32(offset + 24, true);
    const nameLength = view.getUint16(offset + 28, true);
    const extraLength = view.getUint16(offset + 30, true);
    const commentLength = view.getUint16(offset + 32, true);
    const localHeaderOffset = view.getUint32(offset + 42, true);
    const name = decoder.decode(
      bytes.subarray(offset + 46, offset + 46 + nameLength),
    );
    entries.push({
      name,
      method,
      compressedSize,
      uncompressedSize,
      localHeaderOffset,
    });
    offset += 46 + nameLength + extraLength + commentLength;
  }
  return entries;
}

async function inflateRaw(data: Uint8Array): Promise<Uint8Array> {
  if (typeof DecompressionStream === 'undefined') {
    throw new Error(
      'Trình duyệt này chưa hỗ trợ đọc XLSX tại chỗ; hãy xuất file CSV rồi nhập lại.',
    );
  }
  const stream = new Blob([data as BlobPart])
    .stream()
    .pipeThrough(new DecompressionStream('deflate-raw'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

async function readEntry(
  view: DataView,
  bytes: Uint8Array,
  entry: ZipEntry,
): Promise<Uint8Array> {
  if (entry.uncompressedSize > MAX_UNCOMPRESSED_BYTES) {
    throw new Error('File XLSX quá lớn để đọc trên trình duyệt.');
  }
  const offset = entry.localHeaderOffset;
  if (view.getUint32(offset, true) !== 0x04034b50) {
    throw new Error('Cấu trúc file XLSX bị hỏng.');
  }
  const nameLength = view.getUint16(offset + 26, true);
  const extraLength = view.getUint16(offset + 28, true);
  const start = offset + 30 + nameLength + extraLength;
  const compressed = bytes.subarray(start, start + entry.compressedSize);
  if (entry.method === 0) return compressed;
  if (entry.method === 8) return inflateRaw(compressed);
  throw new Error('File XLSX dùng cách nén chưa được hỗ trợ.');
}

function decodeXml(text: string): string {
  return text
    .replace(/&#x([0-9a-fA-F]+);/g, (_, hex: string) =>
      String.fromCodePoint(Number.parseInt(hex, 16)),
    )
    .replace(/&#(\d+);/g, (_, dec: string) =>
      String.fromCodePoint(Number.parseInt(dec, 10)),
    )
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&');
}

/** Concatenated <t> text inside an XML fragment (rich-text safe). */
function textRuns(fragment: string): string {
  const runs = [...fragment.matchAll(/<t(?:\s[^>]*)?>([\s\S]*?)<\/t>/g)];
  if (runs.length > 0) {
    return runs.map((run) => decodeXml(run[1] ?? '')).join('');
  }
  return decodeXml(fragment.replace(/<[^>]+>/g, ''));
}

function parseSharedStrings(xml: string): string[] {
  return [...xml.matchAll(/<si(?:\s[^>]*)?>([\s\S]*?)<\/si>/g)].map((match) =>
    textRuns(match[1] ?? ''),
  );
}

function columnIndex(cellRef: string): number {
  const letters = /^[A-Z]+/.exec(cellRef)?.[0] ?? 'A';
  let index = 0;
  for (const letter of letters) {
    index = index * 26 + (letter.charCodeAt(0) - 64);
  }
  return index - 1;
}

function parseSheet(xml: string, sharedStrings: string[]): string[][] {
  const rows: string[][] = [];
  for (const rowMatch of xml.matchAll(/<row(?:\s[^>]*)?>([\s\S]*?)<\/row>/g)) {
    if (rows.length >= MAX_ROWS) break;
    const rowXml = rowMatch[1] ?? '';
    const cells: string[] = [];
    for (const cellMatch of rowXml.matchAll(
      /<c\s([^>]*)>([\s\S]*?)<\/c>|<c\s([^>]*)\/>/g,
    )) {
      const attrs = cellMatch[1] ?? cellMatch[3] ?? '';
      const inner = cellMatch[2] ?? '';
      const ref = /\br="([A-Z]+\d+)"/.exec(attrs)?.[1] ?? '';
      const type = /\bt="([^"]+)"/.exec(attrs)?.[1] ?? 'n';
      let value = '';
      if (type === 'inlineStr') {
        value = textRuns(inner);
      } else {
        const raw = /<v>([\s\S]*?)<\/v>/.exec(inner)?.[1] ?? '';
        if (type === 's') {
          value = sharedStrings[Number.parseInt(raw, 10)] ?? '';
        } else if (type === 'b') {
          value = raw === '1' ? 'TRUE' : 'FALSE';
        } else {
          value = decodeXml(raw);
        }
      }
      const index = ref ? columnIndex(ref) : cells.length;
      while (cells.length < index) cells.push('');
      cells[index] = value;
    }
    rows.push(cells);
  }
  // Drop trailing fully-empty rows; keep interior blanks for mapping.
  while (
    rows.length > 0 &&
    (rows[rows.length - 1] ?? []).every((cell) => cell.trim() === '')
  ) {
    rows.pop();
  }
  return rows;
}

/** Parse the first worksheet of an .xlsx file into rows of strings. */
export async function parseXlsxRows(
  buffer: ArrayBuffer,
): Promise<string[][]> {
  const bytes = new Uint8Array(buffer);
  const view = new DataView(buffer);
  const entries = readZipDirectory(view, bytes);
  const byName = new Map(entries.map((entry) => [entry.name, entry]));
  const decoder = new TextDecoder();

  const readText = async (name: string): Promise<string | null> => {
    const entry = byName.get(name);
    if (!entry) return null;
    return decoder.decode(await readEntry(view, bytes, entry));
  };

  const sharedXml = await readText('xl/sharedStrings.xml');
  const sharedStrings = sharedXml ? parseSharedStrings(sharedXml) : [];

  // Resolve the first sheet through workbook relationships; fall back
  // to the conventional sheet1.xml path.
  let sheetPath = 'xl/worksheets/sheet1.xml';
  const workbookXml = await readText('xl/workbook.xml');
  const relsXml = await readText('xl/_rels/workbook.xml.rels');
  const firstSheetRel = workbookXml
    ? /<sheet[^>]*\br:id="([^"]+)"/.exec(workbookXml)?.[1]
    : undefined;
  if (firstSheetRel && relsXml) {
    const relPattern = new RegExp(
      `<Relationship[^>]*\\bId="${firstSheetRel}"[^>]*\\bTarget="([^"]+)"`,
    );
    const target = relPattern.exec(relsXml)?.[1];
    if (target) {
      sheetPath = target.startsWith('/')
        ? target.slice(1)
        : `xl/${target.replace(/^\.\//, '')}`;
    }
  }
  const sheetXml = await readText(sheetPath);
  if (!sheetXml) throw new Error('Không tìm thấy trang tính trong file XLSX.');
  const rows = parseSheet(sheetXml, sharedStrings);
  if (rows.length === 0) throw new Error('File XLSX không có dữ liệu.');
  return rows;
}

export function rowsToCsv(rows: string[][]): string {
  const escape = (cell: string) =>
    /[",\n\r]/.test(cell) ? `"${cell.replace(/"/g, '""')}"` : cell;
  return rows.map((row) => row.map(escape).join(',')).join('\n');
}

export function rowsToTsv(rows: string[][]): string {
  return rows
    .map((row) => row.map((cell) => cell.replace(/[\t\r\n]+/g, ' ')).join('\t'))
    .join('\n');
}
