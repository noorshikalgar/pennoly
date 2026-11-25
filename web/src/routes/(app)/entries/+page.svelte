<script lang="ts">
	import { Plus, Search, X } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import BookTabs from '$lib/components/BookTabs.svelte';
	import EntryList from '$lib/components/EntryList.svelte';
	import MonthPicker from '$lib/components/MonthPicker.svelte';
	import { catName, changes, data, view } from '$lib/data.svelte';
	import { formatMoney } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, session } from '$lib/stores.svelte';
	import type { Entry, EntryKind } from '$lib/types';
	import { ui } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	let entries = $state<Entry[]>([]);
	let loading = $state(true);
	let kind = $state<EntryKind | ''>('');
	let categoryId = $state(untrack(() => page.url.searchParams.get('category') ?? ''));
	let paidBy = $state('');
	let search = $state('');
	let debounced = $state('');
	let timer: ReturnType<typeof setTimeout>;

	$effect(() => {
		const q = search;
		clearTimeout(timer);
		timer = setTimeout(() => (debounced = q.trim()), 250);
		return () => clearTimeout(timer);
	});

	// Keep the category filter in the address, so Back and shared links work.
	$effect(() => {
		const c = categoryId;
		untrack(() => {
			const url = new URL(page.url.href);
			if (c) url.searchParams.set('category', c);
			else url.searchParams.delete('category');
			if (url.search !== page.url.search) goto(url.pathname + url.search, { replace: true, reset: false });
		});
	});

	$effect(() => {
		const params = {
			month: view.month,
			book: view.book,
			kind: kind || undefined,
			category: categoryId || undefined,
			paid_by: paidBy || undefined,
			q: debounced || undefined
		};
		void changes.version;
		let cancelled = false;
		loading = true;
		api.entries(params)
			.then((e) => !cancelled && (entries = e))
			.catch(reportError)
			.finally(() => !cancelled && (loading = false));
		return () => {
			cancelled = true;
		};
	});

	const spent = $derived(entries.filter((e) => e.kind === 'expense').reduce((s, e) => s + e.amount, 0));
	const received = $derived(entries.filter((e) => e.kind === 'income').reduce((s, e) => s + e.amount, 0));
	const filtered = $derived(!!(kind || categoryId || paidBy || debounced));
	const usableCategories = $derived(
		data.categories.filter((c) => !kind || c.kind === kind).sort((a, b) => (a.kind === b.kind ? a.sort - b.sort : a.kind === 'expense' ? -1 : 1))
	);

	function clearFilters() {
		kind = '';
		categoryId = '';
		paidBy = '';
		search = '';
	}
</script>

<svelte:head><title>{t('nav.entries')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-4 max-w-3xl">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div class="flex flex-wrap items-center gap-2"><MonthPicker /></div>
		<BookTabs />
	</div>

	<div class="flex flex-wrap gap-2">
		<div class="relative flex-1 min-w-[12rem]">
			<Search size={17} class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted pointer-events-none" />
			<input class="input pl-10" type="search" placeholder={t('entries.search')} aria-label={t('entries.search')} bind:value={search} />
		</div>
		<div class="grid grid-cols-2 sm:flex gap-2 w-full sm:w-auto">
		<select class="input sm:w-auto min-w-0" bind:value={kind} aria-label={t('entry.kind')}>
			<option value="">{t('entries.allKinds')}</option>
			<option value="expense">{t('entries.expenses')}</option>
			<option value="income">{t('entries.income')}</option>
		</select>
		<select class="input sm:w-auto sm:max-w-[12rem] min-w-0" bind:value={categoryId} aria-label={t('entry.category')}>
			<option value="">{t('entries.allCategories')}</option>
			{#each usableCategories as c (c.id)}<option value={c.id}>{catName(c)}</option>{/each}
		</select>
		{#if view.book !== 'personal' && data.members.length > 1}
			<select class="input sm:w-auto min-w-0 col-span-2" bind:value={paidBy} aria-label={t('entry.paidBy')}>
				<option value="">{t('entries.everyone')}</option>
				{#each data.members as m (m.id)}<option value={m.id}>{m.id === me.id ? t('entry.me') : m.display_name}</option>{/each}
			</select>
		{/if}
		</div>
	</div>

	<div class="flex flex-wrap items-center gap-x-4 gap-y-1 text-sm">
		<span class="text-muted">{t('entries.count', { n: entries.length })}</span>
		{#if spent}<span>{t('entries.spent')} <b class="tabular-nums">{formatMoney(spent, me.currency)}</b></span>{/if}
		{#if received}<span>{t('entries.received')} <b class="tabular-nums text-success">{formatMoney(received, me.currency)}</b></span>{/if}
		{#if filtered}<button class="inline-flex items-center gap-1 text-primary font-medium hover:underline" onclick={clearFilters}><X size={15} />{t('entries.clear')}</button>{/if}
	</div>

	{#if !loading && entries.length === 0}
		<div class="card p-8 text-center">
			<p class="text-muted">{filtered ? t('entries.noMatch') : t('entries.empty')}</p>
			{#if !filtered}
				<button class="btn-primary mt-4" onclick={() => (ui.entry = { kind: 'expense' })}><Plus size={18} />{t('entry.addExpense')}</button>
			{/if}
		</div>
	{:else}
		<EntryList {entries} />
	{/if}
</div>
