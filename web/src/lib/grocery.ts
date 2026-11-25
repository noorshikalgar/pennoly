// Shopping-list helpers: store sections, units, a catalogue of everyday
// Indian groceries, reading "2 kg onions", and the message for the shop.

import { t, type MessageKey } from './i18n/index.svelte';
import type { ListItem, Section, Unit } from './types';

export const SECTIONS: { id: Section; icon: string; color: string }[] = [
	{ id: 'vegetables', icon: 'carrot', color: '#16a34a' },
	{ id: 'fruits', icon: 'apple', color: '#dc2626' },
	{ id: 'dairy', icon: 'milk', color: '#0284c7' },
	{ id: 'grains', icon: 'sprout', color: '#ca8a04' },
	{ id: 'pulses', icon: 'package', color: '#ea580c' },
	{ id: 'spices', icon: 'flame', color: '#b91c1c' },
	{ id: 'bakery', icon: 'cake', color: '#a16207' },
	{ id: 'snacks', icon: 'coffee', color: '#9333ea' },
	{ id: 'beverages', icon: 'droplets', color: '#0891b2' },
	{ id: 'frozen', icon: 'sparkles', color: '#2563eb' },
	{ id: 'cleaning', icon: 'sparkles', color: '#0d9488' },
	{ id: 'personal_care', icon: 'heart', color: '#db2777' },
	{ id: 'baby', icon: 'baby', color: '#f472b6' },
	{ id: 'pooja', icon: 'flower', color: '#f59e0b' },
	{ id: 'other', icon: 'basket', color: '#64748b' }
];

export const UNITS: Unit[] = ['kg', 'g', 'l', 'ml', 'pc', 'pack', 'dozen', 'box', 'bottle'];

export function sectionName(id: Section): string {
	return t(`section.${id}` as MessageKey);
}

export function sectionStyle(id: Section) {
	return SECTIONS.find((s) => s.id === id) ?? SECTIONS[SECTIONS.length - 1];
}

export function unitName(u: Unit): string {
	return t(`unit.${u}` as MessageKey);
}

/** "2 kg", "1.5 l", "6 pcs", or "" with no quantity. */
export function formatQty(qty: number | null, unit: Unit | null): string {
	if (qty === null) return unit ? unitName(unit) : '';
	const n = Number.isInteger(qty) ? String(qty) : String(Math.round(qty * 1000) / 1000);
	return unit ? `${n} ${unitName(unit)}` : `× ${n}`;
}

// ---- catalogue --------------------------------------------------------------------

export interface CatalogItem {
	id: string;
	section: Section;
	unit: Unit | null;
	qty: number | null;
}

const c = (id: string, section: Section, qty: number | null, unit: Unit | null): CatalogItem => ({ id, section, qty, unit });

