// SPDX-License-Identifier: AGPL-3.0-only

import { hasInlineContent } from '#lib/features/documents/content.ts';
import type { ArticleDocument, DocumentNode, Inline } from '#lib/features/documents/types.ts';
import { describeTemplateHint, type TemplateEdition, type TemplateHint } from './registry.ts';

function fillEmpty(content: unknown, hint: TemplateHint | undefined, label: string): unknown {
	if (hint === undefined || hasInlineContent(content)) return content;
	const text = hint === 'title' ? label : describeTemplateHint(hint);
	return [{ type: 'text', text }] satisfies Inline[];
}

function fillBlocks(blocks: unknown, edition: TemplateEdition, label: string): unknown {
	if (!Array.isArray(blocks)) return blocks;
	return blocks.map((block: Record<string, unknown>) =>
		block.type === 'paragraph'
			? { ...block, content: fillEmpty(block.content, edition.hints[block.id as string], label) }
			: block
	);
}

function fillNode(
	id: string,
	node: DocumentNode,
	edition: TemplateEdition,
	label: string
): DocumentNode {
	if (node.type === 'heading') {
		return { ...node, content: fillEmpty(node.content, edition.hints[id], label) };
	}
	if (node.type === 'text') return { ...node, blocks: fillBlocks(node.blocks, edition, label) };
	return node;
}

export function createTemplatePreview(edition: TemplateEdition): ArticleDocument {
	const { document, template } = edition;
	const label = template.label();
	return {
		...document,
		nodes: Object.fromEntries(
			Object.entries(document.nodes).map(([id, node]) => [id, fillNode(id, node, edition, label)])
		)
	};
}
