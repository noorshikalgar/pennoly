<script lang="ts">
	import { EllipsisVertical, Lock, Pencil, Trash, Undo2, Wallet } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { category, changed } from '$lib/data.svelte';
	import { formatDate, formatMoney, monthLabel, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { Plan } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Menu, { type MenuItem } from './Menu.svelte';

	let {
		plan,
		showBook = false,
		onrecord,
		onedit
	}: { plan: Plan; showBook?: boolean; onrecord: (p: Plan) => void; onedit: (p: Plan) => void } = $props();

	const me = $derived(currentMe());
	let menu = $state<{ x: number; y: number } | null>(null);
	const done = $derived(plan.entry_id !== null);
	/** Its month has come (or gone) and nothing is recorded yet. */
	const due = $derived(!done && plan.month <= thisMonth());
	const missed = $derived(!done && plan.month < thisMonth());

	const items = $derived.by((): MenuItem[] => {
		const list: MenuItem[] = [];
		if (done) {
			list.push({ label: t('plan.editSpent'), icon: Pencil, run: () => onrecord(plan) });
			list.push({
				label: t('plan.unrecord'),
				icon: Undo2,
				run: async () => {
					const ok = await confirmDialog({
						title: t('plan.unrecord'),
						message: t('plan.unrecordConfirm', { name: plan.name }),
						confirmLabel: t('plan.unrecord'),
						danger: true
					});
					if (!ok) return;
					try {
						await api.unrecordPlan(plan.id);
						changed();
						toast(t('plan.unrecorded'), 'success');
					} catch (e) {
						reportError(e);
					}
				}
			});
		} else {
			list.push({ label: t('plan.record'), icon: Wallet, run: () => onrecord(plan) });
		}
		list.push({ label: t('plan.edit'), icon: Pencil, run: () => onedit(plan), separatorBefore: true });
		list.push({
			label: t('common.delete'),
			icon: Trash,
			danger: true,
			run: async () => {
				const ok = await confirmDialog({
					title: t('plan.removeTitle'),
					message: t(done ? 'plan.removeRecordedConfirm' : 'plan.removeConfirm', { name: plan.name }),
					confirmLabel: t('common.delete'),
					danger: true
				});
				if (!ok) return;
				try {
					await api.deletePlan(plan.id);
					changed();
				} catch (e) {
					reportError(e);
				}
			}
		});
		return list;
	});
</script>

<div class="flex items-center gap-3 px-3.5 py-3 {done ? 'opacity-70' : ''}">
	<CategoryIcon category={category(plan.category_id)} size={40} />
	<div class="flex-1 min-w-0">
		<div class="flex items-center gap-1.5 font-medium min-w-0">
			<span class="truncate">{plan.name}</span>
			{#if showBook && plan.book === 'personal'}<Lock size={13} class="text-muted shrink-0" aria-label={t('book.personal')} />{/if}
		</div>
		<div class="text-xs truncate {missed ? 'text-warning' : done ? 'text-success' : 'text-muted'}">
			{#if done}
				{t('plan.spentOn', { amount: formatMoney(plan.spent ?? 0, me.currency), date: formatDate(plan.spent_on ?? '') })}
			{:else if missed}
				{t('plan.missed', { month: monthLabel(plan.month, 'short') })}
			{:else}
				{plan.note || monthLabel(plan.month)}
			{/if}
		</div>
	</div>
	<span class="font-semibold tabular-nums shrink-0">{formatMoney(plan.amount, me.currency)}</span>
	{#if due}
		<button class="btn-primary h-9 px-3 shrink-0" onclick={() => onrecord(plan)}>{t('plan.recordShort')}</button>
	{/if}
	<button
		class="icon-btn shrink-0 -mr-1.5"
		aria-label={t('common.moreActions')}
		onclick={(e) => {
			const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
			menu = { x: r.right - 220, y: r.bottom + 4 };
		}}
	>
		<EllipsisVertical size={18} />
	</button>
</div>

{#if menu}<Menu x={menu.x} y={menu.y} {items} onclose={() => (menu = null)} />{/if}
