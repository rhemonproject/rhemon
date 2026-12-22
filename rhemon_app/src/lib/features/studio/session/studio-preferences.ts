// SPDX-License-Identifier: AGPL-3.0-only

const SINGLE_KEY_SHORTCUTS_KEY = 'rhemon-studio-single-key-shortcuts';

export function readSingleKeyShortcuts(): boolean {
	try {
		return localStorage.getItem(SINGLE_KEY_SHORTCUTS_KEY) !== 'off';
	} catch {
		return true;
	}
}

export function storeSingleKeyShortcuts(enabled: boolean) {
	try {
		localStorage.setItem(SINGLE_KEY_SHORTCUTS_KEY, enabled ? 'on' : 'off');
	} catch (error) {
		console.warn('The Studio shortcut setting could not be stored.', error);
	}
}

const LAYER_VIEW_KEY = 'rhemon-studio-layer-view';

export type LayerView = 'reading' | 'stacking';

export function readLayerView(): LayerView {
	try {
		return localStorage.getItem(LAYER_VIEW_KEY) === 'stacking' ? 'stacking' : 'reading';
	} catch {
		return 'reading';
	}
}

export function storeLayerView(view: LayerView) {
	try {
		localStorage.setItem(LAYER_VIEW_KEY, view);
	} catch (error) {
		console.warn('The Studio layer view could not be stored.', error);
	}
}

const DENSITY_KEY = 'rhemon-studio-density';

export type StudioDensity = 'compact' | 'comfortable';

export function readDensity(): StudioDensity {
	try {
		return localStorage.getItem(DENSITY_KEY) === 'comfortable' ? 'comfortable' : 'compact';
	} catch {
		return 'compact';
	}
}

export function storeDensity(density: StudioDensity) {
	try {
		localStorage.setItem(DENSITY_KEY, density);
	} catch (error) {
		console.warn('The Studio density could not be stored.', error);
	}
}

const ALPHA_NOTICE_KEY = 'rhemon-studio-alpha-notice';

export function readAlphaNoticeDismissed(): boolean {
	try {
		return sessionStorage.getItem(ALPHA_NOTICE_KEY) === 'dismissed';
	} catch {
		return false;
	}
}

export function storeAlphaNoticeDismissed() {
	try {
		sessionStorage.setItem(ALPHA_NOTICE_KEY, 'dismissed');
	} catch (error) {
		console.warn('The Studio alpha notice could not be dismissed for this session.', error);
	}
}
