// Planning helpers: plan ideas and how far a budget has gone.

import { data } from './data.svelte';

export interface PlanTemplate {
	id: string;
	/** Built-in category key. */
	category: string;
}

/** Costs families plan for; names come from planTpl.<id>. */
export const PLAN_TEMPLATES: PlanTemplate[] = [
	{ id: 'festival', category: 'shopping' },
	{ id: 'trip', category: 'travel' },
	{ id: 'admission', category: 'education' },
	{ id: 'insurance', category: 'insurance' },
	{ id: 'birthday', category: 'gifts' },
	{ id: 'wedding', category: 'gifts' },
	{ id: 'repairs', category: 'household' },
	{ id: 'gadget', category: 'shopping' },
	{ id: 'medical', category: 'medical' }
];

export function planCategoryId(tpl: PlanTemplate): string | undefined {
	return data.categories.find((c) => c.key === tpl.category)?.id;
}

export type BudgetLevel = 'ok' | 'near' | 'over';

/** Near from 80% spent; over once spending passes the budget. */
export function budgetLevel(spent: number, amount: number): BudgetLevel {
	if (spent > amount) return 'over';
	if (spent >= amount * 0.8) return 'near';
	return 'ok';
}

export const LEVEL_BAR: Record<BudgetLevel, string> = {
	ok: 'bg-primary',
	near: 'bg-warning',
	over: 'bg-danger'
};

export const LEVEL_TEXT: Record<BudgetLevel, string> = {
	ok: 'text-muted',
	near: 'text-warning',
	over: 'text-danger font-medium'
};

/** The look of an "all spending" budget, in place of a category. */
export const ALL_SPENDING = { icon: 'wallet', color: '#4f46e5' } as const;
