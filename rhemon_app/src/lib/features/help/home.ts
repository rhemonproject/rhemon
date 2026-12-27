// SPDX-License-Identifier: AGPL-3.0-only

import type { HelpEntry, HelpTopic } from './types.ts';

export const COMMON_QUESTION_SLUGS = [
	'create-an-account',
	'confirmation-email-missing',
	'password-and-sessions',
	'image-credits',
	'report-content'
] as const;

export const FIRST_STEP_SLUGS = ['what-is-rhemon', 'getting-started', 'create-an-account'] as const;

export const FEEDBACK_SLUG = 'give-feedback';

export function pickHelpArticles(topics: HelpTopic[], slugs: readonly string[]): HelpEntry[] {
	const articles = new Map(
		topics
			.flatMap(({ entries }) => entries)
			.filter(({ kind }) => kind === 'article')
			.map((entry) => [entry.slug, entry])
	);
	return slugs.flatMap((slug) => articles.get(slug) ?? []);
}
