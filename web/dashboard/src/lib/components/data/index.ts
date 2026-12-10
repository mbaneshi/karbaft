/**
 * The dashboard kit's data components (spec 2026-12-08 Part 2, FD-27
 * catalog entries). Screens import from here; each component has its
 * description next to it in `<Component>.catalog.ts`.
 */

export { default as BarChart } from './BarChart.svelte';
export { default as DataTable } from './DataTable.svelte';
export { default as DonutChart } from './DonutChart.svelte';
export { default as HistoryDiff } from './HistoryDiff.svelte';
export { default as IranMap } from './IranMap.svelte';
export { default as JsonView } from './JsonView.svelte';
export { default as LineChart } from './LineChart.svelte';
export { default as RevealCell } from './RevealCell.svelte';
export { default as Sparkline } from './Sparkline.svelte';
export { default as StackedBarChart } from './StackedBarChart.svelte';
export { default as WorldMap } from './WorldMap.svelte';
export { default as StatCard } from './StatCard.svelte';
export { diffCells, type Change } from './diff';
export { formatValue, type ValueFormat } from './format';
export { fromDaftar, toBrowseQuery, type Loader, type TableColumn, type TablePage, type TableQuery } from './table';
export type { Point, Rank, Series, StackSeries } from './types';
