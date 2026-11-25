<script lang="ts">
	import { ArrowLeft, Check, ChevronDown, EllipsisVertical, MessageCircle, Pencil, Plus, RotateCcw, ShoppingCart, Sparkles, Store, Trash, Undo2 } from '@lucide/svelte';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ApiError, api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import ItemSheet from '$lib/components/ItemSheet.svelte';
	import ListSheet from '$lib/components/ListSheet.svelte';
	import Menu, { type MenuItem } from '$lib/components/Menu.svelte';
	import ShareSheet from '$lib/components/ShareSheet.svelte';
	import SpendSheet from '$lib/components/SpendSheet.svelte';
	import { changed, data } from '$lib/data.svelte';
	import { formatDate, formatMoney } from '$lib/format';
	import { CATALOG, SECTIONS, catalogName, formatQty, parseItemText, sectionName, sectionStyle, sortedSections, type CatalogItem } from '$lib/grocery';
	import { uuid } from '$lib/id';
	import { pendingUnder, send } from '$lib/outbox.svelte';
	import { t } from '$lib/i18n/index.svelte';
	import { currentMe, toast } from '$lib/stores.svelte';
	import type { ItemInput, ListItem, ListWithItems, Merchant, Section, SpendInput, Suggestion, Unit } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';

	const me = $derived(currentMe());
	const id = $derived(page.params.id ?? '');
	let list = $state<ListWithItems | null>(null);
	let merchants = $state<Merchant[]>([]);
	let suggestions = $state<Suggestion[]>([]);
	let missing = $state(false);

	let text = $state('');
	let input = $state<HTMLInputElement>();
	let showCatalog = $state(false);
	let catalogSection = $state<Section>('vegetables');
	let showBought = $state(true);
	let editingItem = $state<ListItem | null>(null);
	let editingList = $state(false);
	let sharing = $state(false);
	let finishing = $state(false);
	let menu = $state<{ x: number; y: number } | null>(null);
	/** Writes in flight; polling waits for them, so it never undoes a tick. */
	let pending = 0;

	/** The list with changes still waiting to be sent laid over it. */
	function withPending(l: ListWithItems): ListWithItems {
		const prefix = `/lists/${l.id}/items/`;
		let items = [...l.items];
		for (const op of pendingUnder(prefix)) {
			const [itemId, sub] = op.path.slice(prefix.length).split('/');
			if (op.method === 'DELETE') items = items.filter((i) => i.id !== itemId);
			else if (sub === 'check') items = items.map((i) => (i.id === itemId ? { ...i, checked: (op.body as { checked: boolean }).checked } : i));
			else {
				const b = op.body as ItemInput;
				items = items.some((i) => i.id === itemId)
					? items.map((i) => (i.id === itemId ? { ...i, ...b } : i))
					: [...items, { id: itemId, sort: 1e9, created_by: null, updated_at: op.at, ...b }];
			}
		}
		return { ...l, items };
	}

	async function load(quiet = false) {
		try {
			list = withPending(await api.list(id));
		} catch (e) {
			if (e instanceof ApiError && e.status === 404) missing = true;
			else if (!quiet) reportError(e);
		}
	}

	$effect(() => {
		void id;
		list = null;
		missing = false;
		load();
	});

	onMount(() => {
		api.merchants().then((m) => (merchants = m)).catch(() => {});
		api.suggestions().then((s) => (suggestions = s)).catch(() => {});
		// Someone else may be adding or ticking: check every few seconds.
		const timer = setInterval(() => {
			if (document.visibilityState === 'visible' && pending === 0 && !editingItem && list) load(true);
		}, 8000);
		const onVisible = () => document.visibilityState === 'visible' && pending === 0 && load(true);
		document.addEventListener('visibilitychange', onVisible);
		return () => {
			clearInterval(timer);
			document.removeEventListener('visibilitychange', onVisible);
		};
	});

	const items = $derived(list?.items ?? []);
	const toBuy = $derived(items.filter((i) => !i.checked));
	const bought = $derived(items.filter((i) => i.checked));
	const groups = $derived(sortedSections(toBuy));
	const merchant = $derived(merchants.find((m) => m.id === list?.merchant_id) ?? null);
	const onList = $derived(new Set(items.map((i) => i.name.toLowerCase())));
	const estimate = $derived(items.reduce((s, i) => s + (i.price ?? 0), 0));
	const groceries = $derived(data.categories.find((c) => c.key === 'groceries'));

	// ---- adding --------------------------------------------------------------------------

	interface Option {
		name: string;
		qty: number | null;
		unit: Unit | null;
		section: Section;
		price: number | null;
	}

	/** Earlier purchases first, then the catalogue, by name. */
	function known(name: string): Option | undefined {
		const k = name.toLowerCase();
		const s = suggestions.find((x) => x.name.toLowerCase() === k);
		if (s) return s;
		const c = CATALOG.find((x) => catalogName(x).toLowerCase() === k);
		return c ? { name: catalogName(c), qty: c.qty, unit: c.unit, section: c.section, price: null } : undefined;
	}

	const matches = $derived.by((): Option[] => {
		const q = parseItemText(text).name.toLowerCase();
		if (!q) return [];
		const seen = new Set<string>();
		const out: Option[] = [];
		const consider = (o: Option) => {
			const k = o.name.toLowerCase();
			if (seen.has(k) || onList.has(k) || !k.includes(q) || k === q) return;
			seen.add(k);
			out.push(o);
		};
		for (const s of suggestions) consider(s);
		for (const c of CATALOG) consider({ name: catalogName(c), qty: c.qty, unit: c.unit, section: c.section, price: null });
		return out.slice(0, 6);
	});

	async function addItem(o: Option) {
		if (!list) return;
		const item: ListItem = {
			id: uuid(),
			name: o.name,
			qty: o.qty,
			unit: o.unit,
			section: o.section,
			price: o.price,
			note: null,
			checked: false,
			sort: Math.max(0, ...items.map((i) => i.sort)) + 1,
			created_by: me.id,
			updated_at: Date.now()
		};
		list.items = [...list.items, item];
		pending++;
		try {
			const saved = await send<ListItem>('PUT', `/lists/${list.id}/items/${item.id}`, { ...item }, `${list.name}: ${item.name}`);
			if (saved) replace(saved);
		} catch (e) {
			if (list) list.items = list.items.filter((i) => i.id !== item.id);
			reportError(e);
		} finally {
			pending--;
		}
	}

	function submitText(e: SubmitEvent) {
		e.preventDefault();
		const parsed = parseItemText(text);
		if (!parsed.name) return;
		const base = known(parsed.name);
		addItem({
			name: base?.name ?? parsed.name.charAt(0).toUpperCase() + parsed.name.slice(1),
			qty: parsed.qty ?? base?.qty ?? null,
			unit: parsed.unit ?? (parsed.qty === null ? (base?.unit ?? null) : null),
			section: base?.section ?? 'other',
			price: base?.price ?? null
		});
		text = '';
		input?.focus();
	}

	function pick(o: Option) {
		const parsed = parseItemText(text);
		addItem({ ...o, qty: parsed.qty ?? o.qty, unit: parsed.qty !== null ? parsed.unit : o.unit });
		text = '';
		input?.focus();
	}

	function addFromCatalog(c: CatalogItem) {
		const name = catalogName(c);
		if (onList.has(name.toLowerCase())) return;
		const past = suggestions.find((s) => s.name.toLowerCase() === name.toLowerCase());
		addItem(past ?? { name, qty: c.qty, unit: c.unit, section: c.section, price: null });
	}

	// ---- changing -------------------------------------------------------------------------

	function replace(saved: ListItem) {
		if (list) list.items = list.items.map((i) => (i.id === saved.id ? saved : i));
	}

	async function toggle(item: ListItem) {
		if (!list) return;
		const checked = !item.checked;
		replace({ ...item, checked });
		pending++;
		try {
			await send('PUT', `/lists/${list.id}/items/${item.id}/check`, { checked }, `${list.name}: ${checked ? '✓' : '○'} ${item.name}`);
		} catch (e) {
			replace(item);
			reportError(e);
		} finally {
			pending--;
		}
	}

	async function saveItem(item: ListItem, input: ItemInput) {
		if (!list) return;
		replace({ ...item, ...input });
		pending++;
		try {
			const saved = await send<ListItem>('PUT', `/lists/${list.id}/items/${item.id}`, input, `${list.name}: ${input.name}`);
			if (saved) replace(saved);
		} catch (e) {
			replace(item);
			reportError(e);
		} finally {
			pending--;
		}
	}

	async function removeItem(item: ListItem) {
		if (!list) return;
		const listId = list.id;
		list.items = list.items.filter((i) => i.id !== item.id);
		pending++;
		try {
			const sent = await send('DELETE', `/lists/${listId}/items/${item.id}`, undefined, `${list.name}: ${t('lists.removeItem')} ${item.name}`);
			if (sent === null) return;
			toast(t('lists.itemRemoved', { name: item.name }), 'success', {
				label: t('common.undo'),
				run: () =>
					api
						.putItem(listId, item.id, { ...item })
						.then(() => load(true))
						.catch(reportError)
			});
		} catch (e) {
			load(true);
			reportError(e);
		} finally {
			pending--;
		}
	}

	// ---- the whole list ---------------------------------------------------------------------

	async function finish(input: SpendInput) {
		if (!list) return;
		try {
			list = await api.listDone(list.id, input);
		} catch (e) {
			reportError(e);
			throw e;
		}
		changed();
		const listId = list.id;
		toast(t('lists.doneToast', { amount: formatMoney(input.amount, me.currency) }), 'success', {
			label: t('common.undo'),
			run: () =>
				api
					.listUndone(listId)
					.then(() => {
						changed();
						load(true);
					})
					.catch(reportError)
		});
	}

	async function undoFinish() {
		if (!list) return;
		const ok = await confirmDialog({
			title: t('lists.undoDone'),
			message: t('lists.undoDoneConfirm'),
			confirmLabel: t('lists.undoDone'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.listUndone(list.id);
			changed();
			load();
		} catch (e) {
			reportError(e);
		}
	}

	const menuItems = $derived.by((): MenuItem[] => [
		{ label: t('lists.editTitle'), icon: Pencil, run: () => (editingList = true) },
		{
			label: t('lists.untickAll'),
			icon: RotateCcw,
			run: async () => {
				if (!list) return;
				try {
					list = await api.uncheckAll(list.id);
				} catch (e) {
					reportError(e);
				}
			}
		},
		{
			label: t('lists.remove'),
			icon: Trash,
			danger: true,
			separatorBefore: true,
			run: async () => {
				if (!list) return;
				const ok = await confirmDialog({
					title: t('lists.remove'),
					message: t(list.entry_id ? 'lists.removeDoneConfirm' : 'lists.removeConfirm', { name: list.name }),
					confirmLabel: t('common.delete'),
					danger: true
				});
				if (!ok) return;
				try {
					await api.deleteList(list.id);
					changed();
					goto('/lists');
				} catch (e) {
					reportError(e);
				}
			}
		}
	]);
</script>

{#snippet row(item: ListItem)}
	<li class="flex items-center gap-1 pr-2">
		<button
			class="shrink-0 size-12 grid place-items-center"
			role="checkbox"
			aria-checked={item.checked}
			aria-label={item.checked ? t('lists.untick', { name: item.name }) : t('lists.tick', { name: item.name })}
			onclick={() => toggle(item)}
		>
			<span class="size-6 rounded-full border-2 grid place-items-center transition-colors {item.checked ? 'bg-success border-success text-white' : 'border-border'}">
				{#if item.checked}<Check size={14} strokeWidth={3} />{/if}
			</span>
		</button>
		<button class="flex-1 min-w-0 flex items-center gap-3 py-2.5 text-left" onclick={() => (editingItem = item)}>
			<span class="flex-1 min-w-0">
				<span class="block truncate {item.checked ? 'line-through text-muted' : 'font-medium'}">{item.name}</span>
				{#if item.note}<span class="block text-xs text-muted truncate">{item.note}</span>{/if}
			</span>
			{#if item.qty !== null || item.unit}<span class="text-sm tabular-nums shrink-0 {item.checked ? 'text-muted' : ''}">{formatQty(item.qty, item.unit)}</span>{/if}
			{#if item.price}<span class="text-xs text-muted tabular-nums shrink-0 w-16 text-right">{formatMoney(item.price, me.currency)}</span>{/if}
		</button>
	</li>
{/snippet}

<svelte:head><title>{list?.name ?? t('nav.lists')} · Pennoly</title></svelte:head>

<div class="pt-3 lg:pt-1 max-w-3xl pb-24 lg:pb-6">
	{#if missing}
		<div class="card p-8 text-center">
			<h1 class="text-lg font-semibold">{t('lists.missing')}</h1>
			<a class="btn-primary mt-5" href="/lists">{t('nav.lists')}</a>
		</div>
	{:else if list}
		<div class="flex items-center gap-2">
			<a class="icon-btn -ml-2" href="/lists" aria-label={t('nav.lists')}><ArrowLeft size={20} /></a>
			<div class="flex-1 min-w-0">
				<h1 class="text-xl sm:text-2xl font-bold tracking-tight truncate">{list.name}</h1>
				<p class="text-sm text-muted truncate">
					{#if merchant}<Store size={13} class="inline -mt-0.5" /> {merchant.name}{' · '}{/if}{t('lists.progress', { done: bought.length, n: items.length })}{#if estimate}{' · '}{t('lists.estimate', { amount: formatMoney(estimate, me.currency) })}{/if}
				</p>
			</div>
			<button
				class="icon-btn"
				aria-label={t('common.moreActions')}
				onclick={(e) => {
					const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
					menu = { x: r.right - 220, y: r.bottom + 4 };
				}}><EllipsisVertical size={20} /></button
			>
		</div>

		{#if list.entry_id}
			<div class="card mt-4 p-4 flex flex-wrap items-center gap-3 bg-success-soft border-success/30">
				<ShoppingCart size={20} class="text-success shrink-0" />
				<p class="flex-1 min-w-[12rem] text-sm">
					{t('lists.shoppedFor', { amount: formatMoney(list.spent ?? 0, me.currency), date: formatDate(list.spent_on ?? '') })}
				</p>
				<span class="flex gap-1 ml-auto">
					<button class="btn-ghost h-9 px-3" onclick={() => (finishing = true)}><Pencil size={15} />{t('common.edit')}</button>
					<button class="btn-ghost h-9 px-3" onclick={undoFinish}><Undo2 size={15} />{t('common.undo')}</button>
				</span>
			</div>
		{/if}

		<!-- Add an item -->
		<div class="relative mt-4">
			<form class="flex gap-2" onsubmit={submitText}>
				<label class="sr-only" for="add-item">{t('lists.addItem')}</label>
				<input
					bind:this={input}
					id="add-item"
					class="input flex-1"
					bind:value={text}
					placeholder={t('lists.addPlaceholder')}
					autocomplete="off"
					enterkeyhint="done"
					maxlength="80"
				/>
				<button class="btn-primary px-4 shrink-0" disabled={!text.trim()} aria-label={t('lists.addItem')}><Plus size={20} /></button>
			</form>
			{#if matches.length}
				<ul class="absolute z-20 inset-x-0 top-full mt-1.5 card p-1.5 shadow-lg" role="listbox" aria-label={t('lists.suggested')}>
					{#each matches as o (o.name)}
						<li>
							<button class="w-full flex items-center gap-3 px-3 py-2 rounded-xl hover:bg-surface-2 text-left" role="option" aria-selected="false" onclick={() => pick(o)}>
								<CategoryIcon category={sectionStyle(o.section)} size={28} />
								<span class="flex-1 truncate">{o.name}</span>
								<span class="text-xs text-muted">{formatQty(o.qty, o.unit)}</span>
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>

		<button class="mt-3 inline-flex items-center gap-1.5 text-sm font-medium text-primary" aria-expanded={showCatalog} onclick={() => (showCatalog = !showCatalog)}>
			<Sparkles size={15} />{t('lists.commonItems')}<ChevronDown size={15} class="transition-transform {showCatalog ? 'rotate-180' : ''}" />
		</button>
		{#if showCatalog}
			<div class="card mt-2 p-3">
				<div class="flex sm:flex-wrap gap-1.5 overflow-x-auto pb-2 -mx-1 px-1 [scrollbar-width:none]" role="tablist" aria-label={t('lists.section')}>
					{#each SECTIONS.filter((s) => CATALOG.some((c) => c.section === s.id)) as s (s.id)}
						<button role="tab" aria-selected={catalogSection === s.id} class="chip shrink-0 {catalogSection === s.id ? 'chip-on' : ''}" onclick={() => (catalogSection = s.id)}>{sectionName(s.id)}</button>
					{/each}
				</div>
				<div class="flex flex-wrap gap-2 pt-1">
					{#each CATALOG.filter((c) => c.section === catalogSection) as c (c.id)}
						{@const has = onList.has(catalogName(c).toLowerCase())}
						<button class="chip {has ? 'chip-on' : ''}" disabled={has} onclick={() => addFromCatalog(c)}>
							{#if has}<Check size={14} />{:else}<Plus size={14} />{/if}{catalogName(c)}
						</button>
					{/each}
				</div>
			</div>
		{/if}

		<!-- What to buy, by section -->
		{#if items.length === 0}
			<p class="card mt-4 p-6 text-center text-muted">{t('lists.noItems')}</p>
		{:else}
			{#each groups as g (g.section)}
				{@const st = sectionStyle(g.section)}
				<section class="mt-4">
					<h2 class="flex items-center gap-2 text-sm font-semibold text-muted px-1 mb-1.5">
						<span class="size-2 rounded-full" style="background:{st.color}"></span>{sectionName(g.section)}
						<span class="font-normal">· {g.items.length}</span>
					</h2>
					<ul class="card divide-y divide-border overflow-hidden">
						{#each g.items as item (item.id)}{@render row(item)}{/each}
					</ul>
				</section>
			{/each}
			{#if toBuy.length === 0}
				<p class="card mt-4 p-5 text-center text-success font-medium">{t('lists.allBought')}</p>
			{/if}
			{#if bought.length}
				<section class="mt-5">
					<button class="flex items-center gap-1.5 text-sm font-semibold text-muted px-1 mb-1.5" aria-expanded={showBought} onclick={() => (showBought = !showBought)}>
						{t('lists.bought', { n: bought.length })}<ChevronDown size={15} class="transition-transform {showBought ? 'rotate-180' : ''}" />
					</button>
					{#if showBought}
						<ul class="card divide-y divide-border overflow-hidden">
							{#each bought as item (item.id)}{@render row(item)}{/each}
						</ul>
					{/if}
				</section>
			{/if}
		{/if}
	{/if}
</div>

{#if list && items.length}
	<!-- Send and finish, always at hand -->
	<div class="fixed lg:sticky z-20 inset-x-0 bottom-[calc(4rem+env(safe-area-inset-bottom))] lg:bottom-0 bg-bg/90 backdrop-blur border-t border-border lg:border-0 lg:bg-transparent px-4 lg:px-0 py-3 lg:max-w-3xl">
		<div class="flex gap-2">
			<button class="btn-outline flex-1 justify-center" onclick={() => (sharing = true)}><MessageCircle size={18} />{t('lists.send')}</button>
			{#if !list.entry_id}
				<button class="btn-primary flex-1 justify-center" onclick={() => (finishing = true)}><ShoppingCart size={18} />{t('lists.doneShopping')}</button>
			{/if}
		</div>
	</div>
{/if}

{#if menu}<Menu x={menu.x} y={menu.y} items={menuItems} onclose={() => (menu = null)} />{/if}
{#if editingItem}
	{@const it = editingItem}
	<ItemSheet item={it} onsave={(input) => saveItem(it, input)} onremove={() => removeItem(it)} onclose={() => (editingItem = null)} />
{/if}
{#if editingList && list}<ListSheet {list} {merchants} onsaved={() => load()} onclose={() => (editingList = false)} />{/if}
{#if sharing && list}<ShareSheet title={list.name} {items} {merchant} onclose={() => (sharing = false)} />{/if}
{#if finishing && list}
	<SpendSheet
		title={list.entry_id ? t('lists.editDone') : t('lists.doneShopping')}
		name={list.name}
		subtitle={t('lists.progress', { done: bought.length, n: items.length })}
		category={groceries}
		book="family"
		amount={list.spent ?? (bought.reduce((s, i) => s + (i.price ?? 0), 0) || estimate)}
		amountLabel={t('lists.totalBill')}
		selectAmount
		date={list.spent_on}
		saveLabel={list.entry_id ? t('common.save') : t('lists.record')}
		onsave={finish}
		onclose={() => (finishing = false)}
	/>
{/if}
