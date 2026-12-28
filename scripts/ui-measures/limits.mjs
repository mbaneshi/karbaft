// Every number a measure refuses by, in this one place. `from` says where the
// number comes from: `fixed` is a rule the project already has, `proposal`
// waits for the founder's yes or another number. The source of the list is
// docs/operations/ui-engine/fonts-video-measures.md.
const KiB = 1024, MiB = 1024 * KiB;
const fixed = (value, rule) => ({ value, from: `fixed: ${rule}` });
const proposal = (value) => ({ value, from: 'proposal: fonts-video-measures.md' });

export const LIMITS = {
	otherHosts: fixed(0, 'no foreign runtime dependencies'),
	fontPageBytes: proposal(200 * KiB),
	fontFileBytes: proposal(150 * KiB),
	facesBesideFallback: proposal(2),
	// Each of these must be in every font file a page loads.
	fontLetters: proposal('پچژگکی۰۱۲۳۴۵۶۷۸۹ÁÀÂÃÇÉÊÍÓÔÕÚáàâãçéêíóôõú'),
	fontWidthOff: proposal(0.1),
	layoutShift: proposal(0.1),
	narrowWidth: fixed(360, 'every page fits a 360 px screen'),
	videoBytesBeforePlay: proposal(0),
	posterBytes: proposal(100 * KiB),
	videoBitsPerSecond: proposal(1_500_000),
	videoFileBytes: proposal(8 * MiB),
	videoLoopBytes: proposal(2 * MiB),
	videoCodecs: proposal(['avc1', 'mp4a']),
	stopNeededAfterSeconds: fixed(5, 'anything moving longer than this can be stopped'),
	textContrast: proposal(4.5),
	scriptGzipBytes: fixed(2 * KiB, '2 KiB of decorative script per public page')
};
