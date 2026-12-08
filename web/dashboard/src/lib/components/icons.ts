/**
 * The kit's icon set: simple 24×24 stroke paths drawn for this project
 * (no icon font, nothing loaded from outside). Menu entries name an icon
 * through `MenuEntry.icon`; an unknown name renders nothing.
 */
export const ICONS: Record<string, string> = {
	menu: 'M4 6h16M4 12h16M4 18h16',
	close: 'M6 6l12 12M18 6L6 18',
	'chevron-start': 'M9 6l6 6-6 6', // points to the inline start in RTL (right)
	'chevron-end': 'M15 6l-6 6 6 6', // points to the inline end in RTL (left)
	'chevron-down': 'M6 9l6 6 6-6',
	check: 'M5 12.5l4.5 4.5L19 7.5',
	sun: 'M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10zM12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4',
	moon: 'M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5z',
	user: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21a8 8 0 0 1 16 0',
	calendar: 'M4 6h16v14H4zM4 10h16M8 3v4M16 3v4',
	alert: 'M12 3l10 18H2zM12 10v5M12 18v.01',
	info: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 11v6M12 7.5v.01',
	settings: 'M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M5 19l2-2M17 7l2-2',
	table: 'M3 5h18v14H3zM3 10h18M3 15h18M9 5v14',
	assistant: 'M4 5h16v11H9l-5 4zM8 10h.01M12 10h.01M16 10h.01',
	chart: 'M4 20V4M4 20h16M8 16v-4M12 16V8M16 16v-6',
	outbox: 'M4 13l2-8h12l2 8v6H4zM4 13h5l1 2h4l1-2h5M12 3v7M9 7l3 3 3-3',
	meter: 'M4 18a8 8 0 1 1 16 0M12 18l4-6',
	wallet: 'M3 7h16a2 2 0 0 1 2 2v9H3zM3 7l13-3v3M16 13h2',
	logout: 'M14 4h5v16h-5M10 8l-4 4 4 4M6 12h10',
	plus: 'M12 5v14M5 12h14',
	search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-4-4',
	empty: 'M4 7l8-4 8 4v10l-8 4-8-4zM4 7l8 4 8-4M12 11v10'
};
