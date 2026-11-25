// Data many screens share: categories, family members, which month and
// book are being looked at, and a signal that something changed.

import { api } from './api';
import { thisMonth, isMonth } from './format';
import { t, type MessageKey } from './i18n/index.svelte';
import type { BookFilter, Category, EntryKind, Member } from './types';

export const data = $state<{ categories: Category[]; members: Member[]; loaded: boolean }>({
	categories: [],
	members: [],
	loaded: false
});

/** Loads categories and members (once after sign-in, again after edits). */
export async function loadShared() {
	const [categories, members] = await Promise.all([api.categories(), api.members()]);
	data.categories = categories;
	data.members = members;
	data.loaded = true;
}

export function category(id: string): Category | undefined {
	return data.categories.find((c) => c.id === id);
}

/** A category's name in the reader's language. */
export function catName(c: Category | undefined): string {
	if (!c) return t('cat.unknown');
	return c.name ?? t(`cat.${c.key}` as MessageKey);
}

/** Categories offered in the add form: not hidden, in their order. */
export function activeCategories(kind: EntryKind): Category[] {
	return data.categories.filter((c) => c.kind === kind && !c.hidden).sort((a, b) => a.sort - b.sort);
}

export function member(id: string | null | undefined): Member | undefined {
	return id ? data.members.find((m) => m.id === id) : undefined;
}

// ---- what is being looked at --------------------------------------------------

function saved<T extends string>(key: string, fallback: T, ok: (v: string) => boolean): T {
	try {
		const v = localStorage.getItem(key);
		return v && ok(v) ? (v as T) : fallback;
	} catch {
		return fallback;
	}
}

export const view = $state<{ month: string; book: BookFilter }>({
	month: thisMonth(),
	book: saved<BookFilter>('pennoly-book', 'all', (v) => ['all', 'family', 'personal'].includes(v))
});

export function setBook(book: BookFilter) {
	view.book = book;
	try {
		localStorage.setItem('pennoly-book', book);
	} catch {
		/* ignore */
	}
}

export function setMonth(month: string) {
	if (isMonth(month)) view.month = month;
}

/** Bumped after an entry is added, changed or deleted; pages reload. */
export const changes = $state({ version: 0 });

export function changed() {
	changes.version++;
}

// ---- what needs attention -----------------------------------------------------

/** Bills overdue, due today or due soon this month (the badge on "Bills"). */
export const alerts = $state({ bills: 0 });

export async function refreshAlerts() {
	try {
		const due = await api.billsDue(thisMonth());
		alerts.bills = due.items.filter((i) => i.status === 'overdue' || i.status === 'today' || i.status === 'soon').length;
	} catch {
		/* the badge is a nicety */
	}
}