/** Everyday groceries; names come from groc.<id>. */
export const CATALOG: CatalogItem[] = [
	c('onion', 'vegetables', 2, 'kg'),
	c('potato', 'vegetables', 2, 'kg'),
	c('tomato', 'vegetables', 1, 'kg'),
	c('ginger', 'vegetables', 250, 'g'),
	c('garlic', 'vegetables', 250, 'g'),
	c('green_chilli', 'vegetables', 100, 'g'),
	c('coriander', 'vegetables', 1, 'pc'),
	c('lemon', 'vegetables', 6, 'pc'),
	c('spinach', 'vegetables', 1, 'pc'),
	c('cauliflower', 'vegetables', 1, 'pc'),
	c('cabbage', 'vegetables', 1, 'pc'),
	c('bhindi', 'vegetables', 500, 'g'),
	c('carrot', 'vegetables', 500, 'g'),
	c('cucumber', 'vegetables', 500, 'g'),
	c('banana', 'fruits', 1, 'dozen'),
	c('apple', 'fruits', 1, 'kg'),
	c('orange', 'fruits', 1, 'kg'),
	c('papaya', 'fruits', 1, 'pc'),
	c('grapes', 'fruits', 500, 'g'),
	c('milk', 'dairy', 1, 'l'),
	c('curd', 'dairy', 500, 'g'),
	c('paneer', 'dairy', 200, 'g'),
	c('butter', 'dairy', 100, 'g'),
	c('cheese', 'dairy', 1, 'pack'),
	c('eggs', 'dairy', 1, 'dozen'),
	c('atta', 'grains', 10, 'kg'),
	c('rice', 'grains', 5, 'kg'),
	c('poha', 'grains', 1, 'kg'),
	c('rava', 'grains', 1, 'kg'),
	c('besan', 'grains', 1, 'kg'),
	c('maida', 'grains', 1, 'kg'),
	c('jowar', 'grains', 2, 'kg'),
	c('toor_dal', 'pulses', 1, 'kg'),
	c('moong_dal', 'pulses', 1, 'kg'),
	c('chana_dal', 'pulses', 1, 'kg'),
	c('masoor_dal', 'pulses', 1, 'kg'),
	c('urad_dal', 'pulses', 500, 'g'),
	c('rajma', 'pulses', 500, 'g'),
	c('kabuli_chana', 'pulses', 500, 'g'),
	c('oil', 'spices', 5, 'l'),
	c('ghee', 'spices', 1, 'l'),
	c('sugar', 'spices', 2, 'kg'),
	c('salt', 'spices', 1, 'kg'),
	c('jaggery', 'spices', 1, 'kg'),
	c('tea', 'spices', 500, 'g'),
	c('coffee', 'spices', 200, 'g'),
	c('turmeric', 'spices', 200, 'g'),
	c('chilli_powder', 'spices', 200, 'g'),
	c('coriander_powder', 'spices', 200, 'g'),
	c('garam_masala', 'spices', 1, 'pack'),
	c('mustard_seeds', 'spices', 100, 'g'),
	c('cumin', 'spices', 100, 'g'),
	c('bread', 'bakery', 1, 'pack'),
	c('pav', 'bakery', 1, 'pack'),
	c('biscuits', 'bakery', 2, 'pack'),
	c('namkeen', 'snacks', 1, 'pack'),
	c('chips', 'snacks', 2, 'pack'),
	c('dry_fruits', 'snacks', 250, 'g'),
	c('juice', 'beverages', 1, 'l'),
	c('soft_drink', 'beverages', 1, 'bottle'),
	c('detergent', 'cleaning', 1, 'kg'),
	c('dishwash', 'cleaning', 1, 'bottle'),
	c('floor_cleaner', 'cleaning', 1, 'bottle'),
	c('toilet_cleaner', 'cleaning', 1, 'bottle'),
	c('garbage_bags', 'cleaning', 1, 'pack'),
	c('soap', 'personal_care', 4, 'pc'),
	c('shampoo', 'personal_care', 1, 'bottle'),
	c('toothpaste', 'personal_care', 1, 'pc'),
	c('hair_oil', 'personal_care', 1, 'bottle'),
	c('diapers', 'baby', 1, 'pack'),
	c('agarbatti', 'pooja', 1, 'pack'),
	c('camphor', 'pooja', 1, 'pack'),
	c('flowers', 'pooja', 1, 'pc')
];

export function catalogName(item: CatalogItem): string {
	return t(`groc.${item.id}` as MessageKey);
}

// ---- typing an item -------------------------------------------------------------------

