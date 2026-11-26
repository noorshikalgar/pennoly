<script lang="ts">
	import { ChevronLeft, ChevronRight, Download } from '@lucide/svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import Avatar from '$lib/components/Avatar.svelte';
	import BookTabs from '$lib/components/BookTabs.svelte';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import YearChart from '$lib/components/YearChart.svelte';
	import { catName, category, changes, data, member, setMonth, view } from '$lib/data.svelte';
	import { formatMoney, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { YearReport } from '$lib/types';

	const me = $derived(currentMe());
	const thisYear = Number(today().slice(0, 4));
	let year = $state(thisYear);
	let report = $state<YearReport | null>(null);
	let showAll = $state(false);

	$effect(() => {
		const y = year;
		const book = view.book;
		void changes.version;
		let cancelled = false;
		api.yearReport(y, book)
			.then((r) => !cancelled && (report = r))
			.catch(reportError);
		return () => {
			cancelled = true;
		};
	});

	const spending = $derived(report ? report.by_category.filter((c) => c.kind === 'expense') : []);
	const earning = $derived(report ? report.by_category.filter((c) => c.kind === 'income') : []);
	const saved = $derived(report ? report.income - report.expense : 0);
	const average = $derived(report && report.active_months ? Math.round(report.expense / report.active_months / 100) * 100 : 0);
	const savedShare = $derived(report && report.income > 0 ? Math.round((saved / report.income) * 100) : null);
	const lastDay = $derived(year === thisYear ? today() : `${year}-12-31`);

	/** Year totals in whole rupees: paise are noise at this scale. */
	const rupees = (paise: number) => formatMoney(Math.round(paise / 100) * 100, me.currency);

	function openMonth(month: string) {
		setMonth(month);
		goto('/');
	}
</script>

<svelte:head><title>{t('nav.reports')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-5 max-w-5xl">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div class="flex items-center gap-2">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.reports')}</h1>
			<div class="inline-flex items-center gap-1 rounded-2xl bg-surface border border-border p-1 shadow-card ml-1">
				<button class="icon-btn size-8" aria-label={t('reports.prevYear')} onclick={() => year--}><ChevronLeft size={18} /></button>
				<span class="w-12 text-center font-semibold tabular-nums" aria-live="polite">{year}</span>
				<button class="icon-btn size-8" aria-label={t('reports.nextYear')} disabled={year >= thisYear} onclick={() => year++}><ChevronRight size={18} /></button>
			</div>
		</div>
		<BookTabs />
	</div>

	{#if report}
		<div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
			<div class="card p-4">
				<div class="text-sm text-muted">{t('reports.spent')}</div>
				<div class="text-xl sm:text-2xl font-bold tabular-nums mt-0.5">{rupees(report.expense)}</div>
			</div>
			<div class="card p-4">
				<div class="text-sm text-muted">{t('reports.earned')}</div>
				<div class="text-xl sm:text-2xl font-bold tabular-nums mt-0.5 text-success">{rupees(report.income)}</div>
			</div>
			<div class="card p-4">
				<div class="text-sm text-muted">{t('reports.saved')}</div>
				<div class="text-xl sm:text-2xl font-bold tabular-nums mt-0.5 {saved < 0 ? 'text-danger' : ''}">{rupees(saved)}</div>
				{#if savedShare !== null}<div class="text-xs text-muted mt-1">{t('reports.savedShare', { pct: savedShare })}</div>{/if}
			</div>
			<div class="card p-4">
				<div class="text-sm text-muted">{t('reports.average')}</div>
				<div class="text-xl sm:text-2xl font-bold tabular-nums mt-0.5">{formatMoney(average, me.currency)}</div>
				<div class="text-xs text-muted mt-1">{t('reports.averageHint', { n: report.active_months })}</div>
			</div>
		</div>

		<section class="card p-5">
			<h2 class="font-semibold mb-3">{t('reports.byMonth')}</h2>
			{#if report.expense === 0 && report.income === 0}
				<p class="text-sm text-muted">{t('reports.empty', { year })}</p>
			{:else}
				<YearChart months={report.months} currency={me.currency} onopen={openMonth} />
			{/if}
		</section>

		<div class="grid grid-cols-1 lg:grid-cols-5 gap-4 items-start">
			<section class="card p-5 lg:col-span-3">
				<h2 class="font-semibold mb-4">{t('reports.byCategory')}</h2>
				{#if spending.length === 0}
					<p class="text-sm text-muted">{t('home.noSpending')}</p>
				{:else}
					<ul class="space-y-3.5">
						{#each showAll ? spending : spending.slice(0, 8) as row (row.category_id)}
							{@const c = category(row.category_id)}
							<li class="flex items-center gap-3">
								<CategoryIcon category={c} size={36} />
								<span class="flex-1 min-w-0">
									<span class="flex items-baseline justify-between gap-2">
										<span class="font-medium truncate">{catName(c)}</span>
										<span class="tabular-nums font-semibold shrink-0">{rupees(row.total)}</span>
									</span>
									<span class="flex items-center gap-2 mt-1.5">
										<span class="flex-1 h-1.5 rounded-full bg-surface-3 overflow-hidden">
											<span class="block h-full rounded-full" style="width:{Math.max(2, (row.total / report.expense) * 100)}%;background:{c?.color ?? 'var(--primary)'}"></span>
										</span>
										<span class="text-xs text-muted tabular-nums shrink-0 whitespace-nowrap text-right">{Math.round((row.total / report.expense) * 100)}% · {t('reports.perMonth', { amount: formatMoney(Math.round(row.total / Math.max(1, report.active_months) / 100) * 100, me.currency) })}</span>
									</span>
								</span>
							</li>
						{/each}
					</ul>
					{#if spending.length > 8}
						<button class="mt-4 text-sm font-medium text-primary hover:underline" onclick={() => (showAll = !showAll)}>
							{showAll ? t('reports.showFewer') : t('reports.showAll', { n: spending.length })}
						</button>
					{/if}
				{/if}
			</section>

			<div class="lg:col-span-2 space-y-4">
				{#if view.book !== 'personal' && data.members.length > 1 && report.by_person.length}
					<section class="card p-5">
						<h2 class="font-semibold mb-4">{t('home.whoPaid')}</h2>
						<ul class="space-y-3">
							{#each report.by_person as p (p.user_id ?? 'gone')}
								{@const m = member(p.user_id)}
								<li class="flex items-center gap-3">
									<Avatar name={m?.display_name ?? '?'} color={m?.avatar_color ?? '#94a3b8'} size={32} />
									<span class="flex-1 min-w-0 truncate">{m ? (m.id === me.id ? t('entry.me') : m.display_name) : t('home.formerMember')}</span>
									<span class="tabular-nums font-semibold">{rupees(p.total)}</span>
								</li>
							{/each}
						</ul>
					</section>
				{/if}
				{#if earning.length}
					<section class="card p-5">
						<h2 class="font-semibold mb-4">{t('reports.incomeFrom')}</h2>
						<ul class="space-y-3">
							{#each earning as row (row.category_id)}
								{@const c = category(row.category_id)}
								<li class="flex items-center gap-3">
									<CategoryIcon category={c} size={32} />
									<span class="flex-1 min-w-0 truncate">{catName(c)}</span>
									<span class="tabular-nums font-semibold">{rupees(row.total)}</span>
								</li>
							{/each}
						</ul>
					</section>
				{/if}
				<section class="card p-5">
					<h2 class="font-semibold">{t('reports.exportTitle')}</h2>
					<p class="text-sm text-muted mt-1">{t('reports.exportHint', { year })}</p>
					<a class="btn-outline mt-3" href={api.exportUrl(`${year}-01-01`, lastDay, view.book)} download>
						<Download size={17} />{t('reports.exportCsv')}
					</a>
				</section>
			</div>
		</div>
	{/if}
</div>
