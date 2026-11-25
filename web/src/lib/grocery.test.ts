import { describe, expect, it } from 'vitest';
import { formatQty, parseItemText, shopMessage, sortedSections, whatsappUrl } from './grocery';
import type { ListItem } from './types';

describe('parseItemText', () => {
	it('reads the quantity and unit first or last', () => {
		expect(parseItemText('2 kg onions')).toEqual({ name: 'onions', qty: 2, unit: 'kg' });
		expect(parseItemText('2kg onions')).toEqual({ name: 'onions', qty: 2, unit: 'kg' });
		expect(parseItemText('onions 2kg')).toEqual({ name: 'onions', qty: 2, unit: 'kg' });
		expect(parseItemText('Milk 1.5 l')).toEqual({ name: 'Milk', qty: 1.5, unit: 'l' });
		expect(parseItemText('Vim bar 500 gm')).toEqual({ name: 'Vim bar', qty: 500, unit: 'g' });
		expect(parseItemText('eggs 1 dozen')).toEqual({ name: 'eggs', qty: 1, unit: 'dozen' });
	});

	it('takes a bare number as a count', () => {
		expect(parseItemText('6 bananas')).toEqual({ name: 'bananas', qty: 6, unit: null });
		expect(parseItemText('2 green chillies')).toEqual({ name: 'green chillies', qty: 2, unit: null });
		expect(parseItemText('soap x4')).toEqual({ name: 'soap', qty: 4, unit: null });
		expect(parseItemText('Rice 5')).toEqual({ name: 'Rice', qty: 5, unit: null });
	});

	it('understands Hindi and Marathi units and digits', () => {
		expect(parseItemText('२ किलो प्याज़')).toEqual({ name: 'प्याज़', qty: 2, unit: 'kg' });
		expect(parseItemText('दूध 2 लिटर')).toEqual({ name: 'दूध', qty: 2, unit: 'l' });
		expect(parseItemText('केळी 1 डझन')).toEqual({ name: 'केळी', qty: 1, unit: 'dozen' });
	});

	it('leaves names with digits in them alone', () => {
		expect(parseItemText('7up')).toEqual({ name: '7up', qty: null, unit: null });
		expect(parseItemText('A4 paper')).toEqual({ name: 'A4 paper', qty: null, unit: null });
		expect(parseItemText('  Atta  ')).toEqual({ name: 'Atta', qty: null, unit: null });
	});
});

const item = (over: Partial<ListItem>): ListItem => ({
	id: 'x',
	name: 'Item',
	qty: null,
	unit: null,
	section: 'other',
	price: null,
	note: null,
	checked: false,
	sort: 0,
	created_by: null,
	updated_at: 0,
	...over
});

describe('the message for the shop', () => {
	const items = [
		item({ name: 'Milk', qty: 4, unit: 'l', section: 'dairy' }),
		item({ name: 'Onion', qty: 2, unit: 'kg', section: 'vegetables', price: 8000 }),
		item({ name: 'Matchbox', section: 'other' }),
		item({ name: 'Tomato', qty: 1, unit: 'kg', section: 'vegetables', note: 'ripe' })
	];

	it('groups by store section in shop order', () => {
		expect(sortedSections(items).map((g) => g.section)).toEqual(['vegetables', 'dairy', 'other']);
	});

	it('is a tidy WhatsApp message', () => {
		const text = shopMessage({ title: 'November groceries', household: 'Kulkarni family', items, withPrices: true, formatPrice: (p) => `₹${p / 100}` });
		const lines = text.split('\n');
		expect(lines[0]).toBe('🛒 *November groceries*');
		expect(lines[1]).toBe('Kulkarni family');
		expect(text).toContain('• Onion – 2 kg · ₹80');
		expect(text).toContain('• Tomato – 1 kg (ripe)');
		expect(text).toContain('• Matchbox\n');
		expect(text.indexOf('Onion')).toBeLessThan(text.indexOf('Milk'));
	});

	it('leaves prices out unless asked', () => {
		const text = shopMessage({ title: 'T', household: '', items, withPrices: false, formatPrice: () => 'PRICE' });
		expect(text).not.toContain('PRICE');
	});

	it('links straight to the chat, with the text encoded', () => {
		expect(whatsappUrl('919876543210', 'a & b\nc')).toBe('https://wa.me/919876543210?text=a%20%26%20b%0Ac');
		expect(whatsappUrl(null, 'hi')).toBe('https://wa.me/?text=hi');
	});

	it('formats quantities', () => {
		expect(formatQty(null, null)).toBe('');
		expect(formatQty(1.5, 'kg')).toBe('1.5 kg');
		expect(formatQty(3, null)).toBe('× 3');
		expect(formatQty(0.3333333, 'l')).toBe('0.333 l');
	});
});
