import { invoke } from '@tauri-apps/api/core';
import type { GameServerResult, LaunchRequest, ServerTarget } from '$lib/types';

export const getServer = async (name: string): Promise<GameServerResult> =>
	invoke('get_server', { name });

// `agones` also lists the cluster's Agones GameServers; only the Servers page asks for them.
export const getServers = async (commit?: string, agones?: boolean): Promise<GameServerResult[]> =>
	invoke('get_servers', { commit, agones });

export const initAdditionalClusters = async (): Promise<string[]> =>
	invoke('init_additional_clusters');

export const getClusterServers = async (
	cluster?: string,
	commit?: string,
	agones?: boolean
): Promise<GameServerResult[]> => invoke('get_cluster_servers', { cluster, commit, agones });

export const launchServer = async (req: LaunchRequest): Promise<void> =>
	invoke('launch_server', { req });

export const terminateServer = async (name: string, target?: ServerTarget): Promise<void> =>
	invoke('terminate_server', { name, ...target });

export const downloadServerLogs = async (name: string, target?: ServerTarget): Promise<void> =>
	invoke('download_server_logs', { name, ...target });

export const openLogsFolder = async (): Promise<void> => invoke('open_logs_folder');

export const startLogTail = async (name: string, target?: ServerTarget): Promise<void> =>
	invoke('start_gameserver_log_tail', { name, ...target });

export const stopLogTail = async (): Promise<void> => invoke('stop_gameserver_log_tail');

export const copyProfileDataFromGameserver = async (
	name: string,
	target?: ServerTarget
): Promise<void> => invoke('copy_profile_data_from_gameserver', { name, ...target });

export const getServerArgsDisplayString = (args: string): string => {
	if (args === '') {
		return '';
	}
	return `(${args})`;
};
