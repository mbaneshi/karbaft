// The twins of one language, packed by scripts/vite-own-words.mjs.
declare module 'virtual:words-*' {
	const words: Record<string, unknown>;
	export default words;
}
