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
	name: string;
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
