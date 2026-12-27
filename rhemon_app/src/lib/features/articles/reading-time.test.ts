// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import { buildDocumentTree } from '#lib/features/documents/tree.ts';
import type { ArticleDocument } from '#lib/features/documents/types.ts';
import { countReadableWords, estimateReadingMinutes } from './reading-time.ts';

function createDocument(nodes: ArticleDocument['nodes'], children: string[]): ArticleDocument {
	return {
		schema: 1,
		root: 'root',
		nodes: { root: { type: 'article', children }, ...nodes },
		sources: {}
	};
}

function countWords(document: ArticleDocument, language?: string): number {
	return countReadableWords(document, buildDocumentTree(document), language);
}

describe('countReadableWords', () => {
	it('counts the words of paragraphs, quotes and list items but not of headings', () => {
		const document = createDocument(
			{
				title: { type: 'heading', content: [{ type: 'text', text: 'Basalt rock' }] },
				text: {
					type: 'text',
					blocks: [
						{ id: 'p', type: 'paragraph', content: [{ type: 'text', text: 'A fine, dark rock.' }] },
						{
							id: 'q',
							type: 'quote',
							content: [{ type: 'text', text: 'Hard as stone' }],
							attribution: [{ type: 'text', text: 'Ada' }]
						},
						{
							id: 'l',
							type: 'list',
							ordered: false,
							items: [
								{ id: 'i1', content: [{ type: 'text', text: 'Columns' }] },
								{ id: 'i2', content: [{ type: 'text', text: 'Pillow lava' }] }
							]
						}
					]
				}
			},
			['title', 'text']
		);

		expect(countWords(document, 'en')).toBe(4 + 3 + 1 + 1 + 2);
	});

	it('counts words in scripts without spaces', () => {
		const document = createDocument(
			{
				text: {
					type: 'text',
					blocks: [
						{
							id: 'p',
							type: 'paragraph',
							content: [{ type: 'text', text: '玄武岩は火山岩です。' }]
						}
					]
				}
			},
			['text']
		);

		expect(countWords(document, 'ja')).toBeGreaterThan(1);
	});
});

describe('estimateReadingMinutes', () => {
	it('rounds up to whole minutes and never shows less than one', () => {
		expect(estimateReadingMinutes(0)).toBe(1);
		expect(estimateReadingMinutes(200)).toBe(1);
		expect(estimateReadingMinutes(201)).toBe(2);
		expect(estimateReadingMinutes(1400)).toBe(7);
	});
});
