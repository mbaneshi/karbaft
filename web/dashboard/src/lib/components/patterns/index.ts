/**
 * Catalog patterns (FD-27): data-driven compositions of kit components that
 * take an entity description. Screens import from here.
 */
export { default as EntityForm } from './EntityForm.svelte';
export { default as ListDetail } from './ListDetail.svelte';
export { matches, page as localPage, select as localSelect } from './local';
export type * from './types';
export { default as Lesson } from './Lesson.svelte';
export { default as OnboardingChecklist } from './OnboardingChecklist.svelte';
export { default as LessonLinks } from './LessonLinks.svelte';
// `Conversation` is not here: it draws an answer's views, so it brings the whole tree with it,
// and this list goes with any page that takes one name from it. Import it by its own file.
