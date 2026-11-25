<script lang="ts">
	// The coming months at a glance: what each will probably cost, made of
	// money already spent, usual spending, bills and plans, against income.
	import { ChevronDown, CalendarClock, Target } from '@lucide/svelte';
	import { category } from '$lib/data.svelte';
	import { formatMoney as exact, monthName, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { Forecast } from '$lib/types';
	import CategoryIcon from './CategoryIcon.svelte';

	let { forecast, currency }: { forecast: Forecast; currency: string } = $props();

	let open = $state<string | null>(null);
	const current = thisMonth();
	const scale = $derived(Math.max(1, ...forecast.months.map((m) => Math.max(m.total, m.income))));
	const pct = (n: number) => `${(n / scale) * 100}%`;
	/** Estimates in whole rupees: paise would be false precision. */
	const formatMoney = (paise: number, cur: string) => exact(Math.round(paise / 100) * 100, cur);

	const PARTS = [
		{ key: 'spent', cls: 'bg-primary', label: () => t('forecast.spent') },
		{ key: 'usual', cls: 'bg-primary/35', label: () => t('forecast.usual') },
		{ key: 'bills', cls: 'bg-warning', label: () => t('forecast.bills') },
		{ key: 'planned', cls: 'bg-accent', label: () => t('forecast.planned') }
	] as const;
</script>

<section class="card p-5">
	<div class="flex flex-wrap items-baseline justify-between gap-2 mb-1">
		<h2 class="font-semibold">{t('forecast.title')}</h2>
		<p class="text-xs text-muted">
			{forecast.basis_months ? t('forecast.basis', { n: forecast.basis_months }) : t('forecast.noHistory')}
		</p>
	</div>
	<ul class="flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted mb-4" aria-hidden="true">
		{#each PARTS as p (p.key)}
			<li class="inline-flex items-center gap-1.5"><span class="size-2.5 rounded-full {p.cls}"></span>{p.label()}</li>
		{/each}
		{#if forecast.income > 0}
			<li class="inline-flex items-center gap-1.5"><span class="w-0.5 h-3 bg-success rounded-full"></span>{t('forecast.income')}</li>
		{/if}
	</ul>

	<ul class="divide-y divide-border -mx-2">
		{#each forecast.months as m (m.month)}
			{@const left = m.income - m.total}
			{@const isOpen = open === m.month}
			<li>
				<button
					class="w-full flex flex-wrap sm:flex-nowrap items-center gap-x-3 gap-y-2 px-2 py-3 text-left rounded-xl hover:bg-surface-2 transition-colors"
					aria-expanded={isOpen}
					onclick={() => (open = isOpen ? null : m.month)}
				>
					<span class="flex-1 sm:flex-none sm:w-[4.5rem] shrink-0">
						<span class="block font-medium text-sm">{monthName(m.month)}</span>
						<span class="block text-xs text-muted">{m.month === current ? t('forecast.thisMonth') : m.month.slice(0, 4)}</span>
					</span>
					<!-- On a phone the bar takes its own line, full width. -->
					<span class="order-last basis-full sm:order-none sm:basis-0 sm:flex-1 min-w-0 relative py-1">
						<span class="flex h-3 rounded-full bg-surface-3 overflow-hidden">
							{#each PARTS as p (p.key)}
								{#if m[p.key] > 0}<span class="h-full {p.cls}" style="width:{pct(m[p.key])}"></span>{/if}
							{/each}
						</span>
						{#if m.income > 0}
							<span class="absolute top-0 bottom-0 w-0.5 bg-success rounded-full" style="left:min(calc(100% - 2px), {pct(m.income)})" title={t('forecast.income')}></span>
						{/if}
					</span>
					<span class="sm:w-28 shrink-0 text-right">
						<span class="block font-semibold tabular-nums text-sm">{formatMoney(m.total, currency)}</span>
						{#if m.income > 0}
							<span class="block text-xs tabular-nums {left < 0 ? 'text-danger' : 'text-success'}">
								{left < 0 ? t('forecast.short', { amount: formatMoney(-left, currency) }) : t('forecast.left', { amount: formatMoney(left, currency) })}
							</span>
						{/if}
					</span>
					<ChevronDown size={16} class="text-muted shrink-0 transition-transform {isOpen ? 'rotate-180' : ''}" />
				</button>
				{#if isOpen}
					<ul class="px-2 pb-3 space-y-2 text-sm">
						{#if m.spent > 0}
							<li class="flex justify-between gap-3 sm:pl-[5.25rem]"><span class="text-muted">{t('forecast.spentSoFar')}</span><span class="tabular-nums">{formatMoney(m.spent, currency)}</span></li>
						{/if}
						{#if m.usual > 0}
							<li class="flex justify-between gap-3 sm:pl-[5.25rem]">
								<span class="text-muted">{m.month === current ? t('forecast.usualRest') : t('forecast.usual')}</span>
								<span class="tabular-nums">{formatMoney(m.usual, currency)}</span>
							</li>
						{/if}
						{#each m.items as item (item.kind + item.id)}
							<li class="flex items-center gap-2.5 sm:pl-[5.25rem]">
								<CategoryIcon category={category(item.category_id)} size={24} />
								<span class="flex-1 min-w-0 truncate">{item.name}</span>
								{#if item.kind === 'bill'}<CalendarClock size={14} class="text-warning shrink-0" aria-label={t('forecast.bills')} />{:else}<Target size={14} class="text-accent shrink-0" aria-label={t('forecast.planned')} />{/if}
								<span class="tabular-nums">{formatMoney(item.amount, currency)}</span>
							</li>
						{/each}
						{#if m.spent === 0 && m.usual === 0 && m.items.length === 0}
							<li class="sm:pl-[5.25rem] text-muted">{t('forecast.nothing')}</li>
						{/if}
					</ul>
				{/if}
			</li>
		{/each}
	</ul>
</section>
