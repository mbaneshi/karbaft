/**
 * A picture put behind a box (`backdrop`) needs the «inverse» surface and a
 * scrim, or the server refuses the page (`style.value`): an owner cannot tell
 * why. The editor sets both itself when a picture is put there, and never
 * touches a box without one.
 */
export type StyleMap = Record<string, unknown>;

/** The style keys to write so a box with a backdrop is valid; empty when it already is. */
export function backdropStyle(
	type: string,
	props: Record<string, unknown>,
	style: StyleMap | undefined
): StyleMap {
	if (type !== 'box') return {};
	const backdrop = props.backdrop;
	if (typeof backdrop !== 'string' || backdrop === '') return {};
	const patch: StyleMap = {};
	if (style?.surface !== 'inverse') patch.surface = 'inverse';
	if (!style?.scrim) patch.scrim = 'strong';
	return patch;
}
