export type Locale = 'en' | 'hi' | 'mr';
export type ThemeChoice = 'system' | 'light' | 'dark' | 'saffron';
export type Role = 'admin' | 'member';

export interface Me {
	id: string;
	username: string;
	display_name: string;
	role: Role;
	locale: Locale;
	theme: ThemeChoice;
	avatar_color: string;
	household: string | null;
	currency: string;
}

export interface Member {
	id: string;
	username: string;
	display_name: string;
	avatar_color: string;
}

export interface AdminUser {
	id: string;
	username: string;
	display_name: string;
	role: Role;
	avatar_color: string;
	disabled: boolean;
	created_at: string;
	last_seen_at: string | null;
}

/** Money is always whole paise (100 = ₹1). */
export type Paise = number;

export type EntryKind = 'expense' | 'income';
/** "family" is shared by everyone; "personal" is only the owner's. */
export type Book = 'family' | 'personal';
export type PayMethod = 'cash' | 'upi' | 'card' | 'bank';

export interface Category {
	id: string;
	/** Built-in categories: a key translated by the app (cat.<key>). */
	key: string | null;
	/** Custom categories, and built-ins someone renamed. */
	name: string | null;
	/** A key of the icon set in lib/icons.ts. */
	icon: string;
	color: string;
	kind: EntryKind;
	hidden: boolean;
	sort: number;
}

export interface Entry {
	id: string;
	kind: EntryKind;
	book: Book;
	amount: Paise;
	category_id: string;
	/** YYYY-MM-DD */
	date: string;
	note: string | null;
	/** Who paid (family book); the owner for personal entries. */
	paid_by: string | null;
	method: PayMethod | null;
	created_by: string | null;
	created_at: string;
	updated_at: string;
}

/** What the add / edit form sends. */
export interface EntryInput {
	kind: EntryKind;
	book: Book;
	amount: Paise;
	category_id: string;
	date: string;
	note?: string | null;
	paid_by?: string | null;
	method?: PayMethod | null;
}

export interface Summary {
	month: string;
	expense: Paise;
	income: Paise;
	prev_expense: Paise;
	by_category: { category_id: string; kind: EntryKind; total: Paise; count: number }[];
	by_person: { user_id: string | null; total: Paise }[];
	by_day: { date: string; total: Paise }[];
}

export type BookFilter = 'all' | 'family' | 'personal';
