<script lang="ts">
	// Spending per day of a month as simple bars (hand-drawn SVG).
	import { formatMoney, formatMoneyShort, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { session } from '$lib/stores.svelte';
	import type { Summary } from '$lib/types';

	let { month, days }: { month: string; days: Summary['by_day'] } = $props();

	const currency = $derived(session.me?.currency ?? 'INR');
	const count = $derived.by(() => {
		const [y, m] = month.split('-').map(Number);
		return new Date(y, m, 0).getDate();
	});
	const totals = $derived.by(() => {
		const out = new Array<number>(count).fill(0);
		for (const d of days) out[Number(d.date.slice(8, 10)) - 1] = d.total;
		return out;
	});
	const max = $derived(Math.max(1, ...totals));
	const todayDay = $derived(today().startsWith(month) ? Number(today().slice(8, 10)) : 0);
	let hover = $state<number | null>(null);

	const W = 310;
	const H = 110;
	const gap = 2;
	const bar = $derived((W - gap * (count - 1)) / count);
</script>

<div class="relative">
	<svg viewBox="0 0 {W} {H + 16}" class="w-full h-auto" role="img" aria-label={t('home.byDay')}>
		{#each totals as v, i (i)}
			{@const h = v ? Math.max(3, (v / max) * H) : 0}
			<rect
				x={i * (bar + gap)}
				y={H - h}
				width={bar}
				height={h || 1.5}
				rx={Math.min(2.5, bar / 2)}
				class={v ? (i + 1 === todayDay ? 'fill-primary' : 'fill-primary/45') : 'fill-surface-3'}
				role="presentation"
				onmouseenter={() => (hover = i)}
				onmouseleave={() => (hover = null)}
			/>
		{/each}
		{#each [1, 8, 15, 22, count] as d (d)}
			<text x={(d - 1) * (bar + gap) + bar / 2} y={H + 13} text-anchor="middle" class="fill-muted text-[9px]">{d}</text>
		{/each}
	</svg>
	<div class="flex justify-between text-xs text-muted mt-1">
		<span>{hover !== null ? `${hover + 1}: ${formatMoney(totals[hover], currency)}` : t('home.peakDay', { amount: formatMoneyShort(max === 1 ? 0 : max, currency) })}</span>
	</div>
</div>
