// SPDX-License-Identifier: AGPL-3.0-only

import type { Node as EditorNode } from 'prosemirror-model';
import { Plugin } from 'prosemirror-state';
import { Decoration, DecorationSet } from 'prosemirror-view';
import {
	hasOnlyEmptyParagraph,
	mapBlockHints,
	type HintBlock,
	type HintItem
} from '../templates/hint-targets.ts';
import type { HintLookup } from '../templates/template-hints.ts';

export const HINT_ATTRIBUTE = 'data-studio-hint';

export interface HintPluginOptions {
	blocks: HintLookup;
	root?: string;
}

interface PositionedBlock extends HintBlock {
	position: number;
	node: EditorNode;
	itemPositions: number[];
}

function readNodeId(node: EditorNode): string {
	const id: unknown = node.attrs.id;
	return typeof id === 'string' ? id : '';
}

function describeEditorBlocks(doc: EditorNode): PositionedBlock[] {
	const blocks: PositionedBlock[] = [];
	doc.forEach((node, position) => {
		const items: HintItem[] = [];
		const itemPositions: number[] = [];
		if (node.type.name === 'list') {
			node.forEach((item, offset) => {
				items.push({ id: readNodeId(item), empty: item.content.size === 0 });
				itemPositions.push(position + 1 + offset);
			});
		}
		blocks.push({
			id: readNodeId(node),
			type: node.type.name,
			empty: node.content.size === 0,
			items: node.type.name === 'list' ? items : undefined,
			position,
			node,
			itemPositions
		});
	});
	return blocks;
}

function decorate(position: number, node: EditorNode, text: string): Decoration {
	return Decoration.node(position, position + node.nodeSize, { [HINT_ATTRIBUTE]: text });
}

function decorateBlocks(doc: EditorNode, { blocks: hint, root }: HintPluginOptions) {
	const blocks = describeEditorBlocks(doc);
	if (hasOnlyEmptyParagraph(blocks)) {
		const [only] = blocks;
		return root === undefined ? [] : [decorate(only.position, only.node, root)];
	}
	const hints = mapBlockHints(blocks, hint);
	return blocks.flatMap((block) => {
		const text = hints.get(readNodeId(block.node));
		if (text !== undefined) return [decorate(block.position, block.node, text)];
		return block.itemPositions.flatMap((position, index) => {
			const item = block.node.child(index);
			const itemText = hints.get(readNodeId(item));
			return itemText === undefined ? [] : [decorate(position, item, itemText)];
		});
	});
}

function describeRootAttributes(doc: EditorNode, root: string | undefined): Record<string, string> {
	if (root === undefined) return {};
	if (doc.type.inlineContent) {
		return doc.content.size === 0 ? { [HINT_ATTRIBUTE]: root, 'aria-placeholder': root } : {};
	}
	return hasOnlyEmptyParagraph(describeEditorBlocks(doc)) ? { 'aria-placeholder': root } : {};
}

export function createHintPlugin(options: HintPluginOptions): Plugin {
	return new Plugin({
		props: {
			attributes: (state) => describeRootAttributes(state.doc, options.root),
			decorations: (state) =>
				state.doc.type.inlineContent
					? null
					: DecorationSet.create(state.doc, decorateBlocks(state.doc, options))
		}
	});
}
