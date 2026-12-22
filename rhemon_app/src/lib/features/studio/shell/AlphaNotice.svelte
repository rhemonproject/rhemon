<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { m } from '#lib/paraglide/messages.js';
	import Info from '@lucide/svelte/icons/info';
	import TriangleAlert from '@lucide/svelte/icons/triangle-alert';
	import X from '@lucide/svelte/icons/x';
	import {
		readAlphaNoticeDismissed,
		storeAlphaNoticeDismissed
	} from '../session/studio-preferences.ts';
	import IconButton from '../ui/IconButton.svelte';

	const LARGE_DOCUMENT_ELEMENTS = 1_500;

	let { elementCount }: { elementCount: number } = $props();

	let dismissed = $state(readAlphaNoticeDismissed());
	const large = $derived(elementCount > LARGE_DOCUMENT_ELEMENTS);

	function dismiss() {
		storeAlphaNoticeDismissed();
		dismissed = true;
	}
</script>

{#if !dismissed || large}
	<div class="notices">
		{#if !dismissed}
			<div class="notice">
				<Info class="studio-icon" aria-hidden="true" />
				<p>
					<strong>{m.studio_alpha_notice_title()}</strong>
					{m.studio_alpha_notice_text()}
				</p>
				<IconButton icon={X} label={m.studio_alpha_notice_dismiss()} size="sm" onclick={dismiss} />
			</div>
		{/if}
		{#if large}
			<div class="notice large">
				<TriangleAlert class="studio-icon" aria-hidden="true" />
				<p>
					{m.studio_alpha_notice_large({
						count: elementCount.toLocaleString(getLocale()),
						limit: LARGE_DOCUMENT_ELEMENTS.toLocaleString(getLocale())
					})}
				</p>
			</div>
		{/if}
	</div>
{/if}

<style>
	.notices {
		display: grid;
		border-block-end: 1px solid var(--studio-border);
		background-color: var(--studio-panel);
		color: var(--studio-text-muted);
		font-size: var(--studio-font-size-sm);
	}

	.notice {
		display: flex;
		align-items: center;
		gap: var(--studio-gap-3);
		min-block-size: var(--studio-control-height);
		padding-inline: var(--studio-gap-4) var(--studio-gap-2);
	}

	.notice + .notice {
		border-block-start: 1px solid var(--studio-border);
	}

	.notice > :global(.studio-icon) {
		inline-size: var(--studio-icon-size-sm);
		block-size: var(--studio-icon-size-sm);
		color: var(--studio-text-subtle);
	}

	p {
		flex: 1;
		margin: 0;
	}

	strong {
		color: var(--studio-text);
		font-weight: var(--font-weight-semibold);
	}

	.large > :global(.studio-icon) {
		color: var(--studio-warning);
	}
</style>
