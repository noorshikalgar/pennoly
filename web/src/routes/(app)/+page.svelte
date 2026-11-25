<script lang="ts">
	import { t } from '$lib/i18n/index.svelte';
	import { session } from '$lib/stores.svelte';

	const me = $derived(session.me!);
	const hour = new Date().getHours();
	const greeting = $derived(hour < 12 ? t('home.morning') : hour < 17 ? t('home.afternoon') : t('home.evening'));
</script>

<svelte:head><title>{t('nav.home')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1">
	<h1 class="text-2xl sm:text-3xl font-bold tracking-tight">{greeting}, {me.display_name.split(' ')[0]}</h1>
	<p class="text-muted mt-1">{t('app.tagline')}</p>
</div>
