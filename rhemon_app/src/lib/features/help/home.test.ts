// SPDX-License-Identifier: AGPL-3.0-only

import { beforeEach, describe, expect, it } from 'vitest';
import { locales, overwriteGetLocale } from '#lib/paraglide/runtime.js';
import { listHelpTopics } from './documents.server.ts';
import {
	COMMON_QUESTION_SLUGS,
	FEEDBACK_SLUG,
	FIRST_STEP_SLUGS,
	pickHelpArticles
} from './home.ts';
import type { HelpEntry, HelpTopic } from './types.ts';

function entry(kind: HelpEntry['kind'], slug: string): HelpEntry {
	return { kind, slug, title: slug, summary: '', category: 'troubleshooting', draft: false };
}

describe('pickHelpArticles', () => {
	const topics: HelpTopic[] = [
		{
			category: 'troubleshooting',
			entries: [entry('article', 'first'), entry('policy', 'rules'), entry('article', 'second')]
		}
	];

	it('keeps the requested order', () => {
		expect(pickHelpArticles(topics, ['second', 'first']).map(({ slug }) => slug)).toEqual([
			'second',
			'first'
		]);
	});

	it('skips missing slugs and policies', () => {
		expect(pickHelpArticles(topics, ['missing', 'rules', 'first']).map(({ slug }) => slug)).toEqual(
			['first']
		);
	});
});

describe.each(locales)('help home entries in %s', (locale) => {
	beforeEach(() => overwriteGetLocale(() => locale));

	it.each([
		['common questions', COMMON_QUESTION_SLUGS],
		['first steps', FIRST_STEP_SLUGS],
		['feedback', [FEEDBACK_SLUG]]
	])('finds every article of the %s', async (_, slugs) => {
		const articles = pickHelpArticles(await listHelpTopics(), slugs);

		expect(articles.map(({ slug }) => slug)).toEqual([...slugs]);
	});
});
