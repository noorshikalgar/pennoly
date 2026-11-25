<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import BottomNav from '$lib/components/BottomNav.svelte';
	import Sidebar from '$lib/components/Sidebar.svelte';
	import TopBar from '$lib/components/TopBar.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { session } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';

	let { children } = $props();
</script>

{#if session.me}
	<div class="min-h-dvh lg:flex">
		<aside class="hidden lg:block sticky top-0 h-dvh shrink-0 overflow-y-auto">
			<Sidebar />
		</aside>

		{#if ui.sidebarOpen}
			<div class="lg:hidden fixed inset-0 z-50">
				<button
					class="absolute inset-0 bg-[var(--overlay)] cursor-default"
					aria-label={t('common.close')}
					onclick={() => (ui.sidebarOpen = false)}
					transition:fade={{ duration: 150 }}
				></button>
				<div class="absolute inset-y-0 left-0 bg-surface shadow-2xl overflow-y-auto pt-[env(safe-area-inset-top)]" transition:fly={{ x: -280, duration: 200 }}>
					<Sidebar />
				</div>
			</div>
		{/if}

		<div class="flex-1 min-w-0 flex flex-col">
			<TopBar />
			<main class="flex-1 px-4 lg:px-8 pb-28 lg:pb-10 w-full max-w-[1400px]">
				{@render children()}
			</main>
		</div>
	</div>

	<BottomNav />
{/if}
