/**
 * `products.pins.test.ts`, unchanged, with the screens drawn from their documents.
 */
import { afterAll, beforeEach } from 'vitest';
import './products.pins.test';

beforeEach(() => localStorage.setItem('karb.screens.tree', '1'));
afterAll(() => localStorage.removeItem('karb.screens.tree'));
