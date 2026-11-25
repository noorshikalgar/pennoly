<script lang="ts">
	import { ChevronLeft, Eye, EyeOff, Pencil, Plus, Trash } from '@lucide/svelte';
	import { api } from '$lib/api';
	import { reportError } from '$lib/actions';
	import CategoryIcon from '$lib/components/CategoryIcon.svelte';
	import Modal from '$lib/components/Modal.svelte';
	import { catName, data, loadShared } from '$lib/data.svelte';
	import { CATEGORY_COLORS, ICON_KEYS, iconFor } from '$lib/icons';
	import { t } from '$lib/i18n/index.svelte';
	import { toast } from '$lib/stores.svelte';
	import type { Category, EntryKind } from '$lib/types';
	import { confirmDialog } from '$lib/ui.svelte';

	let tab = $state<EntryKind>('expense');
	let editing = $state<{ id?: string; kind: EntryKind; name: string; icon: string; color: string; builtIn: boolean } | null>(null);
	let saving = $state(false);

	const list = $derived(data.categories.filter((c) => c.kind === tab).sort((a, b) => a.sort - b.sort));

	function openNew() {
		editing = { kind: tab, name: '', icon: 'sparkles', color: CATEGORY_COLORS[5], builtIn: false };
	}

	function openEdit(c: Category) {
		editing = { id: c.id, kind: c.kind, name: c.name ?? '', icon: c.icon, color: c.color, builtIn: c.key !== null };
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (!editing) return;
		saving = true;
		try {
			if (editing.id) await api.updateCategory(editing.id, { name: editing.name, icon: editing.icon, color: editing.color });
			else await api.createCategory({ kind: editing.kind, name: editing.name, icon: editing.icon, color: editing.color });
			await loadShared();
			toast(t('settings.saved'), 'success');
			editing = null;
		} catch (err) {
			reportError(err);
		} finally {
			saving = false;
		}
	}

	async function toggleHidden(c: Category) {
		try {
			await api.updateCategory(c.id, { hidden: !c.hidden });
			await loadShared();
		} catch (err) {
			reportError(err);
		}
	}

	async function remove(c: Category) {
		const ok = await confirmDialog({
			title: t('categories.removeTitle'),
			message: t('categories.removeConfirm', { name: catName(c) }),
			confirmLabel: t('common.delete'),
			danger: true
		});
		if (!ok) return;
		try {
			await api.deleteCategory(c.id);
			await loadShared();
			editing = null;
		} catch (err) {
			reportError(err);
		}
	}
</script>

<svelte:head><title>{t('categories.title')} · Pennoly</title></svelte:head>

<div class="max-w-2xl pt-3 lg:pt-1 space-y-5">
	<a href="/settings" class="inline-flex items-center gap-1 text-sm text-muted hover:text-text -ml-1"><ChevronLeft size={17} />{t('settings.title')}</a>
	<div class="flex items-start gap-3">
		<div class="flex-1">
			<h1 class="text-xl sm:text-2xl font-bold tracking-tight">{t('categories.title')}</h1>
			<p class="text-muted text-sm mt-1">{t('categories.subtitle')}</p>
		</div>
		<button class="btn-primary shrink-0" onclick={openNew}><Plus size={18} /><span class="max-sm:hidden">{t('categories.add')}</span></button>
	</div>

	<div class="inline-flex rounded-2xl bg-surface-2 p-1" role="tablist">
		{#each [['expense', t('entries.expenses')], ['income', t('entries.income')]] as [k, label] (k)}
			<button role="tab" aria-selected={tab === k} class="px-4 h-9 rounded-xl text-sm font-medium {tab === k ? 'bg-surface shadow-sm' : 'text-muted'}" onclick={() => (tab = k as EntryKind)}>{label}</button>
		{/each}
	</div>

	<ul class="card divide-y divide-border overflow-hidden">
		{#each list as c (c.id)}
			<li class="flex items-center gap-3 px-4 py-3 {c.hidden ? 'opacity-55' : ''}">
				<CategoryIcon category={c} size={38} />
				<span class="flex-1 min-w-0">
					<span class="block font-medium truncate">{catName(c)}</span>
					{#if c.hidden}<span class="text-xs text-muted">{t('categories.hidden')}</span>{/if}
				</span>
				<button class="icon-btn" title={c.hidden ? t('categories.show') : t('categories.hide')} aria-label={c.hidden ? t('categories.show') : t('categories.hide')} onclick={() => toggleHidden(c)}>
					{#if c.hidden}<Eye size={18} />{:else}<EyeOff size={18} />{/if}
				</button>
				<button class="icon-btn" title={t('categories.edit')} aria-label={t('categories.edit')} onclick={() => openEdit(c)}><Pencil size={18} /></button>
			</li>
		{/each}
	</ul>
	<p class="text-xs text-muted">{t('categories.hideHint')}</p>
</div>

{#if editing}
	{@const e = editing}
	<Modal title={e.id ? t('categories.edit') : t('categories.add')} onclose={() => (editing = null)}>
		<form id="cat-form" class="space-y-5" onsubmit={save}>
			<div class="flex items-center gap-3">
				<CategoryIcon category={{ id: '', key: null, name: e.name, icon: e.icon, color: e.color, kind: e.kind, hidden: false, sort: 0 }} size={48} />
				<div class="flex-1">
					<label class="label" for="cat-name">{t('categories.name')}</label>
					<input
						id="cat-name"
						class="input"
						bind:value={e.name}
						maxlength="40"
						required={!e.builtIn}
						placeholder={e.builtIn ? catName(data.categories.find((c) => c.id === e.id)) : ''}
					/>
					{#if e.builtIn}<p class="text-xs text-muted mt-1.5">{t('categories.builtInHint')}</p>{/if}
				</div>
			</div>
			<div>
				<span class="label">{t('categories.color')}</span>
				<div class="flex flex-wrap gap-2">
					{#each CATEGORY_COLORS as color (color)}
						<button
							type="button"
							class="size-9 rounded-full border-2 transition-transform {e.color === color ? 'border-text scale-110' : 'border-transparent'}"
							style="background:{color}"
							aria-label={color}
							aria-pressed={e.color === color}
							onclick={() => (e.color = color)}
						></button>
					{/each}
				</div>
			</div>
			<div>
				<span class="label">{t('categories.icon')}</span>
				<div class="grid grid-cols-7 sm:grid-cols-10 gap-1.5">
					{#each ICON_KEYS as key (key)}
						{@const Icon = iconFor(key)}
						<button
							type="button"
							class="aspect-square rounded-xl flex items-center justify-center border transition-colors
								{e.icon === key ? 'border-primary bg-primary-soft text-primary' : 'border-transparent hover:bg-surface-2 text-muted'}"
							aria-label={key}
							aria-pressed={e.icon === key}
							onclick={() => (e.icon = key)}
						>
							<Icon size={19} />
						</button>
					{/each}
				</div>
			</div>
		</form>
		{#snippet footer()}
			{#if e.id && !e.builtIn}
				<button class="btn-ghost text-danger mr-auto" onclick={() => remove(data.categories.find((c) => c.id === e.id)!)}><Trash size={17} />{t('common.delete')}</button>
			{/if}
			<button class="btn-ghost" onclick={() => (editing = null)}>{t('common.cancel')}</button>
			<button class="btn-primary" form="cat-form" disabled={saving}>{t('common.save')}</button>
		{/snippet}
	</Modal>
{/if}
