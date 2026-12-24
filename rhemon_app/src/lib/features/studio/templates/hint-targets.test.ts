// SPDX-License-Identifier: AGPL-3.0-only

import { describe, expect, it } from 'vitest';
import type { ArticleDocument } from '#lib/features/documents/types.ts';
import { listHintPlacements } from './hint-targets.ts';

const HINTS: Readonly<Record<string, string>> = {
	title: 'Name of the subject',
	intro: 'Summarize the subject.',
	timeline: 'List the key dates.',
	second: 'Explain the second point.',
	born: 'Date and place of birth',
	died: 'Date and place of death',
	slot: 'Place an image here.'
};

function paragraph(id: string, text = '') {
	return { type: 'paragraph', id, content: text === '' ? [] : [{ type: 'text', text }] };
}

const DOCUMENT: ArticleDocument = {
	schema: 1,
	root: 'article',
	nodes: {
		article: {
			type: 'article',
			children: ['heading', 'introduction', 'dates', 'mixed', 'facts', 'slot']
		},
		heading: { type: 'heading', content: [] },
		introduction: { type: 'text', blocks: [paragraph('intro')] },
		dates: {
			type: 'text',
			blocks: [
				{
					type: 'list',
					id: 'timeline',
					ordered: false,
					items: [
						{ id: 'first-date', content: [] },
						{ id: 'second-date', content: [] }
					]
				}
			]
		},
		mixed: {
			type: 'text',
			blocks: [{ type: 'chart' }, paragraph('first', 'Written'), paragraph('second')]
		},
		slot: { type: 'group', children: [] },
		facts: {
			type: 'facts',
			entries: [
				{ id: 'born', label: [{ type: 'text', text: 'Born' }], value: [] },
				{
					id: 'died',
					label: [{ type: 'text', text: 'Died' }],
					value: [{ type: 'text', text: '1902' }]
				}
			]
		}
	},
	sources: {}
};

describe('template hint placements', () => {
	it('places hints only in the empty parts they target', () => {
		const lookUp = (id: string) => (id === 'heading' ? HINTS.title : HINTS[id]);

		expect(listHintPlacements(DOCUMENT, lookUp)).toEqual([
			{ nodeId: 'heading', part: { kind: 'node' }, text: 'Name of the subject' },
			{ nodeId: 'introduction', part: { kind: 'block', block: 0 }, text: 'Summarize the subject.' },
			{ nodeId: 'dates', part: { kind: 'item', block: 0, item: 0 }, text: 'List the key dates.' },
			{ nodeId: 'mixed', part: { kind: 'block', block: 1 }, text: 'Explain the second point.' },
			{ nodeId: 'slot', part: { kind: 'area' }, text: 'Place an image here.' },
			{ nodeId: 'facts', part: { kind: 'fact', entry: 0 }, text: 'Date and place of birth' }
		]);
	});

	it('places nothing once the text is written', () => {
		const written = structuredClone(DOCUMENT);
		written.nodes.heading.content = [{ type: 'text', text: 'Ada Lovelace' }];
		written.nodes.introduction.blocks = [paragraph('intro', 'A mathematician.')];

		const placed = listHintPlacements(written, (id) => HINTS[id]).map(({ nodeId }) => nodeId);

		expect(placed).toEqual(['dates', 'mixed', 'slot', 'facts']);
	});
});
