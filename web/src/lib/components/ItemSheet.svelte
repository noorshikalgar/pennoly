<script lang="ts">
	// Changes one item on a list: name, how much, section, price, note.
	import { Trash } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { amountInputValue, parseAmount } from '$lib/format';
	import { SECTIONS, UNITS, sectionName, unitName } from '$lib/grocery';
	import { t } from '$lib/i18n/index.svelte';
	import type { ItemInput, ListItem, Section, Unit } from '$lib/types';
	import Modal from './Modal.svelte';

	let {
		item,
		onsave,
		onremove,
		onclose
	}: { item: ListItem; onsave: (input: ItemInput) => void; onremove: () => void; onclose: () => void } = $props();

	const start = untrack(() => item);
	let name = $state(start.name);
	let qtyText = $state(start.qty === null ? '' : String(start.qty));
	let unit = $state<Unit | ''>(start.unit ?? '');
	let section = $state<Section>(start.section);
	let priceText = $state(start.price ? amountInputValue(start.price) : '');
	let note = $state(start.note ?? '');
	let error = $state('');

	function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!name.trim()) return void (error = t('lists.needItemName'));
		const qty = qtyText.trim() ? Number(qtyText.replace(',', '.')) : null;
		if (qty !== null && !(qty > 0 && qty <= 100000)) return void (error = t('lists.badQty'));
		const price = priceText.trim() ? parseAmount(priceText) : null;
		if (priceText.trim() && price === null) return void (error = t('entry.amountInvalid'));
		onsave({ name: name.trim(), qty, unit: unit || null, section, price, note: note.trim() || null, checked: start.checked });
		onclose();
	}
</script>

<Modal title={t('lists.editItem')} {onclose}>
	<form id="item-form" class="space-y-5" onsubmit={save}>
		<div>
			<label class="label" for="item-name">{t('lists.itemName')}</label>
			<input id="item-name" class="input" bind:value={name} maxlength="80" required />
		</div>
		<div class="grid grid-cols-2 gap-4">
			<div>
				<label class="label" for="item-qty">{t('lists.qty')}</label>
				<input id="item-qty" class="input tabular-nums" inputmode="decimal" autocomplete="off" bind:value={qtyText} placeholder="1" />
			</div>
			<div>
				<label class="label" for="item-unit">{t('lists.unit')}</label>
				<select id="item-unit" class="input" bind:value={unit}>
					<option value="">-</option>
					{#each UNITS as u (u)}<option value={u}>{unitName(u)}</option>{/each}
				</select>
			</div>
		</div>
		<div class="grid grid-cols-2 gap-4">
			<div>
				<label class="label" for="item-section">{t('lists.section')}</label>
				<select id="item-section" class="input" bind:value={section}>
					{#each SECTIONS as s (s.id)}<option value={s.id}>{sectionName(s.id)}</option>{/each}
				</select>
			</div>
			<div>
				<label class="label" for="item-price">{t('lists.price')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
				<div class="relative">
					<span class="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted">₹</span>
					<input id="item-price" class="input pl-8 tabular-nums" inputmode="decimal" autocomplete="off" bind:value={priceText} placeholder="0" />
				</div>
			</div>
		</div>
		<div>
			<label class="label" for="item-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="item-note" class="input" bind:value={note} maxlength="200" placeholder={t('lists.itemNotePlaceholder')} />
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button
			class="btn-ghost text-danger mr-auto max-sm:order-last"
			onclick={() => {
				onremove();
				onclose();
			}}><Trash size={17} />{t('lists.removeItem')}</button
		>
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="item-form">{t('common.save')}</button>
	{/snippet}
</Modal>
