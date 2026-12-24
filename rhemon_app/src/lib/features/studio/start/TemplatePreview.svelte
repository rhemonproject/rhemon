<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import '#lib/styles/encyclopedia.css';
	import { hasDesignedLayout } from '#lib/features/documents/layout.ts';
	import { buildDocumentTree } from '#lib/features/documents/tree.ts';
	import ArticleDocument from '#lib/features/reader/ArticleDocument.svelte';
	import type { TemplateEdition } from '../templates/registry.ts';
	import { createTemplatePreview } from '../templates/preview.ts';

	interface Props {
		edition: TemplateEdition;
	}

	const DESIGNED_PAGE_WIDTH = 1200;
	const FLOW_PAGE_WIDTH = 720;

	let { edition }: Props = $props();

	let width = $state(0);

	const document = $derived(createTemplatePreview(edition));
	const pageWidth = $derived(
		hasDesignedLayout(document, buildDocumentTree(document)) ? DESIGNED_PAGE_WIDTH : FLOW_PAGE_WIDTH
	);
</script>

<div class="preview" data-theme="light" bind:clientWidth={width} aria-hidden="true" inert>
	{#if width > 0}
		<div
			class="page"
			style:inline-size="{pageWidth}px"
			style:transform="scale({width / pageWidth})"
		>
			<ArticleDocument {document} language={edition.language} resolveMedia={() => undefined} />
		</div>
	{/if}
</div>

<style>
	.preview {
		position: relative;
		overflow: hidden;
		aspect-ratio: 4 / 3;
		border: 1px solid var(--studio-border);
		border-radius: var(--studio-radius);
	}

	.page {
		--document-pointer-events: none;

		position: absolute;
		inset-block-start: 0;
		inset-inline-start: 0;
		padding: var(--space-6);
		transform-origin: 0 0;
		font-family: var(--font-family-sans);
		font-size: var(--font-size-md);
		line-height: var(--line-height-normal);
		pointer-events: none;
	}
</style>
