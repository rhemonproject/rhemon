// SPDX-License-Identifier: AGPL-3.0-only

import {
	keepStoredHints,
	moveStoredHints,
	readStoredHints,
	storeHints,
	type HintMap
} from './hint-storage.ts';
import { describeTemplateHint } from './registry.ts';

export type HintLookup = (id: string) => string | undefined;

type StorageAccess = () => Storage;

const LOCAL_STORAGE: StorageAccess = () => localStorage;

function useStorage(storage: StorageAccess, run: (storage: Storage) => void) {
	try {
		run(storage());
	} catch (error) {
		console.warn('Template hints cannot be stored in this browser.', error);
	}
}

export interface TemplateHintsOptions {
	draftId: string | undefined;
	created?: HintMap;
	storage?: StorageAccess;
}

export class TemplateHints {
	readonly hints: HintMap;
	readonly #storage: StorageAccess;
	#draftId: string | undefined;

	constructor({ draftId, created, storage = LOCAL_STORAGE }: TemplateHintsOptions) {
		this.#storage = storage;
		this.#draftId = draftId;
		let hints: HintMap = created ?? new Map();
		if (draftId !== undefined) {
			useStorage(storage, (stored) => {
				if (created) storeHints(stored, draftId, created);
				else hints = readStoredHints(stored, draftId);
			});
		}
		this.hints = hints;
	}

	readonly describe: HintLookup = (id) => {
		const hint = this.hints.get(id);
		return hint === undefined ? undefined : describeTemplateHint(hint);
	};

	bind(draftId: string) {
		const previous = this.#draftId;
		this.#draftId = draftId;
		if (previous === draftId || this.hints.size === 0) return;
		useStorage(this.#storage, (stored) =>
			moveStoredHints(stored, previous ?? draftId, draftId, this.hints)
		);
	}
}

export function keepTemplateHints(
	draftIds: Iterable<string>,
	storage: StorageAccess = LOCAL_STORAGE
) {
	useStorage(storage, (stored) => keepStoredHints(stored, new Set(draftIds)));
}
