/**
 * `readonly.test.ts`, unchanged, with the screens drawn from their documents.
 * The closed days have a list of their own there: `closed/document.test.ts` holds it.
 */
import { afterAll, beforeEach, vi } from 'vitest';
import './readonly.test';

vi.mock('./closed/+page.svelte', () => import('./closed/ClosedDays.svelte'));

beforeEach(() => localStorage.setItem('karb.screens.tree', '1'));
afterAll(() => localStorage.removeItem('karb.screens.tree'));
