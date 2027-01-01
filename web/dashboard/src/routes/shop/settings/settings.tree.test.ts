/**
 * `settings.test.ts`, unchanged, with the screens drawn from their documents.
 */
import { afterAll, beforeEach } from 'vitest';
import './settings.test';

beforeEach(() => localStorage.setItem('karb.screens.tree', '1'));
afterAll(() => localStorage.removeItem('karb.screens.tree'));
