<script lang="ts">
	import { Banknote, CreditCard, Landmark, Lock, QrCode, Trash, Users } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { send } from '$lib/outbox.svelte';
	import { reportError } from '$lib/actions';
	import { activeCategories, catName, category, changed, data, view } from '$lib/data.svelte';
	import { amountInputValue, formatMoney, parseAmount, today } from '$lib/format';
	import { uuid } from '$lib/id';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, session, toast } from '$lib/stores.svelte';
	import type { Book, Entry, EntryKind, PayMethod } from '$lib/types';
	import { confirmDialog, ui } from '$lib/ui.svelte';
	import Avatar from './Avatar.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';

	let { request }: { request: { kind: EntryKind; edit?: Entry; preset?: Partial<Entry> } } = $props();

	const me = $derived(currentMe());
	// The form edits a copy of what it was opened with.
	const start = untrack(() => request);
	const edit = start.edit;
	const base: Partial<Entry> = { ...start.preset, ...edit };

	function lastCategory(kind: EntryKind): string | undefined {
		try {
			const id = localStorage.getItem(`pennoly-last-cat-${kind}`) ?? undefined;
			return id && activeCategories(kind).some((c) => c.id === id) ? id : undefined;
		} catch {
			return undefined;
		}
	}

	let kind = $state<EntryKind>(base.kind ?? start.kind);
	let amountText = $state(base.amount ? amountInputValue(base.amount) : '');
	let categoryId = $state<string | undefined>(base.category_id ?? lastCategory(start.kind));
	let date = $state(base.date ?? today());
	let book = $state<Book>(base.book ?? (view.book === 'personal' ? 'personal' : 'family'));
	let paidBy = $state<string>(base.paid_by ?? untrack(() => currentMe().id));
	let method = $state<PayMethod | null>(base.method ?? null);
	let note = $state(base.note ?? '');
	let saving = $state(false);
	let error = $state('');

	const yesterday = (() => {
		const d = new Date();
		d.setDate(d.getDate() - 1);
		return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
	})();

	const choices = $derived(activeCategories(kind));
	// An entry being edited may use a category that is now hidden: keep it offered.
	const offered = $derived(
		categoryId && !choices.some((c) => c.id === categoryId) && category(categoryId)?.kind === kind
			? [category(categoryId)!, ...choices]
			: choices
	);
	const amount = $derived(parseAmount(amountText));

	function switchKind(k: EntryKind) {
		if (k === kind) return;
		kind = k;
		categoryId = lastCategory(k);
	}

	const methods: { id: PayMethod; label: () => string; icon: typeof Banknote }[] = [
		{ id: 'cash', label: () => t('method.cash'), icon: Banknote },
		{ id: 'upi', label: () => t('method.upi'), icon: QrCode },
		{ id: 'card', label: () => t('method.card'), icon: CreditCard },
		{ id: 'bank', label: () => t('method.bank'), icon: Landmark }
	];

	async function save(e?: SubmitEvent) {
		e?.preventDefault();
		error = '';
		if (amount === null) {
			error = t('entry.amountInvalid');
			return;
		}
		if (!categoryId) {
			error = t('entry.pickCategory');
			return;
		}
		saving = true;
		const id = edit?.id ?? uuid();
		try {
			const body = {
				kind,
				book,
				amount,
				category_id: categoryId,
				date,
				note: note.trim() || null,
				paid_by: book === 'family' ? paidBy : null,
				method
			};
			const label = `${formatMoney(amount, me.currency)} · ${catName(category(categoryId))}`;
			// Without a connection it waits on this phone and is sent later.
			const saved = await send<Entry>('PUT', `/entries/${id}`, body, label);
			try {
				localStorage.setItem(`pennoly-last-cat-${kind}`, categoryId);
			} catch {
				/* ignore */
			}
			changed();
			ui.entry = null;
			if (!saved) toast(t('offline.savedForLater', { what: label }), 'info');
			else if (edit) toast(t('entry.updated', { what: label }), 'success');
			else
				toast(t('entry.added', { what: label }), 'success', {
					label: t('common.undo'),
					run: () => api.deleteEntry(id).then(changed).catch(reportError)
				});
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!edit) return;
		const ok = await confirmDialog({
			title: t('entry.deleteTitle'),
			message: t('entry.deleteConfirm', { what: `${formatMoney(edit.amount, me.currency)} · ${catName(category(edit.category_id))}` }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			const done = await send('DELETE', `/entries/${edit.id}`, undefined, `${t('common.delete')}: ${formatMoney(edit.amount, me.currency)} · ${catName(category(edit.category_id))}`);
			changed();
			ui.entry = null;
			toast(done === null ? t('offline.savedForLater', { what: t('entry.deleted') }) : t('entry.deleted'), done === null ? 'info' : 'success');
		} catch (err) {
			reportError(err);
		}
	}
</script>

<Modal title={edit ? t('entry.editTitle') : kind === 'expense' ? t('entry.addExpense') : t('entry.addIncome')} size="lg" onclose={() => (ui.entry = null)}>
	<form id="entry-form" class="space-y-5" onsubmit={save}>
		<div class="grid grid-cols-2 gap-1 rounded-2xl bg-surface-2 p-1" role="radiogroup" aria-label={t('entry.kind')}>
			{#each [['expense', t('entry.expense')], ['income', t('entry.income')]] as [k, label] (k)}
				<button
					type="button"
					role="radio"
					aria-checked={kind === k}
					class="h-10 rounded-xl text-sm font-semibold transition-colors
						{kind === k ? (k === 'expense' ? 'bg-surface text-text shadow-sm' : 'bg-surface text-success shadow-sm') : 'text-muted'}"
					onclick={() => switchKind(k as EntryKind)}>{label}</button
				>
			{/each}
		</div>

		<div>
			<label class="sr-only" for="entry-amount">{t('entry.amount')}</label>
			<div class="flex items-center gap-2 rounded-2xl border-2 px-4 h-20 transition-colors
				{error && amount === null ? 'border-danger' : 'border-border focus-within:border-primary'}">
				<span class="text-3xl font-semibold text-muted">₹</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					id="entry-amount"
					class="flex-1 min-w-0 bg-transparent text-4xl font-bold tracking-tight tabular-nums outline-none placeholder:text-muted/40"
					inputmode="decimal"
					autocomplete="off"
					placeholder="0"
					autofocus={!edit}
					bind:value={amountText}
				/>
			</div>
		</div>

		<div>
			<span class="label">{t('entry.category')}</span>
			<div class="grid grid-cols-4 sm:grid-cols-6 gap-2" role="radiogroup" aria-label={t('entry.category')}>
				{#each offered as c (c.id)}
					<button
						type="button"
						role="radio"
						aria-checked={categoryId === c.id}
						class="flex flex-col items-center gap-1.5 rounded-2xl p-2 pt-2.5 border transition-colors min-w-0
							{categoryId === c.id ? 'border-primary bg-primary-soft' : 'border-transparent hover:bg-surface-2'}"
						onclick={() => (categoryId = c.id)}
					>
						<CategoryIcon category={c} size={38} />
						<span class="text-[0.72rem] leading-tight text-center line-clamp-2 break-words w-full">{catName(c)}</span>
					</button>
				{/each}
			</div>
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<span class="label">{t('entry.date')}</span>
				<div class="flex gap-2">
					<button type="button" class="chip {date === today() ? 'chip-on' : ''}" onclick={() => (date = today())}>{t('entry.today')}</button>
					<button type="button" class="chip {date === yesterday ? 'chip-on' : ''}" onclick={() => (date = yesterday)}>{t('entry.yesterday')}</button>
					<input class="input h-10 flex-1 min-w-0 text-sm" type="date" bind:value={date} required aria-label={t('entry.date')} />
				</div>
			</div>
			<div>
				<span class="label">{t('entry.book')}</span>
				<div class="grid grid-cols-2 gap-2">
					<button type="button" class="chip justify-center {book === 'family' ? 'chip-on' : ''}" onclick={() => (book = 'family')}>
						<Users size={15} />{t('book.family')}
					</button>
					<button type="button" class="chip justify-center {book === 'personal' ? 'chip-on' : ''}" onclick={() => (book = 'personal')}>
						<Lock size={15} />{t('book.personal')}
					</button>
				</div>
			</div>
		</div>

		{#if book === 'family' && data.members.length > 1}
			<div>
				<span class="label">{kind === 'expense' ? t('entry.paidBy') : t('entry.receivedBy')}</span>
				<div class="flex flex-wrap gap-2">
					{#each data.members as m (m.id)}
						<button type="button" class="chip pl-1.5 {paidBy === m.id ? 'chip-on' : ''}" onclick={() => (paidBy = m.id)}>
							<Avatar name={m.display_name} color={m.avatar_color} size={24} />{m.id === me.id ? t('entry.me') : m.display_name}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div>
			<span class="label">{t('entry.method')} <span class="text-muted font-normal">· {t('common.optional')}</span></span>
			<div class="flex flex-wrap gap-2">
				{#each methods as m (m.id)}
					<button type="button" class="chip {method === m.id ? 'chip-on' : ''}" aria-pressed={method === m.id} onclick={() => (method = method === m.id ? null : m.id)}>
						<m.icon size={15} />{m.label()}
					</button>
				{/each}
			</div>
		</div>

		<div>
			<label class="label" for="entry-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="entry-note" class="input" bind:value={note} maxlength="500" placeholder={t('entry.notePlaceholder')} />
		</div>

		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>

	{#snippet footer()}
		{#if edit}
			<button class="btn-ghost text-danger mr-auto max-sm:order-last" onclick={remove}><Trash size={17} />{t('common.delete')}</button>
		{/if}
		<button class="btn-ghost" onclick={() => (ui.entry = null)}>{t('common.cancel')}</button>
		<button class="btn-primary" form="entry-form" disabled={saving}>{t('common.save')}</button>
	{/snippet}
</Modal>
