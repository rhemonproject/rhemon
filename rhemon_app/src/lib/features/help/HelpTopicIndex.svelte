<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import { localizedListFormat } from '#lib/i18n/formatting.ts';
	import { m } from '#lib/paraglide/messages.js';
	import { HELP_CATEGORIES } from './categories.ts';
	import { HELP_CATEGORY_ICONS } from './category-icons.ts';
	import HelpEntryLink from './HelpEntryLink.svelte';
	import { resolveHelpCategoryPath } from './links.ts';

	import type { HelpTopic } from './types.ts';

	interface Props {
		topics: HelpTopic[];
	}

	const PREVIEWED_ENTRIES = 3;

	const titleListFormat = localizedListFormat({ type: 'conjunction' });

	let { topics }: Props = $props();

	const availableTopics = $derived(topics.filter(({ entries }) => entries.length > 0));
	const plannedTitles = $derived(
		topics
			.filter(({ entries }) => entries.length === 0)
			.map(({ category }) => HELP_CATEGORIES[category].title())
	);
</script>

<div class="topic-index">
	{#each availableTopics as { category, entries } (category)}
		{@const { title, description } = HELP_CATEGORIES[category]}
		{@const Icon = HELP_CATEGORY_ICONS[category]}
		<section class="topic" aria-labelledby="topic-{category}">
			<div class="topic-heading">
				<span class="icon"><Icon aria-hidden="true" /></span>
				<h3 id="topic-{category}"><a href={resolveHelpCategoryPath(category)}>{title()}</a></h3>
			</div>
			<p>{description()}</p>
			<ul>
				{#each entries.slice(0, PREVIEWED_ENTRIES) as entry (entry.slug)}
					<li><HelpEntryLink {entry} /></li>
				{/each}
			</ul>
			<p class="all">
				<a href={resolveHelpCategoryPath(category)}>
					{entries.length > PREVIEWED_ENTRIES
						? m.help_topic_all_entries({ count: entries.length })
						: m.help_topic_open()}
					<ArrowRight aria-hidden="true" />
				</a>
			</p>
		</section>
	{/each}
	{#if plannedTitles.length > 0}
		<p class="planned">
			{m.help_planned_topics({ titles: titleListFormat().format(plannedTitles) })}
		</p>
	{/if}
</div>

<style>
	.topic-index {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
		gap: var(--space-4);
	}

	.topic {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
		min-inline-size: 0;
		padding: var(--space-4) var(--space-5);
		border: var(--border-width-thin) solid var(--color-border);
		border-radius: var(--radius-lg);
		background: var(--color-surface);
		overflow-wrap: anywhere;
		hyphens: auto;
		hyphenate-limit-chars: 12 4 4;
		transition:
			border-color var(--duration-fast) var(--easing-standard),
			box-shadow var(--duration-fast) var(--easing-standard);
	}

	.topic:hover {
		border-color: var(--color-control-border);
		box-shadow: var(--shadow-sm);
	}

	.topic-heading {
		display: flex;
		align-items: center;
		gap: var(--space-3);
	}

	.icon {
		display: grid;
		flex: none;
		place-items: center;
		inline-size: var(--size-control);
		block-size: var(--size-control);
		border-radius: var(--radius-md);
		background: var(--color-surface-muted);
		color: var(--color-brand-text);
	}

	.icon :global(svg) {
		inline-size: var(--size-icon);
		block-size: var(--size-icon);
	}

	h3 {
		min-inline-size: 0;
		font-size: var(--font-size-md);
		line-height: var(--line-height-snug);
	}

	h3 a {
		color: var(--color-text);
		text-decoration: none;
	}

	h3 a:hover {
		color: var(--color-accent);
		text-decoration: underline;
	}

	p {
		color: var(--color-text-muted);
		font-size: var(--font-size-sm);
		line-height: var(--line-height-snug);
	}

	ul {
		display: grid;
		gap: var(--space-1);
		margin-block-start: var(--space-1);
		padding: 0;
		list-style: none;
		font-size: var(--font-size-sm);
		line-height: var(--line-height-snug);
	}

	li {
		padding-block: calc(var(--space-1) / 2);
	}

	.all {
		margin-block-start: auto;
		padding-block-start: var(--space-3);
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	.all a {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		color: var(--color-text);
		font-weight: var(--font-weight-medium);
		text-decoration: none;
	}

	.all a:hover {
		color: var(--color-accent);
		text-decoration: underline;
	}

	.all :global(svg) {
		flex: none;
		inline-size: 1em;
		block-size: 1em;
	}

	.planned {
		grid-column: 1 / -1;
		max-inline-size: var(--measure-reading);
		padding-block-start: var(--space-3);
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	@media (prefers-reduced-motion: reduce) {
		.topic {
			transition: none;
		}
	}

	@media (forced-colors: active) {
		.icon {
			border: var(--border-width-thin) solid CanvasText;
		}
	}
</style>
