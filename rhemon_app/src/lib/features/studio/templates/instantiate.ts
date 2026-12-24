// SPDX-License-Identifier: AGPL-3.0-only

import { remintElementIds } from '#lib/features/documents/element-ids.ts';
import type { ArticleDocument, DocumentNode, NodeId } from '#lib/features/documents/types.ts';
import { isConnector, remapConnector } from '../connectors/connections.ts';
import type { TemplateEdition, TemplateHint } from './registry.ts';

export type TemplateSource = Pick<TemplateEdition, 'document' | 'hints'>;

export interface TemplateInstance {
	readonly document: ArticleDocument;
	readonly hints: ReadonlyMap<NodeId, TemplateHint>;
}

function collectElementIds(value: unknown, ids: string[] = []): string[] {
	if (Array.isArray(value)) {
		for (const entry of value) collectElementIds(entry, ids);
	} else if (typeof value === 'object' && value !== null) {
		for (const [key, entry] of Object.entries(value)) {
			if (key === 'id' && typeof entry === 'string') ids.push(entry);
			else collectElementIds(entry, ids);
		}
	}
	return ids;
}

function remintPalette(node: DocumentNode, createId: () => NodeId): DocumentNode {
	const palette: unknown = node.palette;
	if (!Array.isArray(palette)) return node;
	return {
		...node,
		palette: (palette as unknown[]).map((swatch) => ({ ...(swatch as object), id: createId() }))
	};
}

function remapNodeIds(node: DocumentNode, nodeIds: ReadonlyMap<NodeId, NodeId>): DocumentNode {
	const remapped = isConnector(node) ? remapConnector(node, nodeIds) : node;
	const children: unknown = remapped.children;
	if (!Array.isArray(children)) return remapped;
	return {
		...remapped,
		children: (children as NodeId[]).map((child) => nodeIds.get(child) ?? child)
	};
}

export function instantiateTemplate(
	template: TemplateSource,
	createId: () => NodeId
): TemplateInstance {
	const { document, hints } = template;
	const { nodes: templateNodes, ...fields } = document;
	const nodeIds = new Map(Object.keys(templateNodes).map((id) => [id, createId()]));
	const ids = new Map<string, string>(nodeIds);
	const nodes: Record<NodeId, DocumentNode> = {};
	for (const [id, node] of Object.entries(templateNodes)) {
		const reminted = remintPalette(remintElementIds(structuredClone(node), createId), createId);
		const previous = collectElementIds(node);
		collectElementIds(reminted).forEach((next, index) => ids.set(previous[index], next));
		nodes[nodeIds.get(id) ?? id] = remapNodeIds(reminted, nodeIds);
	}
	return {
		document: {
			...structuredClone(fields),
			root: nodeIds.get(document.root) ?? document.root,
			nodes
		},
		hints: new Map(
			Object.entries(hints).flatMap(([id, hint]) => {
				const next = ids.get(id);
				return next === undefined ? [] : [[next, hint] as const];
			})
		)
	};
}
