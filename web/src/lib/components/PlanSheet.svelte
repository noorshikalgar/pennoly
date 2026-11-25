<script lang="ts">
	// Adds or changes a planned expense: what, how much, which month.
	import { Trash } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { activeCategories, catName, category, changed, data, view } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, shiftMonth, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import { PLAN_TEMPLATES, planCategoryId, type PlanTemplate } from '$lib/plan';
	import type { Book, Plan } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import BookChoice from './BookChoice.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';

	let { plan = null, month: initialMonth = null, onclose }: { plan?: Plan | null; month?: string | null; onclose: () => void } = $props();

	const start = untrack(() => plan);
	const editing = start !== null;

	let name = $state(start?.name ?? '');
	let amountText = $state(start ? amountInputValue(start.amount) : '');
	let categoryId = $state<string | undefined>(start?.category_id);
	let month = $state<string | null>(start?.month ?? untrack(() => initialMonth) ?? shiftMonth(thisMonth(), 1));
	let book = $state<Book>(start?.book ?? (view.book === 'personal' ? 'personal' : 'family'));
	let note = $state(start?.note ?? '');
	let saving = $state(false);
	let error = $state('');
	let picked = $state<string | null>(null);

	const amount = $derived(parseAmount(amountText));
	const choices = $derived(activeCategories('expense'));

	function useTemplate(tpl: PlanTemplate) {
		picked = tpl.id;
		name = t(`planTpl.${tpl.id}` as MessageKey);
		categoryId = planCategoryId(tpl);
		queueMicrotask(() => document.getElementById('plan-amount')?.focus());
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!name.trim()) return void (error = t('plan.needName'));
		if (amount === null) return void (error = t('entry.amountInvalid'));
		if (!categoryId) return void (error = t('entry.pickCategory'));
		if (!month) return void (error = t('plan.needMonth'));
		saving = true;
		const body = { name, book, category_id: categoryId, amount, month, note: note.trim() || null };
		try {
			if (start) await api.updatePlan(start.id, body);
			else await api.createPlan(body);
			changed();
			toast(start ? t('settings.saved') : t('plan.added', { name: name.trim() }), 'success');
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
			title: t('plan.removeTitle'),
			message: t(start.entry_id ? 'plan.removeRecordedConfirm' : 'plan.removeConfirm', { name: start.name }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deletePlan(start.id);
			changed();
			onclose();
		} catch (err) {
			reportError(err);
		}
	}
</script>

<Modal title={editing ? t('plan.editTitle') : t('plan.addTitle')} {onclose}>
	<form id="plan-form" class="space-y-5" onsubmit={save}>
		{#if !editing}
			<div>
				<span class="label">{t('plan.ideas')}</span>
				<div class="flex flex-wrap gap-2">
					{#each PLAN_TEMPLATES as tpl (tpl.id)}
						{@const c = data.categories.find((x) => x.key === tpl.category)}
						<button type="button" class="chip pl-1.5 {picked === tpl.id ? 'chip-on' : ''}" onclick={() => useTemplate(tpl)}>
							<CategoryIcon category={c} size={26} />{t(`planTpl.${tpl.id}` as MessageKey)}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div class="grid sm:grid-cols-[1.3fr_1fr] gap-4">
			<div>
				<label class="label" for="plan-name">{t('plan.name')}</label>
				<input id="plan-name" class="input" bind:value={name} maxlength="60" required placeholder={t('plan.namePlaceholder')} />
			</div>
			<div>
				<label class="label" for="plan-amount">{t('plan.amount')}</label>
				<div class="relative">
					<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
					<input id="plan-amount" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={amountText} placeholder="0" />
				</div>
			</div>
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="plan-category">{t('entry.category')}</label>
				<select id="plan-category" class="input" bind:value={categoryId}>
					<option value={undefined} disabled>{t('entry.pickCategory')}</option>
					{#each choices as c (c.id)}<option value={c.id}>{catName(c)}</option>{/each}
					{#if categoryId && !choices.some((c) => c.id === categoryId)}
						<option value={categoryId}>{catName(category(categoryId))}</option>
					{/if}
				</select>
			</div>
			<div>
				<label class="label" for="plan-month">{t('plan.month')}</label>
				<MonthField id="plan-month" label={t('plan.month')} bind:value={month} />
			</div>
		</div>

		<BookChoice bind:value={book} disabled={!!start?.entry_id} />

		<div>
			<label class="label" for="plan-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="plan-note" class="input" bind:value={note} maxlength="300" placeholder={t('plan.notePlaceholder')} />
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		{#if editing}
			<button class="btn-ghost text-danger mr-auto max-sm:order-last" onclick={remove}><Trash size={17} />{t('common.delete')}</button>
		{/if}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="plan-form" disabled={saving}>{t('common.save')}</button>
	{/snippet}
</Modal>
