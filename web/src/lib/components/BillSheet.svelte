<script lang="ts">
	import { Lock, Trash, Users } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { BILL_TEMPLATES, FREQUENCIES, templateCategoryId, type BillTemplate } from '$lib/bills';
	import { activeCategories, catName, category, changed, data } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe, session, toast } from '$lib/stores.svelte';
	import type { Bill, Book, PayMethod } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';
	import Switch from './Switch.svelte';

	let { bill = null, onclose }: { bill?: Bill | null; onclose: () => void } = $props();

	const start = untrack(() => bill);
	const editing = start !== null;
	const me = $derived(currentMe());

	let name = $state(start?.name ?? '');
	let amountText = $state(start ? amountInputValue(start.amount) : '');
	let variable = $state(start?.variable ?? false);
	let categoryId = $state<string | undefined>(start?.category_id);
	let every = $state(start?.every_months ?? 1);
	let dueDay = $state(start?.due_day ?? 5);
	let startMonth = $state<string | null>(start?.start_month ?? thisMonth());
	let endMonth = $state<string | null>(start?.end_month ?? null);
	let book = $state<Book>(start?.book ?? 'family');
	let paidBy = $state<string | null>(start?.paid_by ?? null);
	let method = $state<PayMethod | null>(start?.method ?? null);
	let note = $state(start?.note ?? '');
	let remind = $state(start?.remind_days ?? 3);
	// The server takes 0 to 30; keep a value set elsewhere selectable.
	const remindOptions = $derived([...new Set([0, 1, 2, 3, 5, 7, 10, 15, 30, remind])].sort((a, b) => a - b));
	let active = $state(start?.active ?? true);
	let saving = $state(false);
	let error = $state('');
	let picked = $state<string | null>(null);

	const amount = $derived(parseAmount(amountText));
	const choices = $derived(activeCategories('expense'));

	function useTemplate(tpl: BillTemplate) {
		picked = tpl.id;
		name = t(`billTpl.${tpl.id}` as MessageKey);
		categoryId = templateCategoryId(tpl);
		every = tpl.every;
		dueDay = tpl.day;
		variable = tpl.variable;
		queueMicrotask(() => document.getElementById('bill-amount')?.focus());
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!name.trim()) return void (error = t('bills.needName'));
		if (amount === null) return void (error = t('entry.amountInvalid'));
		if (!categoryId) return void (error = t('entry.pickCategory'));
		if (!startMonth) return void (error = t('bills.needStart'));
		if (endMonth && endMonth < startMonth) return void (error = t('bills.endBeforeStart'));
		saving = true;
		const body = {
			name,
			book,
			category_id: categoryId,
			amount,
			variable,
			every_months: every,
			due_day: Math.min(31, Math.max(1, Math.round(dueDay))),
			start_month: startMonth,
			end_month: endMonth,
			paid_by: book === 'family' ? paidBy : null,
			method,
			note: note.trim() || null,
			remind_days: remind,
			active
		};
		try {
			if (start) await api.updateBill(start.id, body);
			else await api.createBill(body);
			changed();
			toast(start ? t('settings.saved') : t('bills.added', { name: name.trim() }), 'success');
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
			title: t('bills.removeTitle'),
			message: t('bills.removeConfirm', { name: start.name }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteBill(start.id);
			changed();
			onclose();
		} catch (err) {
			reportError(err);
		}
	}
</script>

