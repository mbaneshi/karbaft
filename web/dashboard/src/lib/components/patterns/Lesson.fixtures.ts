import type { Lesson } from '$lib/lessons/types';
import { website } from '$lib/lessons/website';

/** A small inline picture for the catalog fixture; the real lesson media lives under lessons/media. */
const PICTURE =
	"data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 160 90'><rect width='160' height='90' fill='%23d9e4ec'/><rect x='30' y='25' width='100' height='45' rx='4' fill='%23ffffff'/></svg>";

/** The catalog resolves media names with this instead of the real media folder. */
export const resolvePicture = () => PICTURE;

export const PLAIN: Lesson = website;

export const WITH_MEDIA: Lesson = {
	...website,
	media: { src: 'picture.svg', kind: 'image', alt: 'نقشهٔ ساده از مغازه و ویترین', bytes: 0 }
};
