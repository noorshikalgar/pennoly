<script lang="ts">
	import { ArrowDownRight, ArrowRight, ArrowUpRight, ChevronRight, Plus } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { goto } from '$app/navigation';
	import Avatar from '$lib/components/Avatar.svelte';
	import BillItem from '$lib/components/BillItem.svelte';
	import BookTabs from '$lib/components/BookTabs.svelte';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import DayChart from '$lib/components/DayChart.svelte';
	import EntryList from '$lib/components/EntryList.svelte';
	import GettingStarted from '$lib/components/GettingStarted.svelte';
	import MonthPicker from '$lib/components/MonthPicker.svelte';
	import PaySheet from '$lib/components/PaySheet.svelte';
	import Switch from '$lib/components/Switch.svelte';
	import { settle } from '$lib/settle';
	import { catName, category, changes, data, member, view } from '$lib/data.svelte';
	import { formatMoney, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, session } from '$lib/stores.svelte';
	import type { Budget, DueList, Entry, Occurrence, Summary } from '$lib/types';
	import { LEVEL_TEXT, budgetLevel } from '$lib/plan';
	import { ui } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	let summary = $state<Summary | null>(null);
	let recent = $state<Entry[]>([]);
	let due = $state<DueList | null>(null);
	let budgets = $state<Budget[]>([]);
	let paying = $state<Occurrence | null>(null);
	let loading = $state(true);

	const hour = new Date().getHours();
	const greeting = $derived(hour < 12 ? t('home.morning') : hour < 17 ? t('home.afternoon') : t('home.evening'));

	$effect(() => {
		const month = view.month;
		const book = view.book;
		void changes.version;
		let cancelled = false;
		loading = true;
		Promise.all([api.summary(month, book), api.entries({ month, book, limit: 8 }), api.billsDue(month), api.budgets(month, book)])
			.then(([s, e, d, b]) => {
				if (cancelled) return;
				summary = s;
				recent = e;
				due = d;
				budgets = b.items;
			})
			.catch(reportError)
			.finally(() => {
				if (!cancelled) loading = false;
			});
		return () => {
			cancelled = true;
		};
	});

	const left = $derived(summary ? summary.income - summary.expense : 0);
	const change = $derived(summary && summary.prev_expense > 0 ? (summary.expense - summary.prev_expense) / summary.prev_expense : null);
	const spending = $derived(summary ? summary.by_category.filter((c) => c.kind === 'expense') : []);
	const people = $derived(summary ? summary.by_person : []);

	// Settling up: everyone in the family pays an even share of its costs.
	let split = $state(readSplit());
	function readSplit() {
		try {
			return localStorage.getItem('pennoly-split') === '1';
		} catch {
			return false;
		}
	}
	function toggleSplit(on: boolean) {
		split = on;
		try {
			localStorage.setItem('pennoly-split', on ? '1' : '0');
		} catch {
			/* only for this visit */
		}
	}
	/** Costs paid by people still in the family (a removed member's are left out). */
	const familySpend = $derived(people.filter((p) => p.user_id && member(p.user_id)).reduce((s, p) => s + p.total, 0));
	const transfers = $derived(
		split ? settle(data.members.map((m) => ({ user: m.id, paid: people.find((p) => p.user_id === m.id)?.total ?? 0 }))) : []
	);
	const who = (id: string) => (id === me.id ? t('entry.me') : (member(id)?.display_name ?? '?'));
	/** Budgets per category in the books being looked at (both books add up under "All"). */
	const budgetFor = $derived.by(() => {
		const map = new Map<string, { amount: number; spent: number }>();
		for (const b of budgets) {
			if (!b.category_id) continue;
			const cur = map.get(b.category_id) ?? { amount: 0, spent: 0 };
			map.set(b.category_id, { amount: cur.amount + b.amount, spent: cur.spent + b.spent });
		}
		return map;
	});
	const isCurrent = $derived(view.month === thisMonth());
	/** Unpaid bills of the book being looked at, most urgent first. */
	const openBills = $derived(
		due
			? due.items.filter(
					(i) =>
						i.status !== 'paid' &&
						i.status !== 'skipped' &&
						(view.book === 'all' || i.bill.book === view.book)
				)
			: []
	);
