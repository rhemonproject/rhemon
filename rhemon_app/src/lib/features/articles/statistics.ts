// SPDX-License-Identifier: AGPL-3.0-only

import { isRecord, type ApiFetch } from '#lib/api/client.ts';
import { loadResource, type ArticleLoad } from './api.ts';

export interface ArticleStatistics {
	revisions: number;
	people: number;
	bots: number;
}

export interface EncyclopediaStatistics {
	articles: number;
	languages: number;
	revisions: number;
}

export function loadArticleStatistics(
	fetch: ApiFetch,
	articleId: string,
	signal?: AbortSignal
): Promise<ArticleLoad<ArticleStatistics>> {
	return loadResource(
		fetch,
		`/api/v1/articles/${encodeURIComponent(articleId)}/statistics`,
		readArticleStatistics,
		undefined,
		signal
	);
}

export function loadEncyclopediaStatistics(
	fetch: ApiFetch
): Promise<ArticleLoad<EncyclopediaStatistics>> {
	return loadResource(fetch, '/api/v1/statistics', readEncyclopediaStatistics);
}

function readCount(value: unknown): number | null {
	return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 ? value : null;
}

function readArticleStatistics(body: unknown): ArticleStatistics | null {
	if (!isRecord(body) || !isRecord(body.authors)) return null;
	const revisions = readCount(body.revisions);
	const people = readCount(body.authors.people);
	const bots = readCount(body.authors.bots);
	if (revisions === null || people === null || bots === null) return null;
	return { revisions, people, bots };
}

function readEncyclopediaStatistics(body: unknown): EncyclopediaStatistics | null {
	if (!isRecord(body)) return null;
	const articles = readCount(body.articles);
	const languages = readCount(body.languages);
	const revisions = readCount(body.revisions);
	if (articles === null || languages === null || revisions === null) return null;
	return { articles, languages, revisions };
}
