// A language's words, packed by scripts/vite-own-words.mjs.
declare module 'virtual:words-*' {
	const words: Record<string, any>;
	export default words;
}
