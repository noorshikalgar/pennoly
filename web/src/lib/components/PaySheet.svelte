<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { category, changed, data } from '$lib/data.svelte';
	import { amountInputValue, formatDate, formatMoney, monthLabel, parseAmount, today } from '$lib/format';
	import { uuid } from '$lib/id';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe, session, toast } from '$lib/stores.svelte';
	import type { Occurrence, PayMethod } from '$lib/types';
	import Avatar from './Avatar.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';

	let { item, onclose }: { item: Occurrence; onclose: () => void } = $props();

	const o = untrack(() => item);
	const me = $derived(currentMe());
	let amountText = $state(amountInputValue(o.paid_amount ?? o.bill.amount));
	let date = $state(o.paid_on ?? today());
	let paidBy = $state(o.bill.paid_by ?? untrack(() => currentMe().id));
	let method = $state<PayMethod | null>(o.bill.method);
	let note = $state('');
	let saving = $state(false);
	let error = $state('');
	let input: HTMLInputElement;

	const amount = $derived(parseAmount(amountText));

	$effect(() => {
		// A variable bill needs its real amount: select it, ready to type over.
		if (o.bill.variable && !o.paid_amount) queueMicrotask(() => input?.select());
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (amount === null) return void (error = t('entry.amountInvalid'));
		saving = true;
		try {
			await api.payBill(o.bill.id, o.month, {
				amount,
				date,
				method,
				paid_by: o.bill.book === 'family' ? paidBy : null,
				note: note.trim() || null,
				entry_id: uuid()
			});
			changed();
			toast(t('bills.paidToast', { name: o.bill.name, amount: formatMoney(amount, me.currency) }), 'success', {
				label: t('common.undo'),
				run: () => api.unpayBill(o.bill.id, o.month).then(changed).catch(reportError)
			});
			onclose();
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}
</script>

<Modal title={o.paid_amount ? t('bills.editPayment') : t('bills.payTitle')} {onclose}>
	<form id="pay-form" class="space-y-5" onsubmit={save}>
		<div class="flex items-center gap-3">
			<CategoryIcon category={category(o.bill.category_id)} size={44} />
			<div class="min-w-0">
				<div class="font-semibold truncate">{o.bill.name}</div>
				<div class="text-sm text-muted">{t('bills.forMonth', { month: monthLabel(o.month) })} · {t('bills.dueOn', { date: formatDate(o.due_date) })}</div>
			</div>
		</div>

		<div>
			<label class="label" for="pay-amount">{o.bill.variable ? t('bills.actualAmount') : t('entry.amount')}</label>
			<div class="flex items-center gap-2 rounded-2xl border-2 border-border focus-within:border-primary px-4 h-16">
				<span class="text-2xl font-semibold text-muted">₹</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					bind:this={input}
					id="pay-amount"
					class="flex-1 min-w-0 bg-transparent text-3xl font-bold tabular-nums outline-none"
					inputmode="decimal"
					autocomplete="off"
					autofocus
					bind:value={amountText}
				/>
			</div>
			{#if o.bill.variable}<p class="text-xs text-muted mt-1.5">{t('bills.typicalWas', { amount: formatMoney(o.bill.amount, me.currency) })}</p>{/if}
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="pay-date">{t('bills.paidOn')}</label>
				<input id="pay-date" class="input" type="date" bind:value={date} required />
			</div>
			<div>
				<label class="label" for="pay-method">{t('entry.method')}</label>
				<select id="pay-method" class="input" bind:value={method}>
					<option value={null}>-</option>
					{#each ['cash', 'upi', 'card', 'bank'] as m (m)}<option value={m}>{t(`method.${m}` as MessageKey)}</option>{/each}
				</select>
			</div>
		</div>

		{#if o.bill.book === 'family' && data.members.length > 1}
			<div>
				<span class="label">{t('entry.paidBy')}</span>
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
			<label class="label" for="pay-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="pay-note" class="input" bind:value={note} maxlength="500" placeholder={o.bill.name} />
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="pay-form" disabled={saving}>{o.paid_amount ? t('common.save') : t('bills.markPaid')}</button>
	{/snippet}
</Modal>
