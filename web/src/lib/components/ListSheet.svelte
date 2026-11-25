<script lang="ts">
	// A new shopping list (perhaps starting from an earlier one), or a list's
	// name, month and shop.
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { monthName, thisMonth } from '$lib/format';
	import { t } from '$lib/i18n/index.svelte';
	import type { Merchant, ShoppingList } from '$lib/types';
	import Modal from './Modal.svelte';
	import MonthField from './MonthField.svelte';

	let {
		list = null,
		merchants,
		earlier = [],
		onsaved,
		onclose
	}: {
		list?: ShoppingList | null;
		merchants: Merchant[];
		/** Lists a new one can copy. */
		earlier?: ShoppingList[];
		onsaved?: () => void;
		onclose: () => void;
	} = $props();

	const start = untrack(() => list);
	const month0 = thisMonth();
	let month = $state<string | null>(start ? start.month : month0);
	let name = $state(start?.name ?? t('lists.defaultName', { month: monthName(month0, 'long') }));
	let named = !!start;
	// The shop of the last list, or the only shop there is.
	let merchantId = $state<string>(
		start ? (start.merchant_id ?? '') : (untrack(() => earlier[0]?.merchant_id ?? (merchants.length === 1 ? merchants[0].id : null)) ?? '')
	);
	let copyFrom = $state<string>(untrack(() => earlier.find((l) => l.item_count > 0)?.id) ?? '');
	let saving = $state(false);
	let error = $state('');

	// Until the name is typed, it follows the month.
	$effect(() => {
		const m = month;
		if (!named && m) name = t('lists.defaultName', { month: monthName(m, 'long') });
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!name.trim()) return void (error = t('lists.needName'));
		saving = true;
		const body = { name, month, merchant_id: merchantId || null };
		try {
			if (start) {
				await api.updateList(start.id, body);
				onsaved?.();
				onclose();
			} else {
				const created = await api.createList({ ...body, copy_from: copyFrom || null });
				onclose();
				goto(`/lists/${created.id}`);
			}
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}
</script>

<Modal title={start ? t('lists.editTitle') : t('lists.addTitle')} {onclose}>
	<form id="list-form" class="space-y-5" onsubmit={save}>
		<div>
			<label class="label" for="list-name">{t('lists.name')}</label>
			<input id="list-name" class="input" bind:value={name} oninput={() => (named = true)} maxlength="60" required />
		</div>
		<div>
			<label class="label" for="list-month">{t('lists.month')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<MonthField id="list-month" label={t('lists.month')} bind:value={month} allowEmpty emptyLabel={t('lists.noMonth')} />
		</div>
		<div>
			<label class="label" for="list-shop">{t('lists.shop')}</label>
			<select id="list-shop" class="input" bind:value={merchantId}>
				<option value="">{t('lists.noShop')}</option>
				{#each merchants as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
			</select>
		</div>
		{#if !start && earlier.length}
			<div>
				<label class="label" for="list-copy">{t('lists.startWith')}</label>
				<select id="list-copy" class="input" bind:value={copyFrom}>
					<option value="">{t('lists.empty')}</option>
					{#each earlier.filter((l) => l.item_count > 0) as l (l.id)}
						<option value={l.id}>{t('lists.copyOf', { name: l.name, n: l.item_count })}</option>
					{/each}
				</select>
			</div>
		{/if}
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="list-form" disabled={saving}>{start ? t('common.save') : t('lists.create')}</button>
	{/snippet}
</Modal>
