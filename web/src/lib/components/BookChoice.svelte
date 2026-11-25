<script lang="ts">
	// Family or personal, for anything that belongs to a book.
	import { Lock, Users } from '@lucide/svelte';
	import { t } from '$lib/i18n/index.svelte';
	import type { Book } from '$lib/types';

	let { value = $bindable(), disabled = false }: { value: Book; disabled?: boolean } = $props();
</script>

<div>
	<span class="label">{t('entry.book')}</span>
	<div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label={t('entry.book')}>
		<button type="button" role="radio" aria-checked={value === 'family'} {disabled} class="chip justify-center {value === 'family' ? 'chip-on' : ''}" onclick={() => (value = 'family')}>
			<Users size={15} />{t('book.family')}
		</button>
		<button type="button" role="radio" aria-checked={value === 'personal'} {disabled} class="chip justify-center {value === 'personal' ? 'chip-on' : ''}" onclick={() => (value = 'personal')}>
			<Lock size={15} />{t('book.personal')}
		</button>
	</div>
</div>
