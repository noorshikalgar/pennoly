// Bill helpers: quick templates and a readable schedule.

import { data } from './data.svelte';
import { INTL_LOCALE, i18n, t, type MessageKey } from './i18n/index.svelte';
import type { Bill, BillStatus } from './types';

export interface BillTemplate {
	id: string;
	/** Built-in category key. */
	category: string;
	every: number;
	day: number;
	variable: boolean;
}

/** Common household bills; names come from billTpl.<id>. */
export const BILL_TEMPLATES: BillTemplate[] = [
	{ id: 'electricity', category: 'electricity', every: 1, day: 10, variable: true },
	{ id: 'rent', category: 'rent', every: 1, day: 5, variable: false },
	{ id: 'internet', category: 'internet', every: 1, day: 5, variable: false },
	{ id: 'mobile', category: 'mobile', every: 1, day: 1, variable: false },
	{ id: 'tv', category: 'tv', every: 1, day: 1, variable: false },
	{ id: 'water', category: 'water', every: 1, day: 15, variable: true },
	{ id: 'gas', category: 'gas', every: 1, day: 20, variable: true },
	{ id: 'maid', category: 'household', every: 1, day: 1, variable: false },
	{ id: 'school', category: 'education', every: 3, day: 10, variable: false },
	{ id: 'insurance', category: 'insurance', every: 12, day: 1, variable: false },
	{ id: 'emi', category: 'emi', every: 1, day: 5, variable: false }
];

export function templateCategoryId(tpl: BillTemplate): string | undefined {
	return data.categories.find((c) => c.key === tpl.category)?.id;
}

/** "Every month on the 5th", "Every 3 months on the 10th", "Every year in April". */
export function scheduleText(b: Pick<Bill, 'every_months' | 'due_day' | 'start_month'>): string {
	const day = String(b.due_day);
	if (b.every_months === 1) return t('bills.everyMonth', { day });
	if (b.every_months === 12) {
		const [y, m] = b.start_month.split('-').map(Number);
		const month = new Intl.DateTimeFormat(INTL_LOCALE[i18n.locale], { month: 'long' }).format(new Date(y, m - 1, 1));
		return t('bills.everyYear', { month, day });
	}
	return t('bills.everyN', { n: b.every_months, day });
}

export const FREQUENCIES: { every: number; label: MessageKey }[] = [
	{ every: 1, label: 'bills.freqMonthly' },
	{ every: 2, label: 'bills.freq2' },
	{ every: 3, label: 'bills.freqQuarterly' },
	{ every: 6, label: 'bills.freqHalfYearly' },
	{ every: 12, label: 'bills.freqYearly' }
];

export const STATUS_STYLE: Record<BillStatus, string> = {
	overdue: 'bg-danger-soft text-danger',
	today: 'bg-warning-soft text-warning',
	soon: 'bg-warning-soft text-warning',
	upcoming: 'bg-surface-2 text-muted',
	paid: 'bg-success-soft text-success',
	skipped: 'bg-surface-2 text-muted'
};
