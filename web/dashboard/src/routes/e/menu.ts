import { SECTION_IDS, type MenuDecl, type SectionId } from '$lib/menu';
import type { EntityInfo } from '$lib/types';

/**
 * The entity's menu icon and section come from its schema (`x-icon`,
 * `x-section`), so a new module needs no edit here; an entity that names
 * neither gets a folder under «محتوا».
 */
export function entityIcon(e: EntityInfo): string {
	const icon = e.schema?.['x-icon'];
	return typeof icon === 'string' && icon !== '' ? icon : 'folder';
}

export function entitySection(e: EntityInfo): SectionId {
	const s = e.schema?.['x-section'];
	return (SECTION_IDS as readonly string[]).includes(s ?? '') ? (s as SectionId) : 'content';
}

/**
 * One entry per enabled entity type, in module order. The schema may move it
 * (`x-menu-order`), fold it under «تنظیمات پیشرفته» (`x-menu-advanced`) or
 * keep it out of the menu when another screen shows it (`x-menu: false`).
 */
export const menu: MenuDecl = ({ entities }) =>
	entities
		.filter((e) => e.schema?.['x-menu'] !== false)
		.map((e) => {
			const order = e.schema?.['x-menu-order'];
			return {
				label: e.label_plural,
				href: `/e/${e.type}`,
				permission: `${e.type}:read`,
				icon: entityIcon(e),
				order: typeof order === 'number' ? order : 20,
				section: entitySection(e),
				...(e.schema?.['x-menu-advanced'] === true ? { advanced: true } : {})
			};
		});
