<script lang="ts">
	import { CalendarClock, ChevronRight, Lock, Plus } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { scheduleText } from '$lib/bills';
	import BillItem from '$lib/components/BillItem.svelte';
	import BillSheet from '$lib/components/BillSheet.svelte';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import MonthPicker from '$lib/components/MonthPicker.svelte';
	import PaySheet from '$lib/components/PaySheet.svelte';
	import { category, changes, view } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, session } from '$lib/stores.svelte';
	import type { Bill, DueList, Occurrence } from '$lib/types';

	const me = $derived(currentMe());
	let tab = $state<'month' | 'all'>('month');
	let due = $state<DueList | null>(null);
	let bills = $state<Bill[]>([]);
	let paying = $state<Occurrence | null>(null);
	let editing = $state<Bill | null | undefined>(undefined); // null: new bill

	$effect(() => {
		const month = view.month;
		void changes.version;
		let cancelled = false;
		Promise.all([api.billsDue(month), api.bills()])
			.then(([d, b]) => {
				if (cancelled) return;
				due = d;
				bills = b;
			})
			.catch(reportError);
		return () => {
			cancelled = true;
		};
	});

	const open = $derived(due ? due.items.filter((i) => i.status !== 'paid' && i.status !== 'skipped') : []);
	const done = $derived(due ? due.items.filter((i) => i.status === 'paid' || i.status === 'skipped') : []);
	const activeBills = $derived(bills.filter((b) => b.active));
	const paused = $derived(bills.filter((b) => !b.active));
	// An estimate, so whole rupees.
	const monthly = $derived(Math.round(activeBills.reduce((sum, b) => sum + b.amount / b.every_months, 0) / 100) * 100);
</script>

<svelte:head><title>{t('nav.bills')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-5 max-w-3xl">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.bills')}</h1>
		<button class="btn-primary" onclick={() => (editing = null)}><Plus size={18} />{t('bills.add')}</button>
	</div>

	<div class="inline-flex rounded-2xl bg-surface-2 p-1" role="tablist">
		{#each [['month', t('bills.thisMonthTab')], ['all', t('bills.allTab')]] as [id, label] (id)}
			<button role="tab" aria-selected={tab === id} class="px-4 h-9 rounded-xl text-sm font-medium {tab === id ? 'bg-surface shadow-sm' : 'text-muted'}" onclick={() => (tab = id as 'month' | 'all')}>{label}</button>
		{/each}
	</div>

	{#if bills.length === 0 && due}
		<div class="card p-8 text-center">
			<div class="mx-auto size-14 rounded-2xl bg-primary-soft text-primary grid place-items-center mb-4"><CalendarClock size={28} /></div>
			<h2 class="text-lg font-semibold">{t('bills.emptyTitle')}</h2>
			<p class="text-muted mt-1.5 max-w-sm mx-auto">{t('bills.emptyText')}</p>
			<button class="btn-primary mt-5" onclick={() => (editing = null)}><Plus size={18} />{t('bills.add')}</button>
		</div>
	{:else if tab === 'month'}
		<div class="flex flex-wrap items-center gap-2"><MonthPicker /></div>
		{#if due}
			<div class="grid grid-cols-2 gap-3">
				<div class="card p-4">
					<div class="text-sm text-muted">{t('bills.toPay')}</div>
					<div class="text-2xl font-bold tabular-nums mt-0.5 {due.due_total ? '' : 'text-success'}">{formatMoney(due.due_total, me.currency)}</div>
				</div>
				<div class="card p-4">
					<div class="text-sm text-muted">{t('bills.paidTotal')}</div>
					<div class="text-2xl font-bold tabular-nums mt-0.5">{formatMoney(due.paid_total, me.currency)}</div>
				</div>
			</div>

			{#if open.length}
				<ul class="card divide-y divide-border overflow-hidden">
					{#each open as item (item.bill.id + item.month)}
						<li><BillItem {item} onpay={(o) => (paying = o)} onedit={(o) => (editing = o.bill)} /></li>
					{/each}
				</ul>
			{:else}
				<p class="card p-5 text-center text-success font-medium">{t('bills.allPaid', { month: monthLabel(view.month) })}</p>
			{/if}

			{#if done.length}
				<h2 class="text-sm font-semibold text-muted px-1">{t('bills.paidAndSkipped')}</h2>
				<ul class="card divide-y divide-border overflow-hidden">
					{#each done as item (item.bill.id + item.month)}
						<li><BillItem {item} onpay={(o) => (paying = o)} onedit={(o) => (editing = o.bill)} /></li>
					{/each}
				</ul>
			{/if}
		{/if}
	{:else}
		<p class="text-sm text-muted">{t('bills.perMonth', { amount: formatMoney(monthly, me.currency) })}</p>
		<ul class="card divide-y divide-border overflow-hidden">
			{#each [...activeBills, ...paused] as b (b.id)}
				<li>
					<button class="w-full flex items-center gap-3 px-3.5 py-3 text-left hover:bg-surface-2 transition-colors {b.active ? '' : 'opacity-55'}" onclick={() => (editing = b)}>
						<CategoryIcon category={category(b.category_id)} size={42} />
						<span class="flex-1 min-w-0">
							<span class="flex items-center gap-1.5 font-medium truncate">
								{b.name}
								{#if b.book === 'personal'}<Lock size={13} class="text-muted shrink-0" />{/if}
								{#if !b.active}<span class="text-[0.7rem] px-2 py-0.5 rounded-full bg-surface-2 text-muted">{t('bills.paused')}</span>{/if}
							</span>
							<span class="block text-xs text-muted truncate">
								{scheduleText(b)}{#if b.next_due}{' · '}{t('bills.nextOn', { date: formatDate(b.next_due) })}{/if}
							</span>
						</span>
						<span class="font-semibold tabular-nums shrink-0">{b.variable ? '~' : ''}{formatMoney(b.amount, me.currency)}</span>
						<ChevronRight size={17} class="text-muted shrink-0" />
					</button>
				</li>
			{/each}
		</ul>
	{/if}
</div>

{#if paying}<PaySheet item={paying} onclose={() => (paying = null)} />{/if}
{#if editing !== undefined}<BillSheet bill={editing} onclose={() => (editing = undefined)} />{/if}
