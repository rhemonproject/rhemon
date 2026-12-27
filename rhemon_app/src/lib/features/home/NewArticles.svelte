<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import { resolveArticlePath } from '#lib/features/articles/address.ts';
	import { formatRevisionDay, formatRevisionTimestamp } from '#lib/features/articles/format.ts';
	import { displayArticleTitle, isTitleMissing } from '#lib/features/articles/title.ts';
	import type { Change } from '#lib/features/changes/api.ts';
	import { appendSearch, NO_FILTER } from '#lib/features/changes/query.ts';
	import { getContentDirection } from '#lib/features/documents/content-language.ts';
	import { m } from '#lib/paraglide/messages.js';
	import ChangeActor from './ChangeActor.svelte';
	import HomeSection from './HomeSection.svelte';
	import PreviewPicture from './PreviewPicture.svelte';
	import type { SizeRule } from './picture-sizes.ts';
	import type { ArticlePreview } from './previews.ts';

	interface Props {
		changes: Change[];
		failed: boolean;
		previews: readonly ArticlePreview[];
	}

	let { changes, failed, previews }: Props = $props();

	const THUMBNAIL_SIZES: readonly SizeRule[] = [{ width: '6rem' }];

	let failedImages = $state<string[]>([]);

	const previewsById = $derived(new Map(previews.map((preview) => [preview.article.id, preview])));
	const allNewArticles = appendSearch(resolve('/changes'), {
		...NO_FILTER,
		kind: 'created',
		cursor: null
	});
</script>

<HomeSection
	id="new-articles"
	title={m.home_new_articles_title()}
	problem={failed ? m.home_new_articles_failed() : undefined}
	moreHref={allNewArticles}
	moreLabel={m.home_new_articles_more()}
	quiet
>
	{#if changes.length > 0}
		<ol>
			{#each changes as { id, createdAt, article, actor } (id)}
				{@const titleMissing = isTitleMissing(article.title)}
				{@const preview = previewsById.get(article.id)}
				{@const image = failedImages.includes(article.id) ? undefined : preview?.image}
				<li class={{ illustrated: image }}>
					{#if image}
						<div class="thumbnail">
							<PreviewPicture
								{image}
								sizes={THUMBNAIL_SIZES}
								onfail={() => (failedImages = [...failedImages, article.id])}
							/>
						</div>
					{/if}
					<div class="text">
						<a
							class="title"
							href={resolveArticlePath(article)}
							lang={titleMissing ? undefined : article.language}
							dir={titleMissing ? undefined : getContentDirection(article.language)}
						>
							{displayArticleTitle(article.title)}
						</a>
						{#if preview?.excerpt}
							<p
								class="excerpt"
								lang={article.language || undefined}
								dir={getContentDirection(article.language)}
							>
								{preview.excerpt}
							</p>
						{/if}
						<p class="facts">
							<span class="actor"><ChangeActor {actor} /></span>
							<time datetime={createdAt} title={formatRevisionTimestamp(createdAt)}>
								{formatRevisionDay(createdAt)}
							</time>
						</p>
					</div>
				</li>
			{/each}
		</ol>
	{:else}
		<p class="state">{m.articles_empty()}</p>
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
		position: relative;
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-3);
		align-items: start;
		padding-block: var(--space-2);
	}

	li + li {
		border-block-start: var(--border-width-thin) solid var(--color-border);
	}

	.illustrated {
		grid-template-columns: 6rem minmax(0, 1fr);
	}

	.text {
		display: grid;
		gap: var(--space-1);
		min-inline-size: 0;
	}

	.title {
		font-weight: var(--font-weight-semibold);
		text-decoration: none;
		overflow-wrap: anywhere;
	}

	.title::after {
		content: '';
		position: absolute;
		inset: 0;
	}

	.title:hover {
		text-decoration: underline;
	}

	.excerpt {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		line-clamp: 2;
		color: var(--color-text-muted);
		font-family: var(--font-family-reading);
		line-height: var(--line-height-normal);
		overflow-wrap: break-word;
	}

	.facts {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--space-2);
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
		overflow-wrap: anywhere;
	}

	.facts > :not(:last-child)::after {
		display: inline-block;
		margin-inline-start: var(--space-2);
		content: '·' / '';
	}

	.actor :global(a) {
		position: relative;
		z-index: 1;
		text-decoration: none;
	}

	.actor :global(a:hover) {
		text-decoration: underline;
	}
</style>
