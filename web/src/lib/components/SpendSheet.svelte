<script lang="ts">
	// What was actually spent on a bill or a plan: amount, date, method and
	// who paid. Saving creates (or corrects) the linked expense.
	import { untrack } from 'svelte';
	import { data } from '$lib/data.svelte';
	import { amountInputValue, parseAmount, today } from '$lib/format';
	import { uuid } from '$lib/id';
	import { t, type MessageKey } from '$lib/i18n/index.svelte';
	import { currentMe } from '$lib/stores.svelte';
	import type { Book, Category, PayMethod, SpendInput } from '$lib/types';
	import Avatar from './Avatar.svelte';
	import CategoryIcon from './CategoryIcon.svelte';
	import Modal from './Modal.svelte';

	let {
		title,
		name,
		subtitle,
		category,
		book,
		amount: initialAmount,
		amountLabel = t('entry.amount'),
		amountHint = '',
		/** Select the amount on open, ready to type over. */
		selectAmount = false,
		date: initialDate = null,
		method: initialMethod = null,
		paidBy: initialPaidBy = null,
		saveLabel,
		onsave,
		onclose
	}: {
		title: string;
		name: string;
		subtitle: string;
		category: Category | undefined;
		book: Book;
		amount: number;
		amountLabel?: string;
		amountHint?: string;
		selectAmount?: boolean;
		date?: string | null;
		method?: PayMethod | null;
		paidBy?: string | null;
		saveLabel: string;
		onsave: (input: SpendInput) => Promise<void>;
		onclose: () => void;
	} = $props();

	const me = $derived(currentMe());
	let amountText = $state(untrack(() => amountInputValue(initialAmount)));
	let date = $state(untrack(() => initialDate ?? today()));
	let paidBy = $state(untrack(() => initialPaidBy ?? currentMe().id));
	let method = $state<PayMethod | null>(untrack(() => initialMethod));
	let note = $state('');
	let saving = $state(false);
	let error = $state('');
	let input: HTMLInputElement;

	const amount = $derived(parseAmount(amountText));

	$effect(() => {
		if (untrack(() => selectAmount)) queueMicrotask(() => input?.select());
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (amount === null) return void (error = t('entry.amountInvalid'));
		saving = true;
		try {
			await onsave({
				amount,
				date,
				method,
				paid_by: book === 'family' ? paidBy : null,
				note: note.trim() || null,
				entry_id: uuid()
			});
			onclose();
		} catch {
			/* onsave reported it */
		} finally {
			saving = false;
		}
	}
</script>

<Modal {title} {onclose}>
	<form id="spend-form" class="space-y-5" onsubmit={save}>
		<div class="flex items-center gap-3">
			<CategoryIcon {category} size={44} />
			<div class="min-w-0">
				<div class="font-semibold truncate">{name}</div>
				<div class="text-sm text-muted">{subtitle}</div>
			</div>
		</div>

		<div>
			<label class="label" for="spend-amount">{amountLabel}</label>
			<div class="flex items-center gap-2 rounded-2xl border-2 border-border focus-within:border-primary px-4 h-16">
				<span class="text-2xl font-semibold text-muted">₹</span>
				<!-- svelte-ignore a11y_autofocus -->
				<input
					bind:this={input}
					id="spend-amount"
					class="flex-1 min-w-0 bg-transparent text-3xl font-bold tabular-nums outline-none"
					inputmode="decimal"
					autocomplete="off"
					autofocus
					bind:value={amountText}
				/>
			</div>
			{#if amountHint}<p class="text-xs text-muted mt-1.5">{amountHint}</p>{/if}
		</div>

		<div class="grid sm:grid-cols-2 gap-4">
			<div>
				<label class="label" for="spend-date">{t('bills.paidOn')}</label>
				<input id="spend-date" class="input" type="date" bind:value={date} required />
			</div>
			<div>
				<label class="label" for="spend-method">{t('entry.method')}</label>
				<select id="spend-method" class="input" bind:value={method}>
					<option value={null}>-</option>
					{#each ['cash', 'upi', 'card', 'bank'] as m (m)}<option value={m}>{t(`method.${m}` as MessageKey)}</option>{/each}
				</select>
			</div>
		</div>

		{#if book === 'family' && data.members.length > 1}
			<div>
				<span class="label">{t('entry.paidBy')}</span>
				<div class="flex flex-wrap gap-2">
					{#each data.members as m (m.id)}
						<button type="button" class="chip pl-1.5 {paidBy === m.id ? 'chip-on' : ''}" onclick={() => (paidBy = m.id)}>
							<Avatar name={m.display_name} color={m.avatar_color} size={24} />{m.id === me.id ? t('entry.me') : m.display_name}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<div>
			<label class="label" for="spend-note">{t('entry.note')} <span class="text-muted font-normal">· {t('common.optional')}</span></label>
			<input id="spend-note" class="input" bind:value={note} maxlength="500" placeholder={name} />
		</div>
		{#if error}<p class="text-sm text-danger bg-danger-soft rounded-xl px-3.5 py-2.5" role="alert">{error}</p>{/if}
	</form>
	{#snippet footer()}
		<button class="btn-ghost" onclick={onclose}>{t('common.cancel')}</button>
		<button class="btn-primary" form="spend-form" disabled={saving}>{saveLabel}</button>
	{/snippet}
</Modal>
