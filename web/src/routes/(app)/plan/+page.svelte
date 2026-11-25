<script lang="ts">
	import { ChevronDown, Lock, Plus, Target } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import BookTabs from '$lib/components/BookTabs.svelte';
	import BudgetSheet from '$lib/components/BudgetSheet.svelte';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import ForecastCard from '$lib/components/ForecastCard.svelte';
	import PlanItem from '$lib/components/PlanItem.svelte';
	import PlanSheet from '$lib/components/PlanSheet.svelte';
	import SpendSheet from '$lib/components/SpendSheet.svelte';
	import { catName, category, changed, changes, view } from '$lib/data.svelte';
	import { formatMoney, monthLabel, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { ALL_SPENDING, LEVEL_BAR, budgetLevel } from '$lib/plan';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Budget, BudgetList, Forecast, Plan, SpendInput } from '$lib/types';

	const me = $derived(currentMe());
	const month = thisMonth();
	let forecast = $state<Forecast | null>(null);
	let budgets = $state<BudgetList | null>(null);
	let plans = $state<Plan[]>([]);
	let editingBudget = $state<Budget | null | undefined>(undefined); // null: new
	let editingPlan = $state<Plan | null | undefined>(undefined);
	let recording = $state<Plan | null>(null);
	let showDone = $state(false);

	$effect(() => {
		const book = view.book;
		void changes.version;
		let cancelled = false;
		Promise.all([api.forecast(6, book), api.budgets(month, book), api.plans()])
			.then(([f, b, p]) => {
				if (cancelled) return;
				forecast = f;
				budgets = b;
				plans = p;
			})
			.catch(reportError);
		return () => {
			cancelled = true;
		};
	});

	const inBook = $derived(plans.filter((p) => view.book === 'all' || p.book === view.book));
	const open = $derived(inBook.filter((p) => !p.entry_id));
	const done = $derived(inBook.filter((p) => p.entry_id).sort((a, b) => (b.spent_on ?? '').localeCompare(a.spent_on ?? '')));
	const openTotal = $derived(open.reduce((s, p) => s + p.amount, 0));

	/** How far through the month today is, for the pace mark on budgets. */
	const now = new Date();
	const pace = now.getDate() / new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate();

	async function record(input: SpendInput) {
		const p = recording!;
		try {
			await api.recordPlan(p.id, input);
		} catch (err) {
			reportError(err);
			throw err;
		}
		changed();
		toast(t('plan.recordedToast', { name: p.name, amount: formatMoney(input.amount, me.currency) }), 'success', {
			label: t('common.undo'),
			run: () => api.unrecordPlan(p.id).then(changed).catch(reportError)
		});
	}
</script>

