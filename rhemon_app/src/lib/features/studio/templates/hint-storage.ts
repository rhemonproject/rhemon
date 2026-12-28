// SPDX-License-Identifier: AGPL-3.0-only

import { isTemplateHint, type TemplateHint } from './registry.ts';

export const TEMPLATE_HINTS_KEY = 'rhemon-studio-template-hints';

export type HintMap = ReadonlyMap<string, TemplateHint>;

type DraftHints = Record<string, Record<string, TemplateHint>>;

type StoredHints = Record<string, DraftHints>;

export interface HintOwner {
	accountId: string;
	draftId: string;
}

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

function hasEntries(value: object): boolean {
	return Object.keys(value).length > 0;
}

function readDraftHints(value: unknown): DraftHints {
	if (!isRecord(value)) return {};
	return Object.fromEntries(
		Object.entries(value)
			.map(([draftId, hints]) => [draftId, readHintEntries(hints)] as const)
			.filter(([, hints]) => hasEntries(hints))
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
				.map(([accountId, drafts]) => [accountId, readDraftHints(drafts)] as const)
				.filter(([, drafts]) => hasEntries(drafts))
		);
	} catch {
		return {};
	}
}

function writeAccount(storage: Storage, all: StoredHints, accountId: string, drafts: DraftHints) {
	if (hasEntries(drafts)) all[accountId] = drafts;
	else delete all[accountId];
	if (hasEntries(all)) storage.setItem(TEMPLATE_HINTS_KEY, JSON.stringify(all));
	else storage.removeItem(TEMPLATE_HINTS_KEY);
}

export function readStoredHints(storage: Storage, { accountId, draftId }: HintOwner): HintMap {
	return new Map(Object.entries(readAll(storage)[accountId]?.[draftId] ?? {}));
}

export function storeHints(storage: Storage, { accountId, draftId }: HintOwner, hints: HintMap) {
	const all = readAll(storage);
	const drafts = all[accountId] ?? {};
	if (hints.size === 0) delete drafts[draftId];
	else drafts[draftId] = Object.fromEntries(hints);
	writeAccount(storage, all, accountId, drafts);
}

export function moveStoredHints(
	storage: Storage,
	{ accountId, draftId }: HintOwner,
	to: string,
	hints: HintMap
) {
	const all = readAll(storage);
	const drafts = all[accountId] ?? {};
	delete drafts[draftId];
	if (hints.size > 0) drafts[to] = Object.fromEntries(hints);
	writeAccount(storage, all, accountId, drafts);
}

export function keepStoredHints(
	storage: Storage,
	accountId: string,
	draftIds: ReadonlySet<string>
) {
	const all = readAll(storage);
	const drafts = all[accountId] ?? {};
	const kept = Object.fromEntries(Object.entries(drafts).filter(([id]) => draftIds.has(id)));
	if (Object.keys(kept).length < Object.keys(drafts).length) {
		writeAccount(storage, all, accountId, kept);
	}
}
