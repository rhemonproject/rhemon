<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import '#lib/styles/encyclopedia.css';
	import { m } from '#lib/paraglide/messages.js';
	import type { Breakpoint } from '#lib/features/documents/types.ts';
	import ArticleDocument from '#lib/features/reader/ArticleDocument.svelte';
	import { BREAKPOINT_LABELS, getStudioSession } from '../../session/studio-session.svelte.ts';

	const BREAKPOINT_ORDER: readonly Breakpoint[] = ['compact', 'medium', 'wide'];

	const session = getStudioSession();
	const { editor } = session;

	let available = $state(0);
	let gap = $state(0);
	let heights = $state<Partial<Record<Breakpoint, number>>>({});

	const previews = $derived(
		BREAKPOINT_ORDER.map((breakpoint) => ({
			breakpoint,
			label: BREAKPOINT_LABELS[breakpoint],
			width: editor.stageWidthFor(breakpoint)
		}))
	);
	const totalWidth = $derived(previews.reduce((sum, { width }) => sum + width, 0));
	const scale = $derived(
		available > 0 ? Math.min(1, (available - gap * (previews.length - 1)) / totalWidth) : 0
	);

	const focusCurrent = (element: HTMLElement) => {
		element.querySelector<HTMLElement>('.edit.current')?.focus();
	};

	const readGap = (element: HTMLElement) => {
		gap = parseFloat(getComputedStyle(element).columnGap) || 0;
	};

	function edit(breakpoint: Breakpoint) {
		session.setBreakpoint(breakpoint);
	}
</script>

<section class="overview" aria-label={m.studio_overview_label()} {@attach focusCurrent}>
	<p class="hint">{m.studio_overview_hint()}</p>
	<div class="row" bind:clientWidth={available} {@attach readGap}>
		{#each previews as preview (preview.breakpoint)}
			{@const height = heights[preview.breakpoint] ?? 0}
			<figure class="preview">
				<figcaption>
					<button
						type="button"
						class={['edit', { current: preview.breakpoint === editor.breakpoint }]}
						aria-label={m.studio_overview_edit({ breakpoint: preview.label })}
						onclick={() => edit(preview.breakpoint)}
					>
						<span class="name">{preview.label}</span>
						<span class="width">{m.studio_overview_width({ width: preview.width })}</span>
					</button>
				</figcaption>
				<div
					class="frame"
					style:inline-size="{preview.width * scale}px"
					style:block-size="{height * scale}px"
				>
					<div
						class="page"
						inert
						data-theme={session.view.artboardTheme}
						style:inline-size="{preview.width}px"
						style:transform="scale({scale})"
						bind:clientHeight={heights[preview.breakpoint]}
					>
						<ArticleDocument
							document={editor.document}
							language={session.language}
							resolveMedia={session.media.store.resolve}
							describeMediaProblem={session.media.store.describeProblem}
							resolveFormula={session.formulas.resolve}
						/>
					</div>
				</div>
			</figure>
		{/each}
	</div>
</section>

<style>
	.overview {
		position: absolute;
		inset: 0;
		z-index: var(--studio-layer-chrome);
		display: flex;
		flex-direction: column;
		gap: var(--studio-gap-5);
		overflow: auto;
		padding: var(--studio-gap-6) var(--studio-gap-7) var(--studio-gap-8);
		background-color: var(--studio-workspace);
		scrollbar-width: thin;
	}

	.hint {
		margin: 0;
		color: var(--studio-text-muted);
		font-size: var(--studio-font-size-sm);
	}

	.row {
		display: flex;
		align-items: flex-start;
		gap: var(--studio-gap-7);
	}

	.preview {
		display: grid;
		gap: var(--studio-gap-3);
		margin: 0;
	}

	.edit {
		display: inline-flex;
		align-items: baseline;
		gap: var(--studio-gap-3);
		padding: var(--studio-gap-2) var(--studio-gap-3);
		border-radius: var(--studio-radius);
		color: var(--studio-text-muted);
	}

	.edit:hover {
		background-color: var(--studio-hover);
		color: var(--studio-text);
	}

	.edit.current .name {
		color: var(--studio-interaction-text);
	}

	.name {
		color: var(--studio-text);
		font-weight: var(--font-weight-semibold);
	}

	.width {
		font-size: var(--studio-font-size-sm);
		font-variant-numeric: tabular-nums;
	}

	.frame {
		overflow: hidden;
		box-shadow: var(--studio-shadow-artboard);
	}

	.page {
		--document-pointer-events: none;

		transform-origin: 0 0;
		font-family: var(--font-family-sans);
		font-size: var(--font-size-md);
		line-height: var(--line-height-normal);
		user-select: none;
	}
</style>
