import type { AgonesServerInfo, GameServerResult, ServerTarget } from '$lib/types';

/** How an Agones server was made, as the Servers table names it. */
export const allocationModeText = (info: AgonesServerInfo): string =>
	info.allocationMode === 'fleet' ? 'Fleet' : 'On-demand';

/** The Servers table's line for an Agones server: "Fleet · Ready · shard · map", skipping what's unknown. */
export const agonesServerText = (info: AgonesServerInfo): string =>
	[allocationModeText(info), info.state || 'Unknown', info.shard, info.map]
		.filter((part): part is string => !!part)
		.join(' · ');

/**
 * Which server a row's actions are for: an Agones server on the cluster it was listed from (`cluster`, empty
 * for the default one), or nothing for Friendshipper's own servers, which keep their existing paths.
 */
export const serverTarget = (server: GameServerResult, cluster = ''): ServerTarget | undefined =>
	server.agones ? { agones: true, ...(cluster ? { cluster } : {}) } : undefined;

/** The question Terminate asks about an Agones server, saying what deleting it does in its state. */
export const terminateAgonesText = (name: string, info: AgonesServerInfo): string => {
	switch (info.state) {
		case 'Allocated':
			return `Terminate ${name}? It's Allocated: a match is running on it, and terminating ends that game for its players.`;
		case 'Reserved':
			return `Terminate ${name}? It's Reserved for a match that may be about to start on it.`;
		case 'Ready':
			return info.allocationMode === 'fleet'
				? `Terminate ${name}? It's a Ready Fleet server with no match on it; its Fleet starts a new one in its place.`
				: `Terminate ${name}? It's Ready with no match on it yet.`;
		default:
			return `Terminate ${name}? It's ${info.state || 'in an unknown state'}.`;
	}
};
