/** A section's one line in the page editor: what its blocks are, its first words, a picture. */
import type { BlockDef } from '$lib/types';
import { isContainer, type Block } from './outline';

export interface SectionSummary {
	names: string[];
	words: string;
	pictures: { id: string; src: string }[];
}

const PICTURE = /^(\/|https?:\/\/)\S*\.(webp|png|jpe?g|gif|svg)$|^\/media\/\S+$/i;
/** Props that hold no words a reader would know the block by. */
const NOT_WORDS = /(^|_)(href|src|url|id|icon|variant|level|kind|tone|align|size|action|target|source)$/;

export function summarize(blocks: Block[], defs: BlockDef[]): SectionSummary {
	const names: string[] = [];
	const pictures: SectionSummary['pictures'] = [];
	let words = '';
	const read = (value: unknown, key: string, id: string) => {
		if (typeof value === 'string') {
			if (PICTURE.test(value)) pictures.push({ id, src: value });
			else if (!words && !NOT_WORDS.test(key) && value.trim().length > 1 && !value.startsWith('/')) words = value.replace(/[#*_>`[\]]/g, '').trim();
		} else if (Array.isArray(value)) value.forEach((v) => read(v, key, id));
		else if (value && typeof value === 'object') Object.entries(value).forEach(([k, v]) => read(v, k, id));
	};
	const walk = (list: Block[]) => {
		for (const b of list) {
			const def = defs.find((d) => d.type === b.type);
			if (!isContainer(def)) {
				const name = def?.label ?? b.type;
				if (!names.includes(name)) names.push(name);
				read(b.props, '', b.id);
			}
			walk(b.children ?? []);
		}
	};
	walk(blocks);
	return { names, words, pictures };
}
