// SPDX-License-Identifier: AGPL-3.0-only

import {
	listBlockContents,
	listKnownBlocks,
	toPlainText
} from '#lib/features/documents/content.ts';
import { listReadingOrder, type DocumentTree } from '#lib/features/documents/tree.ts';
import type { ArticleDocument } from '#lib/features/documents/types.ts';

const WORDS_PER_MINUTE = 200;

export function countReadableWords(
	document: ArticleDocument,
	tree: DocumentTree,
	language?: string
): number {
	const segmenter = new Intl.Segmenter(language, { granularity: 'word' });
	let words = 0;
	for (const id of listReadingOrder(document, tree)) {
		const node = document.nodes[id];
		if (node.type !== 'text') continue;
		for (const block of listKnownBlocks(node.blocks)) {
			for (const content of listBlockContents(block)) {
				for (const segment of segmenter.segment(toPlainText(content))) {
					if (segment.isWordLike) words += 1;
				}
			}
		}
	}
	return words;
}

export function estimateReadingMinutes(words: number): number {
	return Math.max(1, Math.ceil(words / WORDS_PER_MINUTE));
}