const UNIT_WORDS: Record<string, Unit> = {
	kg: 'kg', kgs: 'kg', kilo: 'kg', kilos: 'kg', 'किलो': 'kg',
	g: 'g', gm: 'g', gms: 'g', gram: 'g', grams: 'g', 'ग्राम': 'g',
	l: 'l', ltr: 'l', litre: 'l', liter: 'l', litres: 'l', 'लीटर': 'l', 'लिटर': 'l',
	ml: 'ml',
	pc: 'pc', pcs: 'pc', piece: 'pc', pieces: 'pc', nos: 'pc', no: 'pc',
	pack: 'pack', packs: 'pack', packet: 'pack', packets: 'pack', pkt: 'pack', 'पैकेट': 'pack', 'पाकीट': 'pack',
	dozen: 'dozen', dz: 'dozen', 'दर्जन': 'dozen', 'डझन': 'dozen',
	box: 'box', boxes: 'box',
	bottle: 'bottle', bottles: 'bottle', btl: 'bottle'
};

/** Western digits for Devanagari ones (२ → 2). */
function digits(s: string): string {
	return s.replace(/[०-९]/g, (d) => String(d.charCodeAt(0) - 0x0966));
}

const NUM = String.raw`(\d+(?:[.,]\d+)?|\.\d+)`;

/**
 * Reads "2 kg onions", "onions 2kg", "milk x4" or just "onions".
 * The quantity and unit may come first or last.
 */
export function parseItemText(raw: string): { name: string; qty: number | null; unit: Unit | null } {
	const text = digits(raw).replace(/\s+/g, ' ').trim();
	const unitOf = (w: string | undefined) => (w ? UNIT_WORDS[w.toLowerCase()] ?? null : null);
	const num = (s: string) => Number(s.replace(',', '.'));
	let m = text.match(new RegExp(`^${NUM}\\s*([^\\s\\d]+)?\\s+(.+)$`, 'u'));
	if (m) {
		const unit = unitOf(m[2]);
		if (unit || !m[2]) return { name: m[3].trim(), qty: num(m[1]), unit };
		// "2 onions": the word after the number is the name.
		return { name: `${m[2]} ${m[3]}`.trim(), qty: num(m[1]), unit: null };
	}
	m = text.match(new RegExp(`^(.+?)\\s*(?:x|×|\\*)?\\s*${NUM}\\s*([^\\s\\d]+)?$`, 'iu'));
	if (m && m[1].trim()) {
		const unit = unitOf(m[3]);
		if (unit || !m[3]) return { name: m[1].replace(/[\s\-–:]+$/, '').trim(), qty: num(m[2]), unit };
	}
	return { name: text, qty: null, unit: null };
}

// ---- the message for the shop -----------------------------------------------------------

export function sortedSections(items: ListItem[]): { section: Section; items: ListItem[] }[] {
	const order = SECTIONS.map((s) => s.id);
	const groups = new Map<Section, ListItem[]>();
	for (const item of items) {
		const list = groups.get(item.section) ?? [];
		list.push(item);
		groups.set(item.section, list);
	}
	return [...groups.entries()].sort((a, b) => order.indexOf(a[0]) - order.indexOf(b[0])).map(([section, items]) => ({ section, items }));
}

/** A tidy WhatsApp message: bold title, items by section. */
export function shopMessage(opts: {
	title: string;
	household: string;
	items: ListItem[];
	withPrices: boolean;
	formatPrice: (paise: number) => string;
}): string {
	const lines = [`🛒 *${opts.title}*`];
	if (opts.household) lines.push(opts.household);
	for (const group of sortedSections(opts.items)) {
		lines.push('', `*${sectionName(group.section)}*`);
		for (const item of group.items) {
			const qty = formatQty(item.qty, item.unit);
			let line = `• ${item.name}${qty ? ` – ${qty}` : ''}`;
			if (item.note) line += ` (${item.note})`;
			if (opts.withPrices && item.price) line += ` · ${opts.formatPrice(item.price)}`;
			lines.push(line);
		}
	}
	lines.push('', t('lists.messageFooter', { n: opts.items.length }));
	return lines.join('\n');
}

/** wa.me opens WhatsApp (app or web) with the text ready; with a number, in that chat. */
export function whatsappUrl(phone: string | null, text: string): string {
	return `https://wa.me/${phone ?? ''}?text=${encodeURIComponent(text)}`;
}