<svelte:head><title>{t('nav.plan')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-5">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.plan')}</h1>
		<BookTabs />
	</div>

	{#if forecast}<ForecastCard {forecast} currency={me.currency} />{/if}

	<div class="grid grid-cols-1 lg:grid-cols-2 gap-4 items-start">
		<!-- Budgets -->
		<section class="card overflow-hidden">
			<div class="flex items-center justify-between gap-3 px-5 pt-4 pb-3">
				<div class="min-w-0">
					<h2 class="font-semibold">{t('budget.title')}</h2>
					<p class="text-xs text-muted">{monthLabel(month)}</p>
				</div>
				<button class="btn-outline h-9 px-3 shrink-0" onclick={() => (editingBudget = null)}><Plus size={16} />{t('budget.add')}</button>
			</div>
			{#if budgets && budgets.items.length}
				<ul class="divide-y divide-border">
					{#each budgets.items as b (b.id)}
						{@const level = budgetLevel(b.spent, b.amount)}
						{@const rest = b.amount - b.spent}
						<li>
							<button class="w-full px-5 py-3 text-left hover:bg-surface-2 transition-colors" onclick={() => (editingBudget = b)}>
								<span class="flex items-center gap-3">
									<CategoryIcon category={b.category_id ? category(b.category_id) : ALL_SPENDING} size={36} />
									<span class="flex-1 min-w-0">
										<span class="flex items-baseline justify-between gap-2">
											<span class="flex items-center gap-1.5 font-medium min-w-0">
												<span class="truncate">{b.category_id ? catName(category(b.category_id)) : t('budget.allSpending')}</span>
												{#if view.book === 'all' && b.book === 'personal'}<Lock size={13} class="text-muted shrink-0" aria-label={t('book.personal')} />{/if}
											</span>
											<span class="text-sm tabular-nums shrink-0"><span class="font-semibold">{formatMoney(b.spent, me.currency)}</span><span class="text-muted">{' / '}{formatMoney(b.amount, me.currency)}</span></span>
										</span>
										<span class="relative block mt-2 h-2 rounded-full bg-surface-3">
											<span class="absolute inset-y-0 left-0 rounded-full {LEVEL_BAR[level]}" style="width:{Math.min(100, (b.spent / b.amount) * 100)}%"></span>
											<span class="absolute -top-0.5 -bottom-0.5 w-0.5 rounded-full bg-text/40" style="left:{pace * 100}%" title={t('budget.paceMark')}></span>
										</span>
										<span class="block mt-1.5 text-xs {level === 'over' ? 'text-danger font-medium' : level === 'near' ? 'text-warning' : 'text-muted'}">
											{rest >= 0 ? t('budget.left', { amount: formatMoney(rest, me.currency) }) : t('budget.over', { amount: formatMoney(-rest, me.currency) })}
											{#if level !== 'over' && b.spent > b.amount * pace * 1.1 && b.spent > 0}· {t('budget.fast')}{/if}
										</span>
									</span>
								</span>
							</button>
						</li>
					{/each}
				</ul>
			{:else if budgets}
				<p class="px-5 pb-5 text-sm text-muted">{t('budget.empty')}</p>
			{/if}
		</section>

		<!-- Planned expenses -->
		<section class="card overflow-hidden">
			<div class="flex items-center justify-between gap-3 px-5 pt-4 pb-3">
				<div class="min-w-0">
					<h2 class="font-semibold">{t('plan.title')}</h2>
					{#if open.length}<p class="text-xs text-muted">{t('plan.openTotal', { amount: formatMoney(openTotal, me.currency) })}</p>{/if}
				</div>
				<button class="btn-outline h-9 px-3 shrink-0" onclick={() => (editingPlan = null)}><Plus size={16} />{t('plan.add')}</button>
			</div>
			{#if open.length}
				<ul class="divide-y divide-border border-t border-border">
					{#each open as p (p.id)}
						<li><PlanItem plan={p} showBook={view.book === 'all'} onrecord={(x) => (recording = x)} onedit={(x) => (editingPlan = x)} /></li>
					{/each}
				</ul>
			{:else}
				<div class="px-5 pb-5 flex gap-3 items-start text-sm text-muted">
					<Target size={18} class="text-accent shrink-0 mt-0.5" />
					<p>{t('plan.empty')}</p>
				</div>
			{/if}
			{#if done.length}
				<button class="w-full flex items-center justify-between px-5 py-3 border-t border-border text-sm font-medium text-muted hover:bg-surface-2" aria-expanded={showDone} onclick={() => (showDone = !showDone)}>
					{t('plan.done', { n: done.length })}
					<ChevronDown size={16} class="transition-transform {showDone ? 'rotate-180' : ''}" />
				</button>
				{#if showDone}
					<ul class="divide-y divide-border border-t border-border">
						{#each done.slice(0, 30) as p (p.id)}
							<li><PlanItem plan={p} showBook={view.book === 'all'} onrecord={(x) => (recording = x)} onedit={(x) => (editingPlan = x)} /></li>
						{/each}
					</ul>
				{/if}
			{/if}
		</section>
	</div>
</div>

{#if editingBudget !== undefined}<BudgetSheet budget={editingBudget} onclose={() => (editingBudget = undefined)} />{/if}
{#if editingPlan !== undefined}<PlanSheet plan={editingPlan} onclose={() => (editingPlan = undefined)} />{/if}
{#if recording}
	<SpendSheet
		title={recording.entry_id ? t('plan.editSpent') : t('plan.recordTitle')}
		name={recording.name}
		subtitle={t('plan.plannedFor', { month: monthLabel(recording.month), amount: formatMoney(recording.amount, me.currency) })}
		category={category(recording.category_id)}
		book={recording.book}
		amount={recording.spent ?? recording.amount}
		amountLabel={t('plan.actualAmount')}
		selectAmount={!recording.entry_id}
		date={recording.spent_on}
		saveLabel={recording.entry_id ? t('common.save') : t('plan.record')}
		onsave={record}
		onclose={() => (recording = null)}
	/>
{/if}
