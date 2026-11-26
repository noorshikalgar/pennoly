<script lang="ts">
	// Pennoly brand mark: a coin with a sprout on an indigo tile, plus the
	// wordmark. The shapes match static/icons/icon.svg and scripts/make-icons.py.
	let {
		size = 32,
		wordmark = false,
		class: className = ''
	}: { size?: number; wordmark?: boolean; class?: string } = $props();
</script>

<span class="inline-flex items-center gap-2.5 {className}">
	<svg width={size} height={size} viewBox="0 0 64 64" aria-hidden={wordmark} role={wordmark ? undefined : 'img'} aria-label={wordmark ? undefined : 'Pennoly'}>
		<rect width="64" height="64" rx="15" fill="#4338CA" />
		<path d="M32 26V20.5" stroke="#BBF7D0" stroke-width="2.6" stroke-linecap="round" />
		<path d="M32 20C27 20 22 16 21 10C27 10 31 14 32 20Z" fill="#86EFAC" />
		<path d="M32 18C35 18 40 15 41 10C37 10 33 13 32 18Z" fill="#DCFCE7" />
		<circle cx="32" cy="39" r="15" fill="#E0E7FF" />
		<circle cx="32" cy="39" r="9.5" fill="none" stroke="#A9AAEC" stroke-width="2.6" />
	</svg>
	{#if wordmark}
		<span translate="no" class="font-bold tracking-[-0.03em] text-text leading-none" style="font-size:{Math.round(size * 0.66)}px">Pennoly</span>
	{/if}
</span>
