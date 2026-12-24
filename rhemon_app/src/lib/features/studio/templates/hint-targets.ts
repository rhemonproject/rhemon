// SPDX-License-Identifier: AGPL-3.0-only

import { hasInlineContent } from '#lib/features/documents/content.ts';
import type { ArticleDocument, NodeId } from '#lib/features/documents/types.ts';
import type { HintLookup } from './template-hints.ts';

export interface HintItem {
	id: unknown;
	empty: boolean;
}

export interface HintBlock extends HintItem {
	type: unknown;
	items?: readonly HintItem[];
}

export type HintPart =
	| { kind: 'node' }
	| { kind: 'area' }
	| { kind: 'block'; block: number }
	| { kind: 'item'; block: number; item: number }
	| { kind: 'fact'; entry: number };

export interface HintPlacement {
	nodeId: NodeId;
	part: HintPart;
	text: string;
}

const RENDERED_BLOCK_TYPES: ReadonlySet<unknown> = new Set(['paragraph', 'quote', 'list']);

function lookUp(hint: HintLookup, id: unknown): string | undefined {
	return typeof id === 'string' ? hint(id) : undefined;
}

function listRecords(value: unknown): Record<string, unknown>[] {
	return Array.isArray(value)
		? value.filter(
				(entry): entry is Record<string, unknown> => typeof entry === 'object' && entry !== null
			)
		: [];
}

export function describeHintBlocks(blocks: unknown): HintBlock[] {
	return listRecords(blocks).map((block) => ({
		id: block.id,
		type: block.type,
		empty: !hasInlineContent(block.content),
		items:
			block.type === 'list'
				? listRecords(block.items).map((item) => ({
						id: item.id,
						empty: !hasInlineContent(item.content)
					}))
				: undefined
	}));
}

export function hasOnlyEmptyParagraph(blocks: readonly HintBlock[]): boolean {
	return blocks.length === 1 && blocks[0].type === 'paragraph' && blocks[0].empty;
}

export function findRootHint(blocks: readonly HintBlock[], hint: HintLookup): string | undefined {
	return hasOnlyEmptyParagraph(blocks) ? lookUp(hint, blocks[0].id) : undefined;
}

function findItemHint(
	list: HintBlock,
	item: HintItem,
	index: number,
	hint: HintLookup
): string | undefined {
	if (!item.empty) return undefined;
	return lookUp(hint, item.id) ?? (index === 0 ? lookUp(hint, list.id) : undefined);
}

export function mapBlockHints(blocks: readonly HintBlock[], hint: HintLookup): Map<string, string> {
	const hints = new Map<string, string>();
	if (hasOnlyEmptyParagraph(blocks)) return hints;
	for (const block of blocks) {
		const text = block.type === 'paragraph' && block.empty ? lookUp(hint, block.id) : undefined;
		if (text !== undefined && typeof block.id === 'string') hints.set(block.id, text);
		block.items?.forEach((item, index) => {
			const itemText = findItemHint(block, item, index, hint);
			if (itemText !== undefined && typeof item.id === 'string') hints.set(item.id, itemText);
		});
	}
	return hints;
}

function placeTextHints(nodeId: NodeId, blocks: unknown, hint: HintLookup): HintPlacement[] {
	const described = describeHintBlocks(blocks).filter((block) =>
		RENDERED_BLOCK_TYPES.has(block.type)
	);
	const root = findRootHint(described, hint);
	if (root !== undefined) return [{ nodeId, part: { kind: 'block', block: 0 }, text: root }];
	const hints = mapBlockHints(described, hint);
	return described.flatMap((block, index): HintPlacement[] => {
		const text = typeof block.id === 'string' ? hints.get(block.id) : undefined;
		if (text !== undefined) return [{ nodeId, part: { kind: 'block', block: index }, text }];
		return (block.items ?? []).flatMap((item, itemIndex) => {
			const itemText = typeof item.id === 'string' ? hints.get(item.id) : undefined;
			return itemText === undefined
				? []
				: [{ nodeId, part: { kind: 'item', block: index, item: itemIndex }, text: itemText }];
		});
	});
}

function placeFactHints(nodeId: NodeId, entries: unknown, hint: HintLookup): HintPlacement[] {
	return listRecords(entries).flatMap((entry, index) => {
		const text = hasInlineContent(entry.value) ? undefined : lookUp(hint, entry.id);
		return text === undefined ? [] : [{ nodeId, part: { kind: 'fact', entry: index }, text }];
	});
}

export function listHintPlacements(document: ArticleDocument, hint: HintLookup): HintPlacement[] {
	return Object.entries(document.nodes).flatMap(([nodeId, node]): HintPlacement[] => {
		if (node.type === 'heading') {
			const text = hasInlineContent(node.content) ? undefined : hint(nodeId);
			return text === undefined ? [] : [{ nodeId, part: { kind: 'node' }, text }];
		}
		if (node.type === 'group') {
			const text =
				Array.isArray(node.children) && node.children.length > 0 ? undefined : hint(nodeId);
			return text === undefined ? [] : [{ nodeId, part: { kind: 'area' }, text }];
		}
		if (node.type === 'text') return placeTextHints(nodeId, node.blocks, hint);
		return node.type === 'facts' ? placeFactHints(nodeId, node.entries, hint) : [];
	});
}
