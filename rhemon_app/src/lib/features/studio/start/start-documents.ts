// SPDX-License-Identifier: AGPL-3.0-only

import type { Change } from '#lib/features/changes/api.ts';
import type { DraftEntry } from '../drafts/draft-entries.ts';

export type StartSection = 'recent' | 'drafts' | 'published' | 'profile';

export type DocumentStatus =
	'unsaved' | 'new' | 'translation' | 'changes' | 'profile' | 'published';

export interface StartDocument {
	key: string;
	title: string;
	language: string | undefined;
	status: DocumentStatus;
	updatedAt: string;
	location: StartLocation;
}

export type StartLocation = DraftEntry['location'] | { kind: 'published'; articleId: string };

export interface StartFilter {
	section: StartSection;
	query: string;
	status: DocumentStatus | 'all';
}

const SECTION_STATUSES: Readonly<Record<StartSection, readonly DocumentStatus[] | undefined>> = {
	recent: undefined,
	drafts: ['unsaved', 'new', 'translation', 'changes'],
	published: ['published'],
	profile: ['profile']
};

function readDraftStatus(entry: DraftEntry): DocumentStatus {
	if (entry.location.kind === 'profile') return 'profile';
	if (entry.unsaved) return 'unsaved';
	if (entry.location.kind === 'article') return 'changes';
	return entry.translation ? 'translation' : 'new';
}

export function describeDraftDocument(entry: DraftEntry): StartDocument {
	return {
		key: entry.key,
		title: entry.title,
		language: entry.translation?.language ?? entry.language,
		status: readDraftStatus(entry),
		updatedAt: entry.updatedAt,
		location: entry.location
	};
}

export function describePublishedDocuments(changes: readonly Change[]): StartDocument[] {
	const seen = new Set<string>();
	const documents: StartDocument[] = [];
	for (const { article, createdAt } of changes) {
		if (seen.has(article.id)) continue;
		seen.add(article.id);
		documents.push({
			key: `published:${article.id}`,
			title: article.titleRedacted ? '' : article.title,
			language: article.language,
			status: 'published',
			updatedAt: createdAt,
			location: { kind: 'published', articleId: article.id }
		});
	}
	return documents;
}

function draftedArticles(documents: readonly StartDocument[]): Set<string> {
	return new Set(
		documents.flatMap(({ location }) => (location.kind === 'article' ? [location.articleId] : []))
	);
}

export function combineDocuments(
	drafts: readonly StartDocument[],
	published: readonly StartDocument[]
): StartDocument[] {
	const drafted = draftedArticles(drafts);
	const unique = published.filter(
		({ location }) => location.kind !== 'published' || !drafted.has(location.articleId)
	);
	return [...drafts, ...unique].sort((a, b) => b.updatedAt.localeCompare(a.updatedAt));
}

export function listSectionStatuses(section: StartSection): readonly DocumentStatus[] | undefined {
	return SECTION_STATUSES[section];
}

export function filterDocuments(
	documents: readonly StartDocument[],
	{ section, query, status }: StartFilter,
	locale: string
): StartDocument[] {
	const statuses = SECTION_STATUSES[section];
	const needle = query.trim().toLocaleLowerCase(locale);
	return documents.filter(
		(document) =>
			(statuses === undefined || statuses.includes(document.status)) &&
			(status === 'all' || document.status === status) &&
			(needle === '' || document.title.toLocaleLowerCase(locale).includes(needle))
	);
}
