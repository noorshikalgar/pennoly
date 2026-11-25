<script lang="ts">
	import { Lock } from '@lucide/svelte';
	import { catName, category, data, member } from '$lib/data.svelte';
	import { dayLabel, formatMoney, today } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, session } from '$lib/stores.svelte';
	import type { Entry } from '$lib/types';
	import { ui } from '$lib/ui.svelte';
	import Avatar from './Avatar.svelte';
	import CategoryIcon from './CategoryIcon.svelte';

	let { entries }: { entries: Entry[] } = $props();

	const me = $derived(currentMe());
	/** Show who paid only when more than one person uses Pennoly. */
	const many = $derived(data.members.length > 1);
	const days = $derived.by(() => {
		const groups: { date: string; items: Entry[]; spent: number }[] = [];
		for (const e of entries) {
			let g = groups[groups.length - 1];
			if (!g || g.date !== e.date) {
				g = { date: e.date, items: [], spent: 0 };
				groups.push(g);
			}
			g.items.push(e);
			if (e.kind === 'expense') g.spent += e.amount;
		}
		return groups;
	});

	function dayName(date: string) {
		if (date === today()) return t('entry.today');
		return dayLabel(date);
	}

	const methodLabel = (m: string | null) => (m ? t(`method.${m}` as 'method.cash') : '');
</script>

<div class="space-y-5">
	{#each days as day (day.date)}
		<section>
			<div class="flex items-baseline justify-between px-1 mb-1.5">
				<h3 class="text-sm font-semibold text-muted">{dayName(day.date)}</h3>
				{#if day.spent}<span class="text-xs text-muted tabular-nums">{formatMoney(day.spent, me.currency)}</span>{/if}
			</div>
			<ul class="card divide-y divide-border overflow-hidden">
				{#each day.items as e (e.id)}
					{@const c = category(e.category_id)}
					{@const payer = member(e.paid_by)}
					<li>
						<button class="w-full flex items-center gap-3 px-3.5 py-3 text-left hover:bg-surface-2 transition-colors" onclick={() => (ui.entry = { kind: e.kind, edit: e })}>
							<CategoryIcon category={c} size={40} />
							<span class="flex-1 min-w-0">
								<span class="flex items-center gap-1.5 font-medium truncate">
									{catName(c)}
									{#if e.book === 'personal'}<Lock size={13} class="text-muted shrink-0" aria-label={t('book.personal')} />{/if}
								</span>
								<span class="flex items-center gap-1.5 text-xs text-muted min-w-0">
									{#if e.book === 'family' && payer && many}
										<Avatar name={payer.display_name} color={payer.avatar_color} size={16} />
										<span class="shrink-0">{payer.id === me.id ? t('entry.me') : payer.display_name.split(' ')[0]}</span>
										{#if e.note || e.method}<span aria-hidden="true">·</span>{/if}
									{/if}
									{#if e.note}<span class="truncate">{e.note}</span>{/if}
									{#if e.method}{#if e.note}<span aria-hidden="true">·</span>{/if}<span class="shrink-0">{methodLabel(e.method)}</span>{/if}
								</span>
							</span>
							<span class="font-semibold tabular-nums shrink-0 {e.kind === 'income' ? 'text-success' : ''}">
								{e.kind === 'income' ? '+' : ''}{formatMoney(e.amount, me.currency)}
							</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/each}
</div>

