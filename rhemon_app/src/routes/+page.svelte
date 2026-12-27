<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { resolve } from '$app/paths';
	import PageFrame from '#lib/components/encyclopedia/PageFrame.svelte';
	import {
		arrangePreviews,
		groupFurtherArticles,
		PREVIEW_GRID_COLUMNS
	} from '#lib/features/home/arrangement.ts';
	import ContributeInvitation from '#lib/features/home/ContributeInvitation.svelte';
	import DiscoverArticles from '#lib/features/home/DiscoverArticles.svelte';
	import HomeSection from '#lib/features/home/HomeSection.svelte';
	import LeadArticle from '#lib/features/home/LeadArticle.svelte';
	import MorePreviews from '#lib/features/home/MorePreviews.svelte';
	import NewArticles from '#lib/features/home/NewArticles.svelte';
	import RecentChanges from '#lib/features/home/RecentChanges.svelte';
	import SearchForm from '#lib/features/search/SearchForm.svelte';
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	const arrangement = $derived(arrangePreviews(data.previews, data.featured));
	const hasFurtherPreviews = $derived(
		arrangement.illustrated.length + arrangement.plain.length > 0
	);
	const previewed = $derived(
		new Set(
			[...data.previews, ...(data.featured ? [data.featured] : [])].map(({ article }) => article.id)
		)
	);
	const statistics = $derived(data.statistics?.articles ? data.statistics : null);
	const furtherArticles = $derived(
		groupFurtherArticles(
			data.articles.ok ? data.articles.value.articles : [],
			previewed,
			getLocale()
		)
	);
	const changes = $derived(data.changes.ok ? data.changes.value.changes : []);
	const newArticles = $derived(data.newArticles.ok ? data.newArticles.value.changes : []);
	const isEmpty = $derived(
		data.articles.ok && !arrangement.lead && data.changes.ok && changes.length === 0
	);
</script>

<svelte:head>
	<meta name="description" content={m.home_description()} />
</svelte:head>

<PageFrame>
	<div class="home" style:--grid-columns={PREVIEW_GRID_COLUMNS}>
		<header class="welcome">
			<h1>{m.home_tagline()}</h1>
			<p>{m.home_subtitle()}</p>
			{#if statistics}
				<ul class="statistics" aria-label={m.home_statistics_label()}>
					<li>{m.home_statistics_articles({ count: statistics.articles })}</li>
					{#if statistics.languages > 0}
						<li>{m.home_statistics_languages({ count: statistics.languages })}</li>
					{/if}
					<li>{m.home_statistics_revisions({ count: statistics.revisions })}</li>
				</ul>
			{/if}
			<div class="search"><SearchForm variant="prominent" /></div>
		</header>

		{#if arrangement.lead}
			<div class="spotlight">
				<LeadArticle
					title={data.featured ? m.home_featured_title() : m.home_lead_recent_title()}
					note={data.featured ? m.home_featured_note() : undefined}
					preview={arrangement.lead}
					moreHref={hasFurtherPreviews ? undefined : resolve('/articles')}
					moreLabel={m.home_recent_all()}
				/>
				<DiscoverArticles groups={furtherArticles} />
			</div>
			{#if hasFurtherPreviews}
				<MorePreviews illustrated={arrangement.illustrated} plain={arrangement.plain} />
			{/if}
		{:else}
			<div class="spotlight">
				<HomeSection
					id="recently-updated"
					title={m.home_lead_recent_title()}
					problem={data.articles.ok ? undefined : m.home_recent_failed()}
				>
					<p class="state">{m.articles_empty()}</p>
				</HomeSection>
				{#if isEmpty}
					<ContributeInvitation />
				{/if}
			</div>
		{/if}

		{#if !isEmpty}
			<div class="activity">
				<NewArticles changes={newArticles} failed={!data.newArticles.ok} previews={data.previews} />
				<RecentChanges {changes} failed={!data.changes.ok} />
			</div>
			<ContributeInvitation />
		{/if}
	</div>
</PageFrame>

<style>
	.home {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-7);
		container: home / inline-size;
	}

	.welcome {
		display: grid;
		justify-items: center;
		gap: var(--space-2);
		padding-block: var(--space-5) var(--space-2);
		text-align: center;
	}

	h1 {
		font-size: var(--font-size-3xl);
		letter-spacing: var(--letter-spacing-tight);
		line-height: var(--line-height-tight);
	}

	.welcome p {
		color: var(--color-text-muted);
		font-size: var(--font-size-lg);
	}

	.statistics {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: var(--space-1) var(--space-3);
		margin: 0;
		padding: 0;
		color: var(--color-text-muted);
		font-size: var(--font-size-meta);
		list-style: none;
	}

	.statistics li + li::before {
		margin-inline-end: var(--space-3);
		content: '·';
	}

	.search {
		--size-control-lg: var(--space-7);

		inline-size: 100%;
		max-inline-size: var(--measure-reading);
		margin-block-start: var(--space-4);
		text-align: start;
	}

	.spotlight,
	.activity {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--space-7) var(--space-6);
		align-items: start;
	}

	@container home (width >= 48rem) {
		.spotlight {
			grid-template-columns: repeat(var(--grid-columns), minmax(0, 1fr));
		}

		.spotlight > :global(:first-child) {
			grid-column: span calc(var(--grid-columns) - 1);
		}

		.activity {
			grid-template-columns: repeat(2, minmax(0, 1fr));
		}
	}

	@media (width < 48rem) {
		h1 {
			font-size: var(--font-size-2xl);
		}

		.welcome {
			padding-block-start: var(--space-2);
		}

		.welcome p {
			font-size: var(--font-size-md);
		}
	}
</style>
