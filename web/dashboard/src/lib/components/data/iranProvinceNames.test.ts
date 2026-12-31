import { expect, it } from 'vitest';
import { PROVINCE_NAMES } from './iranProvinceNames';
import { PROVINCES } from './iranProvinces';

it('the names alone are the names of the map', () => {
	expect(PROVINCE_NAMES).toEqual(Object.fromEntries(PROVINCES.map((p) => [p.code, p.name])));
});
