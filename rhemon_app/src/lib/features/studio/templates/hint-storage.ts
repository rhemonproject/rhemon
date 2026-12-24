// SPDX-License-Identifier: AGPL-3.0-only

import { isTemplateHint, type TemplateHint } from './registry.ts';

export const TEMPLATE_HINTS_KEY = 'rhemon-studio-template-hints';

export type HintMap = ReadonlyMap<string, TemplateHint>;

type StoredHints = Record<string, Record<string, TemplateHint>>;

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function readHintEntries(value: unknown): Record<string, TemplateHint> {
	if (!isRecord(value)) return {};
	return Object.fromEntries(
		Object.entries(value).filter((entry): entry is [string, TemplateHint] =>
			isTemplateHint(entry[1])
		)
	);
}

function readAll(storage: Storage): StoredHints {
	const stored = storage.getItem(TEMPLATE_HINTS_KEY);
	if (stored === null) return {};
	try {
		const parsed: unknown = JSON.parse(stored);
		if (!isRecord(parsed)) return {};
		return Object.fromEntries(
			Object.entries(parsed)
				.map(([draftId, hints]) => [draftId, readHintEntries(hints)] as const)
				.filter(([, hints]) => Object.keys(hints).length > 0)
		);
	} catch {
		return {};
	}
}

function writeAll(storage: Storage, all: StoredHints) {
	if (Object.keys(all).length === 0) storage.removeItem(TEMPLATE_HINTS_KEY);
	else storage.setItem(TEMPLATE_HINTS_KEY, JSON.stringify(all));
}

export function readStoredHints(storage: Storage, draftId: string): HintMap {
	return new Map(Object.entries(readAll(storage)[draftId] ?? {}));
}

export function storeHints(storage: Storage, draftId: string, hints: HintMap) {
	const all = readAll(storage);
	if (hints.size === 0) delete all[draftId];
	else all[draftId] = Object.fromEntries(hints);
	writeAll(storage, all);
}

export function moveStoredHints(storage: Storage, from: string, to: string, hints: HintMap) {
	const all = readAll(storage);
	delete all[from];
	if (hints.size > 0) all[to] = Object.fromEntries(hints);
	writeAll(storage, all);
}

export function keepStoredHints(storage: Storage, draftIds: ReadonlySet<string>) {
	const all = readAll(storage);
	const kept = Object.fromEntries(Object.entries(all).filter(([id]) => draftIds.has(id)));
	if (Object.keys(kept).length < Object.keys(all).length) writeAll(storage, kept);
}
