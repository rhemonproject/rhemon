// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import type { Change } from '#lib/features/changes/api.ts';
import type { DraftEntry } from '../drafts/draft-entries.ts';
import {
	combineDocuments,
	describeDraftDocument,
	describePublishedDocuments,
	filterDocuments,
	type StartDocument
} from './start-documents.ts';

const LOCALE = 'en';

function draft(overrides: Partial<DraftEntry>): DraftEntry {
	return {
		key: 'draft:1',
		title: 'Granite',
		location: { kind: 'draft', draftId: '1' },
		updatedAt: '2026-12-20T10:00:00Z',
		unsaved: false,
		language: 'en',
		...overrides
	};
}

function change(id: string, title: string, createdAt: string): Change {
	return {
		id: `change-${id}-${createdAt}`,
		kind: 'revision',
		createdAt,
		article: { id, language: 'de', slug: id, title, titleRedacted: false },
		actor: null,
		revision: null,
		details: null
	};
}

describe('describeDraftDocument', () => {
	it('names the status of every kind of draft', () => {
		expect(describeDraftDocument(draft({})).status).toBe('new');
		expect(describeDraftDocument(draft({ unsaved: true })).status).toBe('unsaved');
		expect(
			describeDraftDocument(draft({ location: { kind: 'article', articleId: 'a' } })).status
		).toBe('changes');
		expect(describeDraftDocument(draft({ location: { kind: 'profile' } })).status).toBe('profile');
		const translation = draft({
			translation: { source: { articleId: 'a', revisionId: 'r' }, language: 'fr' }
		});
		expect(describeDraftDocument(translation)).toMatchObject({
			status: 'translation',
			language: 'fr'
		});
	});
});

describe('describePublishedDocuments', () => {
	it('keeps the latest change of every article and hides redacted titles', () => {
		const redacted = change('c', 'Removed', '2026-12-18T00:00:00Z');
		redacted.article.titleRedacted = true;
		const documents = describePublishedDocuments([
			change('a', 'Basalt', '2026-12-21T00:00:00Z'),
			change('a', 'Basalt', '2026-12-19T00:00:00Z'),
			redacted
		]);
		expect(documents.map(({ title, updatedAt }) => [title, updatedAt])).toEqual([
			['Basalt', '2026-12-21T00:00:00Z'],
			['', '2026-12-18T00:00:00Z']
		]);
	});
});

describe('combineDocuments', () => {
	it('lists a published article only once when a draft of it exists', () => {
		const drafts = [
			describeDraftDocument(draft({ location: { kind: 'article', articleId: 'a' } }))
		];
		const published = describePublishedDocuments([
			change('a', 'Basalt', '2026-12-21T00:00:00Z'),
			change('b', 'Quartz', '2026-12-22T00:00:00Z')
		]);
		expect(combineDocuments(drafts, published).map(({ status }) => status)).toEqual([
			'published',
			'changes'
		]);
	});
});

describe('filterDocuments', () => {
	const documents: StartDocument[] = [
		describeDraftDocument(draft({ key: '1', title: 'Granite' })),
		describeDraftDocument(
			draft({ key: '2', title: 'Your profile', location: { kind: 'profile' } })
		),
		...describePublishedDocuments([change('a', 'Basalt', '2026-12-21T00:00:00Z')])
	];

	function titles(filter: Parameters<typeof filterDocuments>[1]): string[] {
		return filterDocuments(documents, filter, LOCALE).map(({ title }) => title);
	}

	it('shows the documents of a section', () => {
		expect(titles({ section: 'recent', query: '', status: 'all' })).toHaveLength(3);
		expect(titles({ section: 'drafts', query: '', status: 'all' })).toEqual(['Granite']);
		expect(titles({ section: 'published', query: '', status: 'all' })).toEqual(['Basalt']);
		expect(titles({ section: 'profile', query: '', status: 'all' })).toEqual(['Your profile']);
	});

	it('searches titles regardless of case and filters by status', () => {
		expect(titles({ section: 'recent', query: ' GRAN ', status: 'all' })).toEqual(['Granite']);
		expect(titles({ section: 'recent', query: '', status: 'published' })).toEqual(['Basalt']);
	});
});
