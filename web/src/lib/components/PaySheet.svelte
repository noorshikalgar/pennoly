<script lang="ts">
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { send } from '$lib/outbox.svelte';
	import { reportError } from '$lib/actions';
	import { category, changed } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Occurrence, SpendInput } from '$lib/types';
	import SpendSheet from './SpendSheet.svelte';

	let { item, onclose }: { item: Occurrence; onclose: () => void } = $props();

	const o = untrack(() => item);
	const editing = !!o.paid_amount;

	async function save(input: SpendInput) {
		let sent;
		try {
			sent = await send('PUT', `/bills/${o.bill.id}/payments/${o.month}`, input, `${o.bill.name} · ${formatMoney(input.amount, currentMe().currency)}`);
		} catch (err) {
			reportError(err);
			throw err;
		}
		changed();
		if (sent === null) return void toast(t('offline.savedForLater', { what: o.bill.name }), 'info');
		toast(t('bills.paidToast', { name: o.bill.name, amount: formatMoney(input.amount, currentMe().currency) }), 'success', {
			label: t('common.undo'),
			run: () => api.unpayBill(o.bill.id, o.month).then(changed).catch(reportError)
		});
	}
</script>

<SpendSheet
	title={editing ? t('bills.editPayment') : t('bills.payTitle')}
	name={o.bill.name}
	subtitle="{t('bills.forMonth', { month: monthLabel(o.month) })} · {t('bills.dueOn', { date: formatDate(o.due_date) })}"
	category={category(o.bill.category_id)}
	book={o.bill.book}
	amount={o.paid_amount ?? o.bill.amount}
	amountLabel={o.bill.variable ? t('bills.actualAmount') : t('entry.amount')}
	amountHint={o.bill.variable ? t('bills.typicalWas', { amount: formatMoney(o.bill.amount, currentMe().currency) }) : ''}
	selectAmount={o.bill.variable && !editing}
	date={o.paid_on}
	method={o.bill.method}
	paidBy={o.bill.paid_by}
	saveLabel={editing ? t('common.save') : t('bills.markPaid')}
	onsave={save}
	{onclose}
/>
