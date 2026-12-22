// SPDX-License-Identifier: AGPL-3.0-only

import { m } from '#lib/paraglide/messages.js';
import type { ArticleDocument } from '#lib/features/documents/types.ts';
import { BREAKPOINT_LABELS } from '../canvas/breakpoints.ts';
import { resolveElement } from '../elements/registry.ts';
import type { Diagnostic } from './diagnostics.ts';

export function describeDiagnosticPlace(document: ArticleDocument, diagnostic: Diagnostic): string {
	const node = diagnostic.nodeId === undefined ? undefined : document.nodes[diagnostic.nodeId];
	const subject = diagnostic.breakpoint
		? m.studio_checks_subject_canvas()
		: m.studio_checks_subject_sources();
	const parts = [node ? resolveElement(node).label : subject];
	if (diagnostic.breakpoint) parts.push(BREAKPOINT_LABELS[diagnostic.breakpoint]);
	return parts.join(' · ');
}
