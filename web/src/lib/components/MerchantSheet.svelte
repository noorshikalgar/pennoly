<script lang="ts">
	// Adds or changes a shop and its WhatsApp number.
	import { Trash } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Merchant } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';
	import Modal from './Modal.svelte';

	let {
		merchant = null,
		onsaved,
		onclose
	}: { merchant?: Merchant | null; onsaved: (m: Merchant | null) => void; onclose: () => void } = $props();

	const start = untrack(() => merchant);
	let name = $state(start?.name ?? '');
	let phone = $state(start?.phone ? `+${start.phone}` : '');
	let note = $state(start?.note ?? '');
	let saving = $state(false);
	let error = $state('');

	async function save(e: SubmitEvent) {
		e.preventDefault();
		error = '';
		if (!name.trim()) return void (error = t('shops.needName'));
		saving = true;
		const body = { name, phone: phone.trim() || null, note: note.trim() || null };
		try {
			const m = start ? await api.updateMerchant(start.id, body) : await api.createMerchant(body);
			toast(t('settings.saved'), 'success');
			onsaved(m);
			onclose();
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}

	async function remove() {
		if (!start) return;
		const ok = await confirmDialog({
			title: t('shops.removeTitle'),
			message: t('shops.removeConfirm', { name: start.name }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteMerchant(start.id);
			onsaved(null);
			onclose();
		} catch (err) {
			reportError(err);
		}
	}
</script>

<Modal title={start ? t('shops.editTitle') : t('shops.addTitle')} {onclose}>
	<form id="shop-form" class="space-y-5" onsubmit={save}>
		<div>
			<label class="label" for="shop-name">{t('shops.name')}</label>
			<!-- svelte-ignore a11y_autofocus -->
			<input id="shop-name" class="input" bind:value={name} maxlength="60" required autofocus placeholder={t('shops.namePlaceholder')} />
		</div>
		<div>
			<label class="label" for="shop-phone">{t('shops.phone')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="shop-phone" class="input tabular-nums" type="tel" inputmode="tel" autocomplete="off" bind:value={phone} maxlength="24" placeholder="98765 43210" />
			<p class="text-xs text-muted mt-1.5">{t('shops.phoneHint')}</p>
		</div>
		<div>
			<label class="label" for="shop-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="shop-note" class="input" bind:value={note} maxlength="300" placeholder={t('shops.notePlaceholder')} />
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		{#if start}
			<button class="btn-ghost text-danger mr-auto max-sm:order-last" onclick={remove}><Trash size={17} />{t('common.delete')}</button>
		{/if}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="shop-form" disabled={saving}>{t('common.save')}</button>
	{/snippet}
</Modal>
