<script lang="ts">
	// Spending and income for each month of a year: paired bars on one
	// axis. Hover or tap a month for its numbers.
	import { formatMoney, formatMoneyShort, monthLabel, monthName } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';

	let {
		months,
		currency,
		onopen
	}: { months: { month: string; expense: number; income: number }[]; currency: string; onopen: (month: string) => void } = $props();

	let active = $state<string | null>(null);

	/** A round top for the axis, and three gridlines under it. */
	const top = $derived.by(() => {
		const max = Math.max(1, ...months.map((m) => Math.max(m.expense, m.income)));
		const step = 10 ** Math.floor(Math.log10(max / 3));
		return Math.ceil(max / step / 3) * step * 3;
	});
	const ticks = $derived([top, (top * 2) / 3, top / 3]);
	const shown = $derived(months.find((m) => m.month === active) ?? null);
	const pct = (n: number) => `${(n / top) * 100}%`;
</script>

<div>
	<ul class="flex gap-4 text-xs text-muted mb-3">
		<li class="inline-flex items-center gap-1.5"><span class="size-2.5 rounded-sm bg-chart-spend"></span>{t('reports.spent')}</li>
		<li class="inline-flex items-center gap-1.5"><span class="size-2.5 rounded-sm bg-chart-income"></span>{t('reports.earned')}</li>
	</ul>

	<div class="relative h-48 sm:h-56 pl-11">
		<!-- Gridlines and the axis labels -->
		{#each ticks as tick (tick)}
			<div class="absolute left-11 right-0 border-t border-border/70" style="bottom:{pct(tick)}">
				<span class="absolute -left-11 -translate-y-1/2 w-10 text-right text-[0.65rem] text-muted tabular-nums">{formatMoneyShort(tick, currency)}</span>
			</div>
		{/each}
		<div class="absolute left-11 right-0 bottom-0 border-t border-border"></div>

		<div class="relative h-full flex items-end gap-0.5 sm:gap-1.5" role="group" aria-label={t('reports.byMonth')}>
			{#each months as m (m.month)}
				<button
					class="flex-1 h-full flex items-end justify-center gap-0.5 rounded-t-md transition-colors {active === m.month ? 'bg-surface-2' : 'hover:bg-surface-2/60'}"
					aria-label="{monthLabel(m.month)}: {t('reports.spent')} {formatMoney(m.expense, currency)}, {t('reports.earned')} {formatMoney(m.income, currency)}"
					onmouseenter={() => (active = m.month)}
					onfocus={() => (active = m.month)}
					onclick={() => (active === m.month ? onopen(m.month) : (active = m.month))}
				>
					<span class="w-[38%] max-w-3.5 rounded-t-[4px] bg-chart-spend" style="height:{m.expense ? `max(2px, ${pct(m.expense)})` : '0'}"></span>
					<span class="w-[38%] max-w-3.5 rounded-t-[4px] bg-chart-income" style="height:{m.income ? `max(2px, ${pct(m.income)})` : '0'}"></span>
				</button>
			{/each}
		</div>
	</div>
	<div class="flex gap-0.5 sm:gap-1.5 pl-11 mt-1.5" aria-hidden="true">
		{#each months as m, i (m.month)}
			<!-- On a phone, every other month: twelve names do not fit. -->
			<span class="flex-1 text-center text-[0.65rem] text-muted whitespace-nowrap {i % 2 && active !== m.month ? 'max-sm:invisible' : ''} {active === m.month ? 'font-semibold text-text' : ''}">{monthName(m.month, 'short').slice(0, 3)}</span>
		{/each}
	</div>

	<!-- What the hovered or tapped month holds -->
	<div class="mt-3 min-h-11 rounded-xl bg-surface-2 px-3.5 py-2.5 text-sm flex flex-wrap items-center gap-x-4 gap-y-1" aria-live="polite">
		{#if shown}
			<span class="font-semibold">{monthLabel(shown.month)}</span>
			<span><span class="text-muted">{t('reports.spent')}</span> <span class="tabular-nums font-medium">{formatMoney(shown.expense, currency)}</span></span>
			<span><span class="text-muted">{t('reports.earned')}</span> <span class="tabular-nums font-medium">{formatMoney(shown.income, currency)}</span></span>
			<button class="ml-auto text-primary font-medium hover:underline" onclick={() => onopen(shown.month)}>{t('reports.openMonth')}</button>
		{:else}
			<span class="text-muted">{t('reports.pickMonth')}</span>
		{/if}
	</div>
</div>
