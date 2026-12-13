/** Lesson media is named by bare file name; Vite turns each file under `media/` into a served URL. */
const urls = import.meta.glob<string>('./media/*', { query: '?url', import: 'default', eager: true });

/** The served URL of a media file, or undefined when no such file exists. */
export function mediaUrl(name: string): string | undefined {
	return urls[`./media/${name}`];
}
