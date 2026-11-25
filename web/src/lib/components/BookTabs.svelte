<script lang="ts">
	import { setBook, view } from '$lib/data.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import type { BookFilter } from '$lib/types';

	const tabs: { id: BookFilter; label: () => string }[] = [
		{ id: 'all', label: () => t('book.all') },
		{ id: 'family', label: () => t('book.family') },
		{ id: 'personal', label: () => t('book.mine') }
	];
</script>

<div class="inline-flex rounded-2xl bg-surface-2 p-1" role="tablist" aria-label={t('book.label')}>
	{#each tabs as tab (tab.id)}
		<button
			role="tab"
			aria-selected={view.book === tab.id}
			class="px-3.5 h-9 rounded-xl text-sm font-medium transition-colors
				{view.book === tab.id ? 'bg-surface text-text shadow-sm' : 'text-muted hover:text-text'}"
			onclick={() => setBook(tab.id)}>{tab.label()}</button
		>
	{/each}
</div>
