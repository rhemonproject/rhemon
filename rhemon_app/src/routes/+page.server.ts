// SPDX-License-Identifier: AGPL-3.0-only

import { loadArticleList, loadFeaturedArticle } from '#lib/features/articles/api.ts';
import { loadEncyclopediaStatistics } from '#lib/features/articles/statistics.ts';
import { loadChangePage } from '#lib/features/changes/api.ts';
import { NO_FILTER } from '#lib/features/changes/query.ts';
import { omitPreview, selectArticlePreviews } from '#lib/features/home/previews.ts';
import type { PageServerLoadEvent } from './$types';

const ARTICLE_LIST_LIMIT = 30;
const CHANGES_LIMIT = 5;
const NEW_ARTICLES_LIMIT = 4;

export async function load({ fetch }: PageServerLoadEvent) {
	const [articles, changes, newArticles, featuredArticle, statistics] = await Promise.all([
		loadArticleList(fetch, { cursor: null, limit: ARTICLE_LIST_LIMIT, include: 'preview' }),
		loadChangePage(fetch, { kind: 'all' }, { ...NO_FILTER, cursor: null }, CHANGES_LIMIT),
		loadChangePage(
			fetch,
			{ kind: 'all' },
			{ ...NO_FILTER, kind: 'created', cursor: null },
			NEW_ARTICLES_LIMIT
		),
		loadFeaturedArticle(fetch),
		loadEncyclopediaStatistics(fetch)
	]);
	const featuredEntry = featuredArticle.ok ? featuredArticle.value.article : null;
	const shared = {
		changes,
		newArticles,
		featured: featuredEntry ? (selectArticlePreviews([featuredEntry])[0] ?? null) : null,
		statistics: statistics.ok ? statistics.value : null
	};
	if (!articles.ok) return { ...shared, articles, previews: [] };
	const entries = articles.value.articles;
	return {
		...shared,
		articles: { ...articles, value: { ...articles.value, articles: entries.map(omitPreview) } },
		previews: selectArticlePreviews(entries)
	};
}
