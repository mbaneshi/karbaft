import { beforeEach, describe, expect, it } from 'vitest';
import { themeFile } from '../../scripts/theme-file.mjs';

// The public site's own script (`<script data-site-chrome>` in the default
// theme), run here as a visitor's browser runs it.
const theme = themeFile('base.html');
const open = '<script data-site-chrome>';
const start = theme.indexOf(open) + open.length;
const script = theme.slice(start, theme.indexOf('</script>', start));

const MENU: [string, string][] = [
	['خانه', '/'],
	['تعرفه‌ها', '/#pricing'],
	['خدمات', '/services'],
	['بخشی از خدمات', '/services#part'],
	['بالای صفحه', '#top'],
	['تماس', '/contact']
];

/** The labels of the menu links marked as the current page when the visitor is at `path`. */
function currentAt(path: string): string[] {
	history.replaceState(null, '', path);
	document.body.innerHTML =
		'<nav class="site-nav"><a class="brand" href="/">سایت</a>' +
		MENU.map(([label, href]) => `<a href="${href}">${label}</a>`).join('') +
		'</nav>';
	new Function(script)();
	return [...document.querySelectorAll('.site-nav a[aria-current]')].map((a) => {
		expect(a.getAttribute('aria-current')).toBe('page');
		return a.textContent ?? '';
	});
}

describe('the current page in the site menu', () => {
	beforeEach(() => history.replaceState(null, '', '/'));

	it('reads the script from the theme', () => {
		expect(script).toContain('aria-current');
	});

	it('on the home page marks the plain home link and no link with a fragment', () => {
		expect(currentAt('/')).toEqual(['خانه']);
	});

	it('on an inner page marks the plain link to it and no link with a fragment', () => {
		expect(currentAt('/services')).toEqual(['خدمات']);
	});

	it('marks nothing with a fragment when the visitor arrived at one', () => {
		expect(currentAt('/#pricing')).toEqual(['خانه']);
		expect(currentAt('/services#part')).toEqual(['خدمات']);
	});

	it('marks no link on a page the menu does not have', () => {
		expect(currentAt('/blog')).toEqual([]);
	});
});