<Modal title={editing ? t('bills.editTitle') : t('bills.addTitle')} size="lg" {onclose}>
	<form id="bill-form" class="space-y-5" onsubmit={save}>
		{#if !editing}
			<div>
				<span class="label">{t('bills.quickStart')}</span>
				<div class="flex flex-wrap gap-2">
					{#each BILL_TEMPLATES as tpl (tpl.id)}
						{@const c = data.categories.find((x) => x.key === tpl.category)}
						<button type="button" class="chip pl-1.5 {picked === tpl.id ? 'chip-on' : ''}" onclick={() => useTemplate(tpl)}>
							<CategoryIcon category={c} size={26} />{t(`billTpl.${tpl.id}` as MessageKey)}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div class="grid sm:grid-cols-[1.3fr_1fr] gap-4">
			<div>
				<label class="label" for="bill-name">{t('bills.name')}</label>
				<input id="bill-name" class="input" bind:value={name} maxlength="60" required placeholder={t('bills.namePlaceholder')} />
			</div>
			<div>
				<label class="label" for="bill-amount">{variable ? t('bills.typicalAmount') : t('entry.amount')}</label>
				<div class="relative">
					<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
					<input id="bill-amount" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={amountText} placeholder="0" />
				</div>
			</div>
		</div>
		<Switch bind:checked={variable} label={t('bills.variable')} hint={t('bills.variableHint')} />

		<div>
			<span class="label">{t('entry.category')}</span>
			<select class="input" bind:value={categoryId} aria-label={t('entry.category')}>
				<option value={undefined} disabled>{t('entry.pickCategory')}</option>
				{#each choices as c (c.id)}<option value={c.id}>{catName(c)}</option>{/each}
				{#if categoryId && !choices.some((c) => c.id === categoryId)}
					<option value={categoryId}>{catName(category(categoryId))}</option>
				{/if}
			</select>
		</div>

		<fieldset class="space-y-3">
			<legend class="label">{t('bills.repeats')}</legend>
			<div class="flex flex-wrap gap-2">
				{#each FREQUENCIES as f (f.every)}
					<button type="button" class="chip {every === f.every ? 'chip-on' : ''}" onclick={() => (every = f.every)}>{t(f.label)}</button>
				{/each}
			</div>
			<div class="grid grid-cols-1 sm:grid-cols-[8rem_1fr] gap-4">
				<div>
					<label class="label" for="bill-day">{t('bills.dueDay')}</label>
					<input id="bill-day" class="input tabular-nums" type="number" min="1" max="31" bind:value={dueDay} required />
				</div>
				<div>
					<label class="label" for="bill-start">{every === 1 ? t('bills.startsIn') : t('bills.firstDueIn')}</label>
					<MonthField id="bill-start" label={t('bills.startsIn')} bind:value={startMonth} />
				</div>
			</div>
			{#if dueDay > 28}<p class="text-xs text-muted">{t('bills.monthEndHint')}</p>{/if}
			<div>
				<label class="label" for="bill-end">{t('bills.endsIn')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
				<MonthField id="bill-end" label={t('bills.endsIn')} bind:value={endMonth} allowEmpty emptyLabel={t('bills.noEnd')} />
			</div>
		</fieldset>

		<div>
			<span class="label">{t('entry.book')}</span>
			<div class="grid grid-cols-2 gap-2">
				<button type="button" class="chip justify-center {book === 'family' ? 'chip-on' : ''}" onclick={() => (book = 'family')}><Users size={15} />{t('book.family')}</button>
				<button type="button" class="chip justify-center {book === 'personal' ? 'chip-on' : ''}" onclick={() => (book = 'personal')}><Lock size={15} />{t('book.personal')}</button>
			</div>
		</div>

		{#if book === 'family' && data.members.length > 1}
			<div>
				<label class="label" for="bill-payer">{t('bills.usuallyPaidBy')}</label>
				<select id="bill-payer" class="input" bind:value={paidBy}>
					<option value={null}>{t('bills.whoeverPays')}</option>
					{#each data.members as m (m.id)}<option value={m.id}>{m.id === me.id ? t('entry.me') : m.display_name}</option>{/each}
				</select>
			</div>
		{/if}

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="bill-method">{t('entry.method')}</label>
				<select id="bill-method" class="input" bind:value={method}>
					<option value={null}>-</option>
					{#each ['cash', 'upi', 'card', 'bank'] as m (m)}<option value={m}>{t(`method.${m}` as MessageKey)}</option>{/each}
				</select>
			</div>
			<div>
				<label class="label" for="bill-remind">{t('bills.remind')}</label>
				<select id="bill-remind" class="input" bind:value={remind}>
					{#each remindOptions as d (d)}<option value={d}>{d === 0 ? t('bills.remindOnDay') : t('bills.remindDays', { n: d })}</option>{/each}
				</select>
			</div>
		</div>

		<div>
			<label class="label" for="bill-note">{t('bills.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="bill-note" class="input" bind:value={note} maxlength="300" placeholder={t('bills.notePlaceholder')} />
		</div>

		{#if editing}
			<Switch bind:checked={active} label={t('bills.active')} hint={t('bills.activeHint')} />
		{/if}

		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		{#if editing}
			<button class="btn-ghost text-danger mr-auto max-sm:order-last" onclick={remove}><Trash size={17} />{t('common.delete')}</button>
		{/if}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="bill-form" disabled={saving}>{t('common.save')}</button>
	{/snippet}
</Modal>
