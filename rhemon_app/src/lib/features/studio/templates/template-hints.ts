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
	accountId: string;
	draftId: string | undefined;
	created?: HintMap;
	storage?: StorageAccess;
}

export class TemplateHints {
	readonly hints: HintMap;
	readonly #storage: StorageAccess;
	readonly #accountId: string;
	#draftId: string | undefined;

	constructor({ accountId, draftId, created, storage = LOCAL_STORAGE }: TemplateHintsOptions) {
		this.#storage = storage;
		this.#accountId = accountId;
		this.#draftId = draftId;
		let hints: HintMap = created ?? new Map();
		if (draftId !== undefined) {
			useStorage(storage, (stored) => {
				const owner = { accountId, draftId };
				if (created) storeHints(stored, owner, created);
				else hints = readStoredHints(stored, owner);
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
		const owner = { accountId: this.#accountId, draftId: previous ?? draftId };
		useStorage(this.#storage, (stored) => moveStoredHints(stored, owner, draftId, this.hints));
	}
}

export function keepTemplateHints(
	accountId: string,
	draftIds: Iterable<string>,
	storage: StorageAccess = LOCAL_STORAGE
) {
	useStorage(storage, (stored) => keepStoredHints(stored, accountId, new Set(draftIds)));
}
