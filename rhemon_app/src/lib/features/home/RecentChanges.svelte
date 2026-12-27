<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { resolveArticlePath } from '#lib/features/articles/address.ts';
	import { formatRevisionDay, formatRevisionTimestamp } from '#lib/features/articles/format.ts';
	import { displayArticleTitle, isTitleMissing } from '#lib/features/articles/title.ts';
	import type { Change } from '#lib/features/changes/api.ts';
	import ChangeKindTag from '#lib/features/changes/ChangeKindTag.svelte';
	import { getContentDirection } from '#lib/features/documents/content-language.ts';
	import { m } from '#lib/paraglide/messages.js';
	import ChangeActor from './ChangeActor.svelte';
	import HomeSection from './HomeSection.svelte';

	interface Props {
		changes: Change[];
		failed: boolean;
	}

	let { changes, failed }: Props = $props();
</script>

<HomeSection
	id="recent-changes"
	title={m.changes_title()}
	problem={failed ? m.home_changes_failed() : undefined}
	moreHref={resolve('/changes')}
	moreLabel={m.home_changes_more()}
	quiet
>
	{#if changes.length > 0}
		<ol>
			{#each changes as { id, kind, createdAt, article, actor } (id)}
				{@const titleMissing = isTitleMissing(article.title)}
				<li>
					<a
						class="title"
						href={resolveArticlePath(article)}
						lang={titleMissing ? undefined : article.language}
						dir={titleMissing ? undefined : getContentDirection(article.language)}
					>
						{displayArticleTitle(article.title)}
					</a>
					<span class="facts">
						<ChangeKindTag {kind} />
						<span class="actor"><ChangeActor {actor} /></span>
					</span>
					<time datetime={createdAt} title={formatRevisionTimestamp(createdAt)}>
						{formatRevisionDay(createdAt)}
					</time>
				</li>
			{/each}
		</ol>
	{:else}
		<p class="state">{m.changes_empty()}</p>
	{/if}
</HomeSection>

<style>
	ol {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--font-size-sm);
		line-height: var(--line-height-snug);
	}

	li {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		gap: var(--space-1) var(--space-3);
		align-items: baseline;
		padding-block: var(--space-2);
	}

	li + li {
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	.title {
		font-weight: var(--font-weight-medium);
		text-decoration: none;
		overflow-wrap: anywhere;
	}

	.facts {
		display: flex;
		flex-wrap: wrap;
		grid-column: 1;
		align-items: baseline;
		gap: var(--space-1) var(--space-2);
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
		overflow-wrap: anywhere;
	}

	time {
		grid-row: 1;
		grid-column: 2;
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
		white-space: nowrap;
	}

	.title:hover,
	.actor :global(a:hover) {
		text-decoration: underline;
	}

	.actor :global(a) {
		text-decoration: none;
	}
</style>
