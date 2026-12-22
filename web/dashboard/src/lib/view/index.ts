/** Dashboard views (UI primitives stage 6b-1): one renderer for a view tree. */
export { default as ViewTree } from './ViewTree.svelte';
export { default as ViewStack } from './ViewStack.svelte';
export { default as ViewGrid } from './ViewGrid.svelte';
export { VIEWS, type ViewRenderer } from './registry';
export { bazdidItem, givenReads, type Item, type ReadProvider, type RecordsSource } from './reads';
export { apiReads } from './apiReads';
export { galleryReads } from './galleryReads';
export { default as AnswerView } from './AnswerView.svelte';
