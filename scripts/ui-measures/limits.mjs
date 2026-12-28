// Every number a measure judges by, and what each finding does, in this one place. `from` says where the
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

// What a finding does. The founder's rule (2026-12-28): refused is only what
// stops a visitor (unreadable or covered text or button, a page broken at phone
// width, endless motion without a stop, no keyboard access); everything else
// warns. `open` findings fit neither side and stay refused until someone says.
const refuse = { level: 'refuse' }, warn = { level: 'warn' }, open = (why) => ({ level: 'refuse', open: why });

export const MEASURES = {
	'narrow screen': refuse,
	'video text contrast': refuse,
	'video covers': refuse,
	'video endless motion': refuse,
	'video keyboard': refuse,
	// Session 5's reading: a self-starting loop is allowed only when it also stands still here.
	'video reduced motion': refuse,

	'font weight': warn,
	'font letters': warn,
	'font load': warn,
	'font fit': warn,
	'font jump on swap': warn,
	'video weight before play': warn,
	'video size': warn,
	'video bit rate': warn,
	'video script': warn,

	'font source': open('a font from another host leaves text readable; the project forbids it'),
	'video source': open('another host may not answer here; the project forbids it'),
	'video format': open('a video that cannot play is none of the five'),
	'video sound': open('sound that starts by itself is none of the five'),
	'video long motion': open('motion that ends, but runs over 5 s with no stop'),
	'video text over frames': open('frames are not read, so readability is unknown')
};
