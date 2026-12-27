// SPDX-License-Identifier: AGPL-3.0-only

import { afterEach, describe, expect, it, vi } from 'vitest';
import { closePage, openPage, signOutTestAccount } from '#lib/testing/page-harness.ts';
import type { PublishedArticle } from './api.ts';
import ArticleDetails from './ArticleDetails.svelte';

vi.mock('$app/state', () => import('#lib/testing/page-state.ts'));

const ARTICLE: PublishedArticle = {
	id: '0198f2d0-0000-7000-8000-000000000101',
	slug: 'granite',
	language: 'en',
	title: 'Granite',
	revision: {
		id: '0198f2d0-0000-7000-8000-000000000102',
		parentId: null,
		author: null,
		summary: '',
		createdAt: '2026-12-20T10:00:00Z'
	},
	document: { schema: 1, root: 'root', nodes: {}, sources: {} },
	translationSource: null
};

let requested: string[];

function answerStatistics(response: () => Response): void {
	requested = [];
	signOutTestAccount();
	vi.stubGlobal('fetch', (input: RequestInfo | URL) => {
		const path = input instanceof Request ? input.url : String(input);
		if (!path.endsWith('/statistics')) {
			return Promise.resolve(
				Response.json({ error: { code: 'unauthenticated', message: '' } }, { status: 401 })
			);
		}
		requested.push(path);
		return Promise.resolve(response());
	});
}

function readDetails(): string {
	return document.querySelector('.article-details')?.textContent.replace(/\s+/g, ' ') ?? '';
}

afterEach(closePage);

describe('article statistics', () => {
	it.each([
		[{ revisions: 12, authors: { people: 3, bots: 1 } }, '12 revisions by 3 people and 1 bot'],
		[{ revisions: 1, authors: { people: 1, bots: 0 } }, '1 revision by 1 person'],
		[{ revisions: 2, authors: { people: 0, bots: 1 } }, '2 revisions by 1 bot']
	])('counts the revisions and authors of the article', async (statistics, expected) => {
		answerStatistics(() => Response.json(statistics));

		await openPage(1280, ArticleDetails, { article: ARTICLE, versions: [] });

		await vi.waitFor(() => expect(readDetails()).toContain(expected));
		expect(requested).toEqual([`/api/v1/articles/${ARTICLE.id}/statistics`]);
	});

	it('leaves the counts out when they cannot be loaded', async () => {
		answerStatistics(() => Response.json({ error: { code: 'internal_error' } }, { status: 500 }));

		await openPage(1280, ArticleDetails, { article: ARTICLE, versions: [] });

		await vi.waitFor(() => expect(requested).toHaveLength(1));
		expect(readDetails()).not.toContain('revision');
		expect(readDetails()).toContain('View history');
	});
});
