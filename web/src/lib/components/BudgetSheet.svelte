<script lang="ts">
	// Sets a monthly budget for a category, or for all spending, in a book.
	import { Trash } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { activeCategories, catName, category, changed, view } from '$lib/data.svelte';
	import { amountInputValue, formatMoney, parseAmount } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Book, Budget } from '$lib/types';
	import { ALL_SPENDING } from '$lib/plan';
	import { confirmDialog } from '$lib/ui.svelte';
	import BookChoice from './BookChoice.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';

	let { budget = null, onclose }: { budget?: Budget | null; onclose: () => void } = $props();

	const start = untrack(() => budget);
	const editing = start !== null;
	const me = $derived(currentMe());

	let book = $state<Book>(start?.book ?? (view.book === 'personal' ? 'personal' : 'family'));
	/** '' means all spending. */
	let categoryId = $state<string>(start?.category_id ?? '');
	let amountText = $state(start ? amountInputValue(start.amount) : '');
	let saving = $state(false);
	let error = $state('');

	const amount = $derived(parseAmount(amountText));
	const choices = $derived(activeCategories('expense'));

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (amount === null) return void (error = t('entry.amountInvalid'));
		saving = true;
		try {
			await api.setBudget({ book, category_id: categoryId || null, amount, month: view.month });
			changed();
			toast(t('budget.saved'), 'success');
			onclose();
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!start) return;
		const ok = await confirmDialog({
			title: t('budget.removeTitle'),
			message: t('budget.removeConfirm'),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteBudget(start.id);
			changed();
			onclose();
		} catch (err) {
			reportError(err);
		}
	}
</script>

<Modal title={editing ? t('budget.editTitle') : t('budget.addTitle')} {onclose}>
	<form id="budget-form" class="space-y-5" onsubmit={save}>
		{#if editing && start}
			<div class="flex items-center gap-3">
				<CategoryIcon category={start.category_id ? category(start.category_id) : ALL_SPENDING} size={44} />
				<div class="min-w-0">
					<div class="font-semibold truncate">{start.category_id ? catName(category(start.category_id)) : t('budget.allSpending')}</div>
					<div class="text-sm text-muted">
						{start.book === 'family' ? t('book.family') : t('book.personal')} · {t('budget.spentSoFar', { amount: formatMoney(start.spent, me.currency) })}
					</div>
				</div>
			</div>
		{:else}
			<BookChoice bind:value={book} />
			<div>
				<label class="label" for="budget-category">{t('budget.for')}</label>
				<select id="budget-category" class="input" bind:value={categoryId}>
					<option value="">{t('budget.allSpending')}</option>
					{#each choices as c (c.id)}<option value={c.id}>{catName(c)}</option>{/each}
				</select>
			</div>
		{/if}

		<div>
			<label class="label" for="budget-amount">{t('budget.perMonth')}</label>
			<div class="flex items-center gap-2 rounded-2xl border-2 border-border focus-within:border-primary px-4 h-16">
				<span class="text-2xl font-semibold text-muted">₹</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					id="budget-amount"
					class="flex-1 min-w-0 bg-transparent text-3xl font-bold tabular-nums outline-none placeholder:text-muted/40"
					inputmode="decimal"
					autocomplete="off"
					placeholder="0"
					autofocus
					bind:value={amountText}
				/>
			</div>
			<p class="text-xs text-muted mt-1.5">{t('budget.hint')}</p>
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		{#if editing}
			<button class="btn-ghost text-danger mr-auto max-sm:order-last" onclick={remove}><Trash size={17} />{t('common.delete')}</button>
		{/if}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="budget-form" disabled={saving}>{t('common.save')}</button>
	{/snippet}
</Modal>
