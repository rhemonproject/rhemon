// SPDX-License-Identifier: AGPL-3.0-only

import { afterEach, expect, it } from 'vitest';
import '../../studio.css';
import { measureStage, NODE_ID_ATTRIBUTE } from '../measure.ts';
import { markHints } from './hint-marks.ts';

const HINT = 'Where and when did the person live? Which stations shaped them?';

function createStage(): HTMLElement {
	const stage = document.createElement('div');
	stage.style.cssText = 'position: relative; width: 120px';
	for (const id of ['hinted', 'plain', 'area']) {
		const frame = document.createElement('div');
		frame.setAttribute(NODE_ID_ATTRIBUTE, id);
		frame.append(document.createElement('div'));
		stage.append(frame);
	}
	document.body.append(stage);
	return stage;
}

afterEach(() => document.body.replaceChildren());

it('measures hinted blocks without their hints and keeps the hints shown', () => {
	const stage = createStage();
	markHints(stage, [
		{ nodeId: 'hinted', part: { kind: 'node' }, text: HINT },
		{ nodeId: 'area', part: { kind: 'area' }, text: HINT }
	]);
	const hinted = stage.querySelector<HTMLElement>(`[${NODE_ID_ATTRIBUTE}="hinted"]`)!;
	expect(hinted.offsetHeight).toBeGreaterThan(0);

	const { rects, height } = measureStage(stage, 1);

	expect(rects.get('hinted')?.height).toBe(rects.get('plain')?.height);
	expect(rects.get('area')?.height).toBe(rects.get('plain')?.height);
	expect(height).toBe(0);
	expect(stage.hasAttribute('data-studio-measuring')).toBe(false);
	expect(getComputedStyle(hinted.firstElementChild!, '::before').content).toBe(`"${HINT}"`);
	expect(hinted.offsetHeight).toBeGreaterThan(0);
});
