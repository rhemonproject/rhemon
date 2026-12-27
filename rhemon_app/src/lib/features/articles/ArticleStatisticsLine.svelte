<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<script lang="ts">
	import { m } from '#lib/paraglide/messages.js';
	import { getLocale } from '#lib/paraglide/runtime.js';
	import { loadArticleStatistics, type ArticleStatistics } from './statistics.ts';

	interface Props {
		articleId: string;
	}

	let { articleId }: Props = $props();

	let statistics = $state<ArticleStatistics>();

	$effect(() => {
		const controller = new AbortController();
		void loadArticleStatistics(fetch, articleId, controller.signal).then((loaded) => {
			if (loaded.ok && !controller.signal.aborted) statistics = loaded.value;
		});
		return () => controller.abort();
	});

	const authors = $derived.by(() => {
		if (!statistics) return [];
		const parts = [];
		if (statistics.people > 0)
			parts.push(m.article_statistics_people({ count: statistics.people }));
		if (statistics.bots > 0) parts.push(m.article_statistics_bots({ count: statistics.bots }));
		return parts;
	});
</script>

{#if statistics}
	{@const revisions = m.article_statistics_revisions({ count: statistics.revisions })}
	<li>
		{#if authors.length > 0}
			{m.article_statistics({
				revisions,
				authors: new Intl.ListFormat(getLocale(), { type: 'conjunction' }).format(authors)
			})}
		{:else}
			{revisions}
		{/if}
	</li>
{/if}
