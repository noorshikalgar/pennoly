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
	/** Set when this entry paid a bill. */
	bill_id: string | null;
	bill_month: string | null;
	/** The plan this entry recorded. */
	planned_id: string | null;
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

export interface Bill {
	id: string;
	name: string;
	book: Book;
	category_id: string;
	amount: Paise;
	/** The amount changes every time (electricity, water). */
	variable: boolean;
	every_months: number;
	due_day: number;
	start_month: string;
	end_month: string | null;
	paid_by: string | null;
	method: PayMethod | null;
	note: string | null;
	remind_days: number;
	active: boolean;
	next_due: string | null;
	created_at: string;
	updated_at: string;
}

export type BillInput = Omit<Bill, 'id' | 'next_due' | 'created_at' | 'updated_at'>;

export type BillStatus = 'paid' | 'skipped' | 'overdue' | 'today' | 'soon' | 'upcoming';

export interface Occurrence {
	bill: Bill;
	month: string;
	due_date: string;
	status: BillStatus;
	entry_id: string | null;
	paid_amount: Paise | null;
	paid_on: string | null;
}

export interface DueList {
	month: string;
	items: Occurrence[];
	due_total: Paise;
	paid_total: Paise;
}

// ---- Planning -------------------------------------------------------------

export interface Budget {
	id: string;
	book: Book;
	/** null: all spending in the book. */
	category_id: string | null;
	amount: number;
	spent: number;
}

export interface BudgetList {
	month: string;
	items: Budget[];
}

export interface Plan {
	id: string;
	name: string;
	book: Book;
	category_id: string;
	amount: number;
	month: string;
	note: string | null;
	entry_id: string | null;
	spent: number | null;
	spent_on: string | null;
	created_at: string;
	updated_at: string;
}

export interface PlanInput {
	name: string;
	book: Book;
	category_id: string;
	amount: number;
	month: string;
	note: string | null;
}

export interface Expected {
	kind: 'bill' | 'plan';
	id: string;
	name: string;
	category_id: string;
	amount: number;
}

export interface MonthForecast {
	month: string;
	spent: number;
	usual: number;
	bills: number;
	planned: number;
	total: number;
	income: number;
	items: Expected[];
}

export interface Forecast {
	basis_months: number;
	usual: number;
	income: number;
	months: MonthForecast[];
}

/** What spending a plan records, like paying a bill. */
export interface SpendInput {
	amount: number;
	date: string;
	method: PayMethod | null;
	paid_by: string | null;
	note: string | null;
	entry_id: string;
}
