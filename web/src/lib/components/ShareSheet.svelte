<script lang="ts">
	// Sends a list to the shop: on WhatsApp (straight to the shop's chat
	// when it has a number), through the phone's share sheet, or copied.
	import { Copy, MessageCircle, Share2 } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { copyText } from '$lib/actions';
	import { formatMoney } from '$lib/format';
	import { shopMessage, whatsappUrl } from '$lib/grocery';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { ListItem, Merchant } from '$lib/types';
	import Modal from './Modal.svelte';
	import Switch from './Switch.svelte';

	let {
		title,
		items,
		merchant,
		onclose
	}: { title: string; items: ListItem[]; merchant: Merchant | null; onclose: () => void } = $props();

	const me = $derived(currentMe());
	let withTicked = $state(false);
	let withPrices = $state(false);
	const all = untrack(() => items);
	const chosen = $derived(withTicked ? all : all.filter((i) => !i.checked));
	const text = $derived(
		shopMessage({ title, household: me.household ?? '', items: chosen, withPrices, formatPrice: (p) => formatMoney(p, me.currency) })
	);
	const canShare = typeof navigator !== 'undefined' && 'share' in navigator;

	async function share() {
		try {
			await navigator.share({ text });
		} catch {
			/* cancelled */
		}
	}
</script>

<Modal title={t('lists.sendTitle')} {onclose}>
	<div class="space-y-4">
		<pre
			class="whitespace-pre-wrap break-words font-sans text-sm bg-surface-2 rounded-2xl p-4 max-h-[40dvh] overflow-y-auto"
			aria-label={t('lists.messagePreview')}>{text}</pre>
		{#if all.some((i) => i.checked)}
			<Switch bind:checked={withTicked} label={t('lists.includeTicked')} />
		{/if}
		{#if all.some((i) => i.price)}
			<Switch bind:checked={withPrices} label={t('lists.includePrices')} />
		{/if}
		{#if chosen.length === 0}<p class="text-sm text-muted">{t('lists.nothingToSend')}</p>{/if}
		<div class="grid gap-2">
			{#if merchant?.phone}
				<a class="btn-primary justify-center {chosen.length ? '' : 'pointer-events-none opacity-50'}" href={whatsappUrl(merchant.phone, text)} target="_blank" rel="noopener noreferrer" onclick={onclose}>
					<MessageCircle size={18} />{t('lists.whatsappShop', { name: merchant.name })}
				</a>
			{/if}
			<a class="{merchant?.phone ? 'btn-outline' : 'btn-primary'} justify-center {chosen.length ? '' : 'pointer-events-none opacity-50'}" href={whatsappUrl(null, text)} target="_blank" rel="noopener noreferrer" onclick={onclose}>
				<MessageCircle size={18} />{merchant?.phone ? t('lists.whatsappSomeone') : t('lists.whatsapp')}
			</a>
			<div class="grid grid-cols-2 gap-2">
				{#if canShare}<button class="btn-outline justify-center" disabled={!chosen.length} onclick={share}><Share2 size={17} />{t('lists.share')}</button>{/if}
				<button
					class="btn-outline justify-center {canShare ? '' : 'col-span-2'}"
					disabled={!chosen.length}
					onclick={() => copyText(text).then((ok) => toast(ok ? t('lists.copied') : t('lists.copyFailed'), ok ? 'success' : 'error'))}><Copy size={17} />{t('lists.copy')}</button
				>
			</div>
		</div>
		{#if merchant && !merchant.phone}<p class="text-xs text-muted">{t('lists.noPhoneHint', { name: merchant.name })}</p>{/if}
	</div>
</Modal>
