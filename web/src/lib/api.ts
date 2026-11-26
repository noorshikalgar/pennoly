import type {
	AdminUser,
	Bill,
	BillInput,
	Book,
	BookFilter,
	BackupFile,
	BackupInfo,
	Budget,
	BudgetList,
	Category,
	DueList,
	Entry,
	EntryInput,
	EntryKind,
	Forecast,
	ItemInput,
	ListItem,
	ListWithItems,
	Merchant,
	ShoppingList,
	Suggestion,
	Me,
	Member,
	Plan,
	Progress,
	PlanInput,
	SpendInput,
	Summary,
	YearReport
} from './types';

export class ApiError extends Error {
	constructor(
		public status: number,
		public code: string,
		message: string
	) {
		super(message);
	}
}

export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
	const res = await fetch(`/api${path}`, {
		method,
		headers: body !== undefined ? { 'content-type': 'application/json' } : undefined,
		body: body !== undefined ? JSON.stringify(body) : undefined,
		credentials: 'same-origin'
	});
	if (!res.ok) {
		let code = 'error';
		let message = res.statusText;
		try {
			const data = await res.json();
			code = data.error ?? code;
			message = data.message ?? message;
		} catch {
			/* not JSON */
		}
		throw new ApiError(res.status, code, message);
	}
	return res.status === 204 ? (undefined as T) : res.json();
}

export const get = <T>(p: string) => request<T>('GET', p);
export const post = <T>(p: string, b?: unknown) => request<T>('POST', p, b ?? {});
export const patch = <T>(p: string, b: unknown) => request<T>('PATCH', p, b);
export const put = <T>(p: string, b?: unknown) => request<T>('PUT', p, b ?? {});
export const del = <T>(p: string) => request<T>('DELETE', p);

