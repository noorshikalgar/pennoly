<script lang="ts">
	import { CalendarX, EllipsisVertical, Pencil, RotateCcw, Undo2 } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { STATUS_STYLE } from '$lib/bills';
	import { category, changed } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel, thisMonth } from '$lib/format';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe, session, toast } from '$lib/stores.svelte';
	import type { Occurrence } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Menu, { type MenuItem } from './Menu.svelte';

	let { item, onpay, onedit }: { item: Occurrence; onpay: (o: Occurrence) => void; onedit: (o: Occurrence) => void } = $props();

	const me = $derived(currentMe());
	let menu = $state<{ x: number; y: number } | null>(null);
	const closed = $derived(item.status === 'paid' || item.status === 'skipped');

	const when = $derived.by(() => {
		const date = formatDate(item.due_date);
		switch (item.status) {
			case 'paid':
				return t('bills.paidOnDate', { date: formatDate(item.paid_on ?? item.due_date) });
			case 'skipped':
				return t('bills.skippedMonth');
			case 'overdue':
				return item.month !== thisMonth() ? t('bills.overdueFrom', { month: monthLabel(item.month, 'short') }) : t('bills.wasDue', { date });
			case 'today':
				return t('bills.dueToday');
			default:
				return t('bills.dueOn', { date });
		}
	});

	async function act(run: () => Promise<unknown>, message: string) {
		try {
			await run();
			changed();
			toast(message, 'success');
		} catch (e) {
			reportError(e);
		}
	}

	const items = $derived.by((): MenuItem[] => {
		const list: MenuItem[] = [];
		if (item.status === 'paid') {
			list.push({ label: t('bills.editPayment'), icon: Pencil, run: () => onpay(item) });
			list.push({
				label: t('bills.unpay'),
				icon: Undo2,
				run: async () => {
					const ok = await confirmDialog({
						title: t('bills.unpay'),
						message: t('bills.unpayConfirm', { name: item.bill.name, month: monthLabel(item.month) }),
						confirmLabel: t('bills.unpay'),
						danger: true
					});
					if (ok) act(() => api.unpayBill(item.bill.id, item.month), t('bills.unpaid'));
				}
			});
		} else if (item.status === 'skipped') {
			list.push({ label: t('bills.unskip'), icon: RotateCcw, run: () => act(() => api.unskipBill(item.bill.id, item.month), t('bills.unskipped')) });
		} else {
			list.push({ label: t('bills.skip'), icon: CalendarX, run: () => act(() => api.skipBill(item.bill.id, item.month), t('bills.skipped')) });
		}
		list.push({ label: t('bills.editBill'), icon: Pencil, run: () => onedit(item), separatorBefore: true });
		return list;
	});
</script>

<div class="flex items-center gap-3 px-3.5 py-3 {item.status === 'skipped' ? 'opacity-60' : ''}">
	<CategoryIcon category={category(item.bill.category_id)} size={42} />
	<div class="flex-1 min-w-0">
		<div class="font-medium truncate">{item.bill.name}</div>
		<div class="flex items-center gap-1.5 mt-0.5 min-w-0">
			<span class="hidden sm:inline text-[0.68rem] font-semibold px-1.5 py-px rounded-full shrink-0 {STATUS_STYLE[item.status]}">{t(`bills.status.${item.status}` as MessageKey)}</span>
			<span class="text-xs truncate {item.status === 'overdue' ? 'text-danger' : 'text-muted'}">{when}</span>
		</div>
	</div>
	<div class="text-right shrink-0">
		<div class="font-semibold tabular-nums">
			{#if item.status === 'paid'}{formatMoney(item.paid_amount ?? 0, me.currency)}{:else}{item.bill.variable ? '~' : ''}{formatMoney(item.bill.amount, me.currency)}{/if}
		</div>
	</div>
	{#if !closed}
		<button class="btn-primary h-9 px-3 shrink-0" onclick={() => onpay(item)}>{t('bills.pay')}</button>
	{/if}
	<button
		class="icon-btn shrink-0 -mr-1.5"
		aria-label={t('common.moreActions')}
		onclick={(e) => {
			const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
			menu = { x: r.right - 220, y: r.bottom + 4 };
		}}
	>
		<EllipsisVertical size={18} />
	</button>
</div>

{#if menu}<Menu x={menu.x} y={menu.y} {items} onclose={() => (menu = null)} />{/if}
