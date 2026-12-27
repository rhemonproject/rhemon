<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import Clock from '@lucide/svelte/icons/clock';
	import History from '@lucide/svelte/icons/history';
	import { buildDocumentTree } from '#lib/features/documents/tree.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { resolveHistoryPath } from './address.ts';
	import type { PublishedArticle } from './api.ts';
	import LastEdit from './LastEdit.svelte';
	import { countReadableWords, estimateReadingMinutes } from './reading-time.ts';

	interface Props {
		article: PublishedArticle;
	}

	let { article }: Props = $props();

	const minutes = $derived(
		estimateReadingMinutes(
			countReadableWords(article.document, buildDocumentTree(article.document), article.language)
		)
	);
</script>

<p class="article-byline">
	<span class="edit"><LastEdit revision={article.revision} sentence={false} /></span>
	<a href={resolveHistoryPath(article)}>
		<History class="icon" aria-hidden="true" />{m.article_view_history()}
	</a>
	<span><Clock class="icon" aria-hidden="true" />{m.article_reading_time({ minutes })}</span>
</p>

<style>
	.article-byline {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
		color: var(--color-text-muted);
		font-family: var(--font-family-sans);
		font-size: var(--font-size-meta);
		line-height: var(--line-height-snug);
	}

	.article-byline > :not(:last-child)::after {
		display: inline-block;
		margin-inline-start: var(--space-2);
		color: var(--color-control-border);
		content: '·' / '';
	}

	.edit :global(a) {
		color: var(--color-text);
		font-weight: var(--font-weight-medium);
	}

	a {
		text-decoration: none;
	}

	a:hover {
		text-decoration: underline;
	}

	.article-byline :global(.icon) {
		display: inline-block;
		inline-size: 1em;
		block-size: 1em;
		margin-inline-end: var(--space-1);
		vertical-align: -0.125em;
	}
</style>
