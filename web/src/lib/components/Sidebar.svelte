<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import { page } from '$app/state';
	import { t } from '$lib/i18n/index.svelte';
	import { NAV, isActive } from '$lib/nav';
	import { session } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';
	import Logo from './Logo.svelte';

	const me = $derived(session.me!);
	const path = $derived(page.url.pathname);
	const visible = $derived(NAV.filter((n) => !n.adminOnly || me.role === 'admin'));
	const main = $derived(visible.filter((n) => !n.secondary));
	const secondary = $derived(visible.filter((n) => n.secondary));
</script>

{#snippet link(item: (typeof NAV)[number])}
	{@const active = isActive(item.href, path)}
	<a
		href={item.href}
		onclick={() => (ui.sidebarOpen = false)}
		class="flex items-center gap-3 px-3 h-10 rounded-xl text-[0.93rem] transition-colors
			{active ? 'bg-primary-soft text-primary font-semibold' : 'text-text hover:bg-surface-2'}"
		aria-current={active ? 'page' : undefined}
	>
		<item.icon size={19} />
		{t(item.label)}
	</a>
{/snippet}

<nav class="flex flex-col h-full w-64 px-3 py-4 gap-1" aria-label="Main">
	<a href="/" class="flex items-center px-3 mb-2" aria-label="Pennoly" onclick={() => (ui.sidebarOpen = false)}>
		<Logo size={32} wordmark />
	</a>
	{#if me.household}
		<div class="px-3 mb-4 text-xs font-medium text-muted truncate">{me.household}</div>
	{:else}
		<div class="mb-3"></div>
	{/if}

	<button
		class="btn-primary h-11 justify-start px-4 mb-3 mx-1 shadow-sm"
		onclick={() => {
			ui.sidebarOpen = false;
			ui.entry = { kind: 'expense' };
		}}
	>
		<Plus size={19} />{t('entry.addExpense')}
	</button>

	{#each main as item (item.href)}{@render link(item)}{/each}

	<div class="flex-1"></div>

	{#each secondary as item (item.href)}{@render link(item)}{/each}
</nav>
