<script lang="ts">
	import { fade, fly } from 'svelte/transition';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Plus } from '@lucide/svelte';
	import { untrack } from 'svelte';
	import { reportError } from '$lib/actions';
	import BottomNav from '$lib/components/BottomNav.svelte';
	import EntrySheet from '$lib/components/EntrySheet.svelte';
	import Sidebar from '$lib/components/Sidebar.svelte';
	import TopBar from '$lib/components/TopBar.svelte';
	import WelcomeTour from '$lib/components/WelcomeTour.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { changed, changes, data, loadShared, refreshAlerts } from '$lib/data.svelte';
	import { startOutbox } from '$lib/outbox.svelte';
	import { session, toast } from '$lib/stores.svelte';
	import { ui } from '$lib/ui.svelte';

	let { children } = $props();

	/** The floating add button belongs where entries are shown. */
	const showFab = $derived(page.url.pathname === '/' || page.url.pathname.startsWith('/entries'));

	// Categories and members, once per sign-in.
	$effect(() => {
		if (session.me) untrack(() => loadShared().catch(reportError));
	});

	// Changes made offline: send them once there is a connection.
	$effect(() => {
		const id = session.me?.id;
		if (id)
			untrack(() =>
				startOutbox(id, {
					synced: () => {
						changed();
						toast(t('offline.synced'), 'success');
					},
					dropped: (op, e) => toast(t('offline.dropped', { what: op.label, why: e.message }), 'error')
				})
			);
	});

	// The bills badge, after every change.
	$effect(() => {
		void changes.version;
		if (session.me) untrack(refreshAlerts);
	});

	// The app icon's "Add expense" shortcut opens on /?add=expense.
	$effect(() => {
		if (data.loaded && page.url.searchParams.get('add') === 'expense') {
			untrack(() => {
				ui.entry = { kind: 'expense' };
				goto('/', { replace: true });
			});
		}
	});

	// "n" adds an expense from anywhere (not while typing).
	function onKey(e: KeyboardEvent) {
		const el = e.target as HTMLElement;
		if (e.key !== 'n' || e.ctrlKey || e.metaKey || e.altKey || ui.entry) return;
		if (el.closest('input, textarea, select, [contenteditable], [role=dialog]')) return;
		e.preventDefault();
		ui.entry = { kind: 'expense' };
	}
</script>

<svelte:window onkeydown={onKey} />

{#if session.me && data.loaded}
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

	{#if showFab}
	<button
		class="lg:hidden fixed right-4 z-30 bottom-[calc(4.75rem+env(safe-area-inset-bottom))] size-14 rounded-2xl
			bg-primary text-on-primary shadow-lg shadow-primary/30 flex items-center justify-center active:scale-95 transition-transform"
		aria-label={t('entry.addExpense')}
		onclick={() => (ui.entry = { kind: 'expense' })}
	>
		<Plus size={26} strokeWidth={2.4} />
	</button>
	{/if}
	<BottomNav />

	{#if ui.entry}
		<EntrySheet request={ui.entry} />
	{/if}

	<!-- First sign-in (or "show the tour again"): language first, then the basics. -->
	{#if ui.tour || !session.me.tour_seen}
		<WelcomeTour onclose={() => (ui.tour = false)} />
	{/if}
{/if}
