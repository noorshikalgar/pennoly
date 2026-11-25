<script lang="ts">
	import { ChevronDown, ChevronRight, MessageCircle, Pencil, Plus, ShoppingBasket, Store } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import ListSheet from '$lib/components/ListSheet.svelte';
	import MerchantSheet from '$lib/components/MerchantSheet.svelte';
	import { changes } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel, relativeTime } from '$lib/format';
	import { whatsappUrl } from '$lib/grocery';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Merchant, ShoppingList } from '$lib/types';

	const me = $derived(currentMe());
	let lists = $state<ShoppingList[] | null>(null);
	let merchants = $state<Merchant[]>([]);
	let creating = $state(false);
	let editingShop = $state<Merchant | null | undefined>(undefined);
	let showDone = $state(false);

	function load() {
		Promise.all([api.lists(), api.merchants()])
			.then(([l, m]) => {
				lists = l;
				merchants = m;
			})
			.catch(reportError);
	}

	$effect(() => {
		void changes.version;
		load();
	});

	const open = $derived((lists ?? []).filter((l) => !l.entry_id));
	const done = $derived((lists ?? []).filter((l) => l.entry_id));
	const shop = (id: string | null) => merchants.find((m) => m.id === id);
	const phoneText = (p: string) => (p.startsWith('91') && p.length === 12 ? `+91 ${p.slice(2, 7)} ${p.slice(7)}` : `+${p}`);
</script>

<svelte:head><title>{t('nav.lists')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 space-y-5 max-w-3xl">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('nav.lists')}</h1>
		<button class="btn-primary" onclick={() => (creating = true)}><Plus size={18} />{t('lists.add')}</button>
	</div>

	{#if lists && lists.length === 0}
		<div class="card p-8 text-center">
			<div class="mx-auto size-14 rounded-2xl bg-primary-soft text-primary grid place-items-center mb-4"><ShoppingBasket size={28} /></div>
			<h2 class="text-lg font-semibold">{t('lists.emptyTitle')}</h2>
			<p class="text-muted mt-1.5 max-w-sm mx-auto">{t('lists.emptyText')}</p>
			<button class="btn-primary mt-5" onclick={() => (creating = true)}><Plus size={18} />{t('lists.add')}</button>
		</div>
	{:else if open.length}
		<ul class="grid sm:grid-cols-2 gap-3">
			{#each open as l (l.id)}
				{@const m = shop(l.merchant_id)}
				<li>
					<a class="card block p-4 hover:shadow-md transition-shadow" href="/lists/{l.id}">
						<span class="flex items-start justify-between gap-2">
							<span class="min-w-0">
								<span class="block font-semibold truncate">{l.name}</span>
								<span class="block text-xs text-muted truncate">
									{#if m}{m.name} · {/if}{t('lists.changed', { when: relativeTime(l.updated_at) })}
								</span>
							</span>
							<ChevronRight size={18} class="text-muted shrink-0 mt-0.5" />
						</span>
						<span class="block mt-3 h-1.5 rounded-full bg-surface-3 overflow-hidden">
							<span class="block h-full rounded-full bg-success" style="width:{l.item_count ? (l.checked_count / l.item_count) * 100 : 0}%"></span>
						</span>
						<span class="flex justify-between gap-2 mt-2 text-xs text-muted">
							<span>{t('lists.progress', { done: l.checked_count, n: l.item_count })}</span>
							{#if l.estimate}<span class="tabular-nums">{t('lists.estimate', { amount: formatMoney(l.estimate, me.currency) })}</span>{/if}
						</span>
					</a>
				</li>
			{/each}
		</ul>
	{/if}

	<section class="card overflow-hidden">
		<div class="flex items-center justify-between gap-3 px-5 pt-4 pb-3">
			<div class="min-w-0">
				<h2 class="font-semibold">{t('shops.title')}</h2>
				<p class="text-xs text-muted">{t('shops.hint')}</p>
			</div>
			<button class="btn-outline h-9 px-3 shrink-0" onclick={() => (editingShop = null)}><Plus size={16} />{t('shops.add')}</button>
		</div>
		{#if merchants.length}
			<ul class="divide-y divide-border border-t border-border">
				{#each merchants as m (m.id)}
					<li class="flex items-center gap-3 px-5 py-3">
						<span class="size-9 rounded-xl bg-surface-2 text-muted grid place-items-center shrink-0"><Store size={18} /></span>
						<span class="flex-1 min-w-0">
							<span class="block font-medium truncate">{m.name}</span>
							<span class="block text-xs text-muted truncate tabular-nums">{m.phone ? phoneText(m.phone) : t('shops.noPhone')}{m.note ? ` · ${m.note}` : ''}</span>
						</span>
						{#if m.phone}
							<a class="icon-btn text-success" href={whatsappUrl(m.phone, '')} target="_blank" rel="noopener noreferrer" aria-label={t('shops.chat', { name: m.name })}><MessageCircle size={18} /></a>
						{/if}
						<button class="icon-btn" aria-label={t('shops.editTitle')} onclick={() => (editingShop = m)}><Pencil size={16} /></button>
					</li>
				{/each}
			</ul>
		{/if}
	</section>

	{#if done.length}
		<section class="card overflow-hidden">
			<button class="w-full flex items-center justify-between px-5 py-3.5 text-sm font-semibold" aria-expanded={showDone} onclick={() => (showDone = !showDone)}>
				{t('lists.doneLists', { n: done.length })}
				<ChevronDown size={16} class="text-muted transition-transform {showDone ? 'rotate-180' : ''}" />
			</button>
			{#if showDone}
				<ul class="divide-y divide-border border-t border-border">
					{#each done as l (l.id)}
						<li>
							<a class="flex items-center gap-3 px-5 py-3 hover:bg-surface-2" href="/lists/{l.id}">
								<span class="flex-1 min-w-0">
									<span class="block font-medium truncate">{l.name}</span>
									<span class="block text-xs text-muted">{l.month ? monthLabel(l.month) : ''}{l.month && l.spent_on ? ' · ' : ''}{l.spent_on ? t('lists.shoppedOn', { date: formatDate(l.spent_on) }) : ''}</span>
								</span>
								<span class="font-semibold tabular-nums">{formatMoney(l.spent ?? 0, me.currency)}</span>
							</a>
						</li>
					{/each}
				</ul>
			{/if}
		</section>
	{/if}
</div>

{#if creating}<ListSheet {merchants} earlier={lists ?? []} onclose={() => (creating = false)} />{/if}
{#if editingShop !== undefined}<MerchantSheet merchant={editingShop} onsaved={load} onclose={() => (editingShop = undefined)} />{/if}
