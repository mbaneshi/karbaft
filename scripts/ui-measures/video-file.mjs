// Size, length and codecs of an MP4 file, read from its boxes. No library. The
// file is untrusted: reads are bounded, and what cannot be read is reported.
const INSIDE = new Set(['moov', 'trak', 'mdia', 'minf', 'stbl']);

export function video(buf) {
	const found = { bytes: buf.length, seconds: null, codecs: [], mp4: false };
	let boxes = 0;
	const walk = (from, to, depth) => {
		for (let at = from; at + 8 <= to && boxes++ < 2000; ) {
			let size = buf.readUInt32BE(at), head = 8;
			const type = buf.toString('latin1', at + 4, at + 8);
			if (size === 1) {
				if (at + 16 > to) return;
				size = Number(buf.readBigUInt64BE(at + 8));
				head = 16;
			} else if (size === 0) size = to - at;
			if (size < head || at + size > to) return;
			const body = at + head, end = at + size;
			if (type === 'ftyp') found.mp4 = true;
			else if (INSIDE.has(type) && depth < 8) walk(body, end, depth + 1);
			else if (type === 'mvhd' && end - body >= 32) {
				const long = buf.readUInt8(body) === 1;
				const scale = buf.readUInt32BE(body + (long ? 20 : 12));
				const length = long ? Number(buf.readBigUInt64BE(body + 24)) : buf.readUInt32BE(body + 16);
				if (scale) found.seconds = length / scale;
			} else if (type === 'stsd' && end - body >= 16) found.codecs.push(buf.toString('latin1', body + 12, body + 16));
			at = end;
		}
	};
	walk(0, buf.length, 0);
	return found;
}
