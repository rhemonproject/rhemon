// SPDX-License-Identifier: AGPL-3.0-only

import type { HintPart, HintPlacement } from '../../templates/hint-targets.ts';
import { HINT_ATTRIBUTE } from '../../text/hint-plugin.ts';
import { NODE_ID_ATTRIBUTE } from '../measure.ts';

const AREA_ATTRIBUTE = 'data-studio-hint-area';

function findPart(frame: Element, part: HintPart): Element | undefined {
	const content = frame.firstElementChild ?? undefined;
	switch (part.kind) {
		case 'node':
		case 'area':
			return content;
		case 'block':
			return content?.children[part.block];
		case 'item':
			return content?.children[part.block]?.children[part.item];
		case 'fact':
			return frame.querySelectorAll('dd')[part.entry];
	}
}

export function markHints(stage: HTMLElement, placements: readonly HintPlacement[]): () => void {
	const marked: Element[] = [];
	for (const { nodeId, part, text } of placements) {
		const frame = stage.querySelector(`[${NODE_ID_ATTRIBUTE}="${CSS.escape(nodeId)}"]`);
		const element = frame ? findPart(frame, part) : undefined;
		if (!element) continue;
		element.setAttribute(HINT_ATTRIBUTE, text);
		element.toggleAttribute(AREA_ATTRIBUTE, part.kind === 'area');
		marked.push(element);
	}
	return () => {
		for (const element of marked) {
			element.removeAttribute(HINT_ATTRIBUTE);
			element.removeAttribute(AREA_ATTRIBUTE);
		}
	};
}
