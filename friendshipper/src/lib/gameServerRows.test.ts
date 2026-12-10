import { describe, expect, it } from 'vitest';
import {
	agonesServerText,
	allocationModeText,
	serverTarget,
	terminateAgonesText
} from '$lib/gameServerRows';
import type { AgonesServerInfo, GameServerResult } from '$lib/types';

const server = (agones?: AgonesServerInfo): GameServerResult => ({
	name: 's',
	displayName: 's',
	ip: 'game.example.com',
	port: 7001,
	netimguiPort: 7002,
	version: '0123456789abcdef0123456789abcdef01234567',
	creationTimestamp: '2026-01-01T00:00:00Z',
	ready: true,
	agones
});

describe('agonesServerText', () => {
	it('names the mode, state, shard and map of a Fleet server', () => {
		expect(
			agonesServerText({ state: 'Ready', allocationMode: 'fleet', shard: 'test', map: 'Arena' })
		).toBe('Fleet · Ready · test · Arena');
	});

	it('skips what an on-demand server lacks', () => {
		expect(agonesServerText({ state: 'Allocated', allocationMode: 'onDemand', shard: null })).toBe(
			'On-demand · Allocated'
		);
	});

	it('says Unknown for a server with no state yet', () => {
		expect(agonesServerText({ state: '', allocationMode: 'onDemand' })).toBe('On-demand · Unknown');
	});
});

describe('allocationModeText', () => {
	it('names both modes', () => {
		expect(allocationModeText({ state: 'Ready', allocationMode: 'fleet' })).toBe('Fleet');
		expect(allocationModeText({ state: 'Ready', allocationMode: 'onDemand' })).toBe('On-demand');
	});
});

describe('serverTarget', () => {
	it("leaves Friendshipper's own servers on their existing paths", () => {
		expect(serverTarget(server(), 'c')).toBeUndefined();
	});

	it('sends an Agones server to the cluster it was listed from', () => {
		const agones = server({ state: 'Ready', allocationMode: 'fleet' });
		expect(serverTarget(agones, 'c')).toEqual({ agones: true, cluster: 'c' });
		expect(serverTarget(agones)).toEqual({ agones: true });
	});
});

describe('terminateAgonesText', () => {
	it('warns that terminating an Allocated server ends its game', () => {
		expect(terminateAgonesText('s', { state: 'Allocated', allocationMode: 'fleet' })).toContain(
			'ends that game for its players'
		);
	});

	it('says a Ready Fleet server is replaced', () => {
		expect(terminateAgonesText('s', { state: 'Ready', allocationMode: 'fleet' })).toContain(
			'its Fleet starts a new one in its place'
		);
	});

	it('says a Ready on-demand server has no match yet', () => {
		expect(terminateAgonesText('s', { state: 'Ready', allocationMode: 'onDemand' })).toBe(
			"Terminate s? It's Ready with no match on it yet."
		);
	});

	it('names any other state', () => {
		expect(terminateAgonesText('s', { state: 'Scheduled', allocationMode: 'fleet' })).toBe(
			"Terminate s? It's Scheduled."
		);
	});
});