export const api = {
	setupStatus: () => get<{ needs_setup: boolean; version: string }>('/setup'),
	setup: (b: { username: string; display_name: string; password: string; locale: string; household?: string }) =>
		post<Me>('/setup', b),
	login: (username: string, password: string) => post<Me>('/auth/login', { username, password }),
	logout: () => post('/auth/logout'),
	me: () => get<Me>('/me'),
	updateMe: (b: Partial<Pick<Me, 'display_name' | 'locale' | 'theme' | 'tour_seen' | 'checklist_hidden'>>) => patch<Me>('/me', b),
	progress: () => get<Progress>('/me/progress'),
	changePassword: (current: string, next: string) => post('/me/password', { current, new: next }),
	members: () => get<Member[]>('/members'),

	adminUsers: () => get<AdminUser[]>('/admin/users'),
	adminCreate: (b: { username: string; display_name: string; password: string; role: string; locale?: string }) =>
		post<AdminUser>('/admin/users', b),
	adminUpdate: (id: string, b: Record<string, unknown>) => patch<AdminUser>(`/admin/users/${id}`, b),
	adminDelete: (id: string) => del(`/admin/users/${id}`),
	adminSettings: (b: { household?: string }) => patch('/admin/settings', b),

	categories: () => get<Category[]>('/categories'),
	createCategory: (b: { kind: EntryKind; name: string; icon: string; color: string }) => post<Category>('/categories', b),
	updateCategory: (id: string, b: Partial<{ name: string; icon: string; color: string; hidden: boolean }>) =>
		patch<Category>(`/categories/${id}`, b),
	deleteCategory: (id: string) => del(`/categories/${id}`),

	entries: (q: { month: string; book?: BookFilter; kind?: EntryKind; category?: string; paid_by?: string; q?: string; limit?: number }) =>
		get<Entry[]>(`/entries?${query(q)}`),
	entry: (id: string) => get<Entry>(`/entries/${id}`),
	saveEntry: (id: string, b: EntryInput) => put<Entry>(`/entries/${id}`, b),
	deleteEntry: (id: string) => del(`/entries/${id}`),
	summary: (month: string, book: BookFilter = 'all') => get<Summary>(`/summary?${query({ month, book })}`),

	bills: () => get<Bill[]>('/bills'),
	billsDue: (month: string) => get<DueList>(`/bills/due?${query({ month })}`),
	createBill: (b: BillInput) => post<Bill>('/bills', b),
	updateBill: (id: string, b: BillInput) => put<Bill>(`/bills/${id}`, b),
	deleteBill: (id: string) => del(`/bills/${id}`),
	payBill: (id: string, month: string, b: { amount: number; date?: string; method?: string | null; paid_by?: string | null; note?: string | null; entry_id?: string }) =>
		put<{ ok: boolean; entry_id: string }>(`/bills/${id}/payments/${month}`, b),
	unpayBill: (id: string, month: string) => del(`/bills/${id}/payments/${month}`),
	skipBill: (id: string, month: string) => put(`/bills/${id}/skips/${month}`),
	unskipBill: (id: string, month: string) => del(`/bills/${id}/skips/${month}`),

	budgets: (month: string, book: BookFilter) => get<BudgetList>(`/budgets?${query({ month, book })}`),
	setBudget: (b: { book: Book; category_id: string | null; amount: number; month: string }) => put<Budget>('/budgets', b),
	deleteBudget: (id: string) => del(`/budgets/${id}`),

	plans: () => get<Plan[]>('/planned'),
	createPlan: (b: PlanInput) => post<Plan>('/planned', b),
	updatePlan: (id: string, b: PlanInput) => put<Plan>(`/planned/${id}`, b),
	deletePlan: (id: string) => del(`/planned/${id}`),
	recordPlan: (id: string, b: SpendInput) => put<Plan>(`/planned/${id}/record`, b),
	unrecordPlan: (id: string) => del(`/planned/${id}/record`),

	forecast: (months: number, book: BookFilter) => get<Forecast>(`/forecast?${query({ months, book })}`),

	merchants: () => get<Merchant[]>('/merchants'),
	createMerchant: (b: { name: string; phone: string | null; note: string | null }) => post<Merchant>('/merchants', b),
	updateMerchant: (id: string, b: { name: string; phone: string | null; note: string | null }) => put<Merchant>(`/merchants/${id}`, b),
	deleteMerchant: (id: string) => del(`/merchants/${id}`),

	lists: () => get<ShoppingList[]>('/lists'),
	list: (id: string) => get<ListWithItems>(`/lists/${id}`),
	createList: (b: { name: string; month: string | null; merchant_id: string | null; copy_from?: string | null }) =>
		post<ListWithItems>('/lists', b),
	updateList: (id: string, b: { name: string; month: string | null; merchant_id: string | null }) => put<ListWithItems>(`/lists/${id}`, b),
	deleteList: (id: string) => del(`/lists/${id}`),
	putItem: (list: string, id: string, b: ItemInput) => put<ListItem>(`/lists/${list}/items/${id}`, b),
	checkItem: (list: string, id: string, checked: boolean) => put(`/lists/${list}/items/${id}/check`, { checked }),
	deleteItem: (list: string, id: string) => del(`/lists/${list}/items/${id}`),
	uncheckAll: (id: string) => post<ListWithItems>(`/lists/${id}/uncheck`),
	listDone: (id: string, b: SpendInput & { category_id?: string | null }) => put<ListWithItems>(`/lists/${id}/done`, b),
	listUndone: (id: string) => del(`/lists/${id}/done`),
	suggestions: () => get<Suggestion[]>('/lists/suggestions'),

	yearReport: (year: number, book: BookFilter) => get<YearReport>(`/reports/year?${query({ year, book })}`),
	/** A link that downloads entries as CSV. */
	exportUrl: (from: string, to: string, book: BookFilter) => `/api/export/entries.csv?${query({ from, to, book })}`,

	backups: () => get<BackupInfo>('/admin/backups'),
	backupNow: () => post<BackupFile>('/admin/backups'),
	backupUrl: (name: string) => `/api/admin/backups/${encodeURIComponent(name)}`
};

/** A query string from the defined values of an object. */
export function query(params: Record<string, string | number | undefined | null>): string {
	const q = new URLSearchParams();
	for (const [k, v] of Object.entries(params)) if (v !== undefined && v !== null && v !== '') q.set(k, String(v));
	return q.toString();
}