</script>

{#snippet billsCard()}
{#if openBills.length}
	<section class="card overflow-hidden">
		<div class="flex items-center justify-between px-5 pt-4 pb-2">
			<h2 class="font-semibold">{t('home.billsToPay')}</h2>
			<a class="text-sm font-medium text-primary inline-flex items-center gap-0.5 hover:underline" href="/bills">{t('home.seeAll')}<ChevronRight size={16} /></a>
		</div>
		<ul class="divide-y divide-border">
			{#each openBills.slice(0, 4) as item (item.bill.id + item.month)}
				<li><BillItem {item} onpay={(o) => (paying = o)} onedit={() => goto('/bills')} /></li>
			{/each}
		</ul>
		{#if openBills.length > 4}<p class="text-xs text-muted px-5 py-2.5">{t('home.moreBills', { n: openBills.length - 4 })}</p>{/if}
	</section>
{/if}
{/snippet}

<svelte:head><title>{t('nav.home')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-6">
	<div class="flex flex-wrap items-end justify-between gap-4">
		<div>
			<p class="text-muted text-sm">{greeting}, {me.display_name.split(' ')[0]}</p>
			<div class="flex flex-wrap items-center gap-2 mt-2"><MonthPicker /></div>
		</div>
		<BookTabs />
	</div>

	{#if me.role === 'admin' && !me.checklist_hidden}<GettingStarted />{/if}

	<div class="grid grid-cols-2 sm:grid-cols-3 gap-3">
		<div class="card p-5 col-span-2 sm:col-span-1">
			<div class="text-sm text-muted">{t('home.spent')}</div>
			<div class="text-3xl font-bold tracking-tight tabular-nums mt-1">{formatMoney(summary?.expense ?? 0, me.currency)}</div>
			{#if change !== null && Math.round(change * 100) === 0}
				<div class="text-xs mt-2 font-medium text-muted">{t('home.sameAsLast')}</div>
			{:else if change !== null}
				<div class="inline-flex items-center gap-1 text-xs mt-2 font-medium {change > 0 ? 'text-danger' : 'text-success'}">
					{#if change > 0}<ArrowUpRight size={14} />{:else}<ArrowDownRight size={14} />{/if}
					{t(change > 0 ? 'home.moreThanLast' : 'home.lessThanLast', { pct: Math.abs(Math.round(change * 100)) })}
				</div>
			{/if}
		</div>
		<div class="card p-4 sm:p-5 min-w-0">
			<div class="text-sm text-muted">{t('home.income')}</div>
			<div class="text-xl sm:text-3xl font-bold tracking-tight tabular-nums mt-1 text-success truncate">{formatMoney(summary?.income ?? 0, me.currency)}</div>
		</div>
		<div class="card p-4 sm:p-5 min-w-0">
			<div class="text-sm text-muted">{t('home.left')}</div>
			<div class="text-xl sm:text-3xl font-bold tracking-tight tabular-nums mt-1 truncate {left < 0 ? 'text-danger' : ''}">{formatMoney(left, me.currency)}</div>
			{#if summary && summary.income === 0 && summary.expense > 0}
				<div class="text-xs text-muted mt-2">{t('home.noIncomeHint')}</div>
			{/if}
		</div>
	</div>

	{#if !loading && summary && summary.expense === 0 && summary.income === 0}
		{@render billsCard()}
		<div class="card p-8 text-center">
			<h2 class="text-lg font-semibold">{isCurrent ? t('home.emptyTitle') : t('home.emptyPastTitle')}</h2>
			<p class="text-muted mt-1.5 max-w-sm mx-auto">{t('home.emptyText')}</p>
			<button class="btn-primary mt-5" onclick={() => (ui.entry = { kind: 'expense' })}><Plus size={18} />{t('entry.addExpense')}</button>
		</div>
	{:else if summary}
		<div class="grid grid-cols-1 lg:grid-cols-5 gap-4">
			<section class="card p-5 lg:col-span-3">
				<h2 class="font-semibold mb-4">{t('home.whereItWent')}</h2>
				{#if spending.length === 0}
					<p class="text-sm text-muted">{t('home.noSpending')}</p>
				{:else}
					<ul class="space-y-3.5">
						{#each spending as row (row.category_id)}
							{@const c = category(row.category_id)}
							<li>
								<a class="flex items-center gap-3 group" href="/entries?category={row.category_id}">
									<CategoryIcon category={c} size={36} />
									<span class="flex-1 min-w-0">
										<span class="flex items-baseline justify-between gap-2">
											<span class="font-medium truncate group-hover:underline">{catName(c)}</span>
											<span class="tabular-nums font-semibold shrink-0">{formatMoney(row.total, me.currency)}</span>
										</span>
										<span class="flex items-center gap-2 mt-1.5">
											<span class="flex-1 h-1.5 rounded-full bg-surface-3 overflow-hidden">
												<span class="block h-full rounded-full" style="width:{Math.max(2, (row.total / summary.expense) * 100)}%;background:{c?.color ?? 'var(--primary)'}"></span>
											</span>
											<span class="text-xs text-muted tabular-nums w-9 text-right">{Math.round((row.total / summary.expense) * 100)}%</span>
										</span>
										{#if budgetFor.get(row.category_id)}
											{@const bud = budgetFor.get(row.category_id)!}
											<span class="block text-xs mt-1 {LEVEL_TEXT[budgetLevel(bud.spent, bud.amount)]}">
												{t('home.ofBudget', { spent: formatMoney(bud.spent, me.currency), amount: formatMoney(bud.amount, me.currency) })}
											</span>
										{/if}
									</span>
								</a>
							</li>
						{/each}
					</ul>
				{/if}
			</section>

			<div class="lg:col-span-2 space-y-4">
				{@render billsCard()}
				{#if view.book !== 'personal' && data.members.length > 1 && people.length > 0}
					<section class="card p-5">
						<h2 class="font-semibold mb-4">{t('home.whoPaid')}</h2>
						<ul class="space-y-3">
							{#each people as p (p.user_id ?? 'gone')}
								{@const m = member(p.user_id)}
								<li class="flex items-center gap-3">
									<Avatar name={m?.display_name ?? '?'} color={m?.avatar_color ?? '#94a3b8'} size={32} />
									<span class="flex-1 min-w-0 truncate">{m ? (m.id === me.id ? t('entry.me') : m.display_name) : t('home.formerMember')}</span>
									<span class="tabular-nums font-semibold">{formatMoney(p.total, me.currency)}</span>
								</li>
							{/each}
						</ul>
						<p class="text-xs text-muted mt-3">{t('home.whoPaidHint')}</p>
						<div class="mt-4 pt-4 border-t border-border">
							<Switch checked={split} onchange={toggleSplit} label={t('settle.toggle')} hint={t('settle.hint')} />
							{#if split}
								<p class="text-sm text-muted mt-3">{t('settle.share', { amount: formatMoney(Math.round(familySpend / data.members.length), me.currency) })}</p>
								{#if transfers.length}
									<ul class="mt-2 space-y-2">
										{#each transfers as tr (tr.from + tr.to)}
											<li class="flex items-center gap-2 text-sm">
												<span class="font-medium truncate">{who(tr.from)}</span>
												<ArrowRight size={14} class="text-muted shrink-0" aria-label={t('settle.pays')} />
												<span class="font-medium truncate flex-1">{who(tr.to)}</span>
												<span class="tabular-nums font-semibold">{formatMoney(tr.amount, me.currency)}</span>
											</li>
										{/each}
									</ul>
								{:else}
									<p class="text-sm text-success mt-2">{t('settle.even')}</p>
								{/if}
							{/if}
						</div>
					</section>
				{/if}
				<section class="card p-5">
					<h2 class="font-semibold mb-3">{t('home.byDay')}</h2>
					<DayChart month={view.month} days={summary.by_day} />
				</section>
			</div>
		</div>

		<section>
			<div class="flex items-center justify-between mb-2">
				<h2 class="font-semibold">{t('home.recent')}</h2>
				<a class="text-sm font-medium text-primary inline-flex items-center gap-0.5 hover:underline" href="/entries">{t('home.seeAll')}<ChevronRight size={16} /></a>
			</div>
			<EntryList entries={recent} />
		</section>
	{/if}
</div>

{#if paying}<PaySheet item={paying} onclose={() => (paying = null)} />{/if}
