// Which characters a font file has, read from its character map. WOFF2 and
// plain TrueType/OpenType; no library. The file is untrusted: every read is
// bounded, and a file this cannot read is reported, never passed.
import { brotliDecompressSync } from 'node:zlib';

const WOFF2_TAGS = ['cmap','head','hhea','hmtx','maxp','name','OS/2','post','cvt ','fpgm','glyf','loca','prep',
	'CFF ','VORG','EBDT','EBLC','gasp','hdmx','kern','LTSH','PCLT','VDMX','vhea','vmtx','BASE','GDEF','GPOS',
	'GSUB','EBSC','JSTF','MATH','CBDT','CBLC','COLR','CPAL','SVG ','sbix','acnt','avar','bdat','bloc','bsln',
	'cvar','fdsc','feat','fmtx','fvar','gvar','hsty','just','lcar','mort','morx','opbd','prop','trak','Zapf',
	'Silf','Glat','Gloc','Feat','Sill'];
const MAX_TABLES = 200;
const MAX_UNPACKED = 8 * 1024 * 1024;

function cmapTable(buf) {
	const sig = buf.toString('latin1', 0, 4);
	if (sig !== 'wOF2') {
		const count = buf.readUInt16BE(4);
		for (let i = 0; i < Math.min(count, MAX_TABLES); i++) {
			const at = 12 + i * 16;
			if (buf.toString('latin1', at, at + 4) === 'cmap') {
				const off = buf.readUInt32BE(at + 8);
				return buf.subarray(off, off + buf.readUInt32BE(at + 12));
			}
		}
		throw new Error('no character map');
	}
	const count = buf.readUInt16BE(12);
	if (count > MAX_TABLES) throw new Error('too many tables');
	const packed = buf.readUInt32BE(20);
	let at = 48;
	const base128 = () => {
		let v = 0;
		for (let i = 0; i < 5; i++) {
			const b = buf.readUInt8(at++);
			v = v * 128 + (b & 0x7f);
			if (!(b & 0x80)) return v;
		}
		throw new Error('bad length');
	};
	let offset = 0;
	let cmap;
	for (let i = 0; i < count; i++) {
		const flags = buf.readUInt8(at++);
		let tag = WOFF2_TAGS[flags & 0x3f];
		if ((flags & 0x3f) === 63) {
			tag = buf.toString('latin1', at, at + 4);
			at += 4;
		}
		let length = base128();
		const version = flags >> 6;
		const transformed = tag === 'glyf' || tag === 'loca' ? version !== 3 : version !== 0;
		if (transformed) length = base128();
		if (tag === 'cmap') cmap = [offset, length];
		offset += length;
	}
	if (!cmap) throw new Error('no character map');
	const all = brotliDecompressSync(buf.subarray(at, at + packed), { maxOutputLength: MAX_UNPACKED });
	return all.subarray(cmap[0], cmap[0] + cmap[1]);
}

/** The code points the file maps to a glyph. */
export function characters(buf) {
	const t = cmapTable(buf);
	const found = new Set();
	const subtables = t.readUInt16BE(2);
	for (let i = 0; i < Math.min(subtables, 40); i++) {
		const off = t.readUInt32BE(4 + i * 8 + 4);
		const format = t.readUInt16BE(off);
		if (format === 4) {
			const seg = t.readUInt16BE(off + 6) / 2;
			const ends = off + 14, starts = ends + seg * 2 + 2, deltas = starts + seg * 2, ranges = deltas + seg * 2;
			for (let s = 0; s < seg; s++) {
				const end = t.readUInt16BE(ends + s * 2), start = t.readUInt16BE(starts + s * 2);
				const delta = t.readUInt16BE(deltas + s * 2), range = t.readUInt16BE(ranges + s * 2);
				for (let c = start; c <= end && c < 0xffff; c++) {
					let glyph = (c + delta) & 0xffff;
					if (range) {
						const g = t.readUInt16BE(ranges + s * 2 + range + (c - start) * 2);
						glyph = g ? (g + delta) & 0xffff : 0;
					}
					if (glyph) found.add(c);
				}
			}
		} else if (format === 12) {
			const groups = t.readUInt32BE(off + 12);
			for (let g = 0; g < Math.min(groups, 4000); g++) {
				const at = off + 16 + g * 12;
				const start = t.readUInt32BE(at), end = Math.min(t.readUInt32BE(at + 4), 0x10ffff);
				for (let c = start; c <= end; c++) found.add(c);
			}
		}
	}
	return found;
}
