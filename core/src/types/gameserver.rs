use k8s_openapi::apimachinery::pkg::apis::meta::v1::Time;
use kube::core::DynamicObject;
use kube_derive::CustomResource;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(CustomResource, Deserialize, Serialize, Clone, Debug, JsonSchema)]
#[kube(
    group = "game.believer.dev",
    version = "v1alpha1",
    kind = "GameServer",
    namespaced
)]
#[kube(status = "GameServerStatus")]
#[serde(rename_all = "camelCase")]
pub struct GameServerSpec {
    pub display_name: Option<String>,
    pub version: String,
    pub map: Option<String>,

    pub include_readiness_probe: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub cmd_args: Option<Vec<String>>,
}

#[derive(Deserialize, Serialize, Clone, Debug, Default, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameServerStatus {
    pub ip: Option<String>,
    pub port: i32,
    pub netimgui_port: i32,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameServerResults {
    pub name: String,
    pub display_name: String,
    pub ip: Option<String>,
    pub port: i32,
    pub netimgui_port: i32,
    pub version: String,
    pub creation_timestamp: Time,
    pub ready: bool,
    /// Set for an Agones GameServer, which the backend allocates; absent for Friendshipper's own servers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agones: Option<AgonesServerInfo>,
}

/// What the Servers page shows about an Agones GameServer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgonesServerInfo {
    /// The Agones state, e.g. `Ready` or `Allocated`.
    pub state: String,
    pub allocation_mode: AllocationMode,
    pub shard: Option<String>,
    pub map: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AllocationMode {
    /// A warm server from one of a release's Fleets.
    Fleet,
    /// A server the backend made for one match.
    OnDemand,
}

/// The parts of an Agones GameServer's status the Servers page reads.
#[derive(Deserialize, Default, Debug)]
#[serde(rename_all = "camelCase")]
struct AgonesStatus {
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    ports: Vec<AgonesPort>,
}

#[derive(Deserialize, Debug)]
struct AgonesPort {
    name: String,
    port: i32,
}

/// The Agones port names a game server exposes.
const AGONES_GAME_PORT: &str = "default";
const AGONES_NETIMGUI_PORT: &str = "netimgui";

/// The game container in an Agones GameServer's pod, beside Agones' SDK sidecar. Logs and exec name it, since the
/// pod has two containers.
pub const AGONES_GAME_CONTAINER: &str = "game-server";

impl GameServerResults {
    /// Reads an `agones.dev/v1` GameServer. It has no address until it's scheduled, so `ip` is `None` until
    /// then. Returns `None` for an object without a name, a creation time or the build's version label.
    pub fn from_agones(object: &DynamicObject) -> Option<GameServerResults> {
        use fleet_api::game_server_labels as labels;

        let name = object.metadata.name.clone()?;
        let object_labels = object.metadata.labels.clone().unwrap_or_default();
        let version = object_labels.get(labels::VERSION)?.clone();
        let status: AgonesStatus = object
            .data
            .get("status")
            .and_then(|s| serde_json::from_value(s.clone()).ok())
            .unwrap_or_default();
        let port = |wanted: &str| {
            status
                .ports
                .iter()
                .find(|p| p.name == wanted)
                .map_or(0, |p| p.port)
        };
        let state = status.state.clone().unwrap_or_default();
        let allocation_mode = if object_labels
            .get(labels::ALLOCATION_MODE)
            .map(String::as_str)
            == Some(labels::ALLOCATION_MODE_FLEET)
        {
            AllocationMode::Fleet
        } else {
            AllocationMode::OnDemand
        };

        Some(GameServerResults {
            display_name: name.clone(),
            name,
            ip: status.address.clone().filter(|a| !a.is_empty()),
            port: port(AGONES_GAME_PORT),
            netimgui_port: port(AGONES_NETIMGUI_PORT),
            version,
            creation_timestamp: object.metadata.creation_timestamp.clone()?,
            ready: matches!(state.as_str(), "Ready" | "Allocated" | "Reserved"),
            agones: Some(AgonesServerInfo {
                state,
                allocation_mode,
                shard: object_labels.get(labels::SHARD_NAME).cloned(),
                map: object_labels.get(labels::MAP).cloned(),
            }),
        })
    }

    pub fn format_server_name(&self) -> String {
        if self.display_name.is_empty() {
            return self.name.clone();
        }
        format!("{} | {}", self.display_name, self.name)
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchRequest {
    pub commit: String,
    pub check_for_existing: bool,
    pub display_name: String,
    pub map: Option<String>,
    pub include_readiness_probe: bool,
    pub cmd_args: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    fn agones(labels: serde_json::Value, status: serde_json::Value) -> DynamicObject {
        serde_json::from_value(serde_json::json!({
            "apiVersion": "agones.dev/v1",
            "kind": "GameServer",
            "metadata": {
                "name": "test-01234567-arena-abcde-fghij",
                "namespace": "game-servers",
                "creationTimestamp": "2026-01-01T00:00:00Z",
                "labels": labels,
            },
            "spec": {},
            "status": status,
        }))
        .unwrap()
    }

    #[test]
    fn a_ready_fleet_server_reads_its_address_ports_and_labels() {
        let server = GameServerResults::from_agones(&agones(
            serde_json::json!({
                "believer.dev/version": SHA,
                "believer.dev/allocation-mode": "fleet",
                "believer.dev/shard-name": "test",
                "believer.dev/map": "Arena",
            }),
            serde_json::json!({
                "state": "Ready",
                "address": "game.example.com",
                "ports": [{"name": "default", "port": 7001}, {"name": "netimgui", "port": 7002}],
            }),
        ))
        .unwrap();

        assert_eq!(server.name, "test-01234567-arena-abcde-fghij");
        assert_eq!(server.ip.as_deref(), Some("game.example.com"));
        assert_eq!((server.port, server.netimgui_port), (7001, 7002));
        assert_eq!(server.version, SHA);
        assert!(server.ready);
        assert_eq!(
            server.agones,
            Some(AgonesServerInfo {
                state: "Ready".to_string(),
                allocation_mode: AllocationMode::Fleet,
                shard: Some("test".to_string()),
                map: Some("Arena".to_string()),
            })
        );
    }

    #[test]
    fn a_server_without_the_fleet_label_is_on_demand() {
        let server = GameServerResults::from_agones(&agones(
            serde_json::json!({"believer.dev/version": SHA}),
            serde_json::json!({"state": "Allocated", "address": "game.example.com", "ports": []}),
        ))
        .unwrap();

        let info = server.agones.unwrap();
        assert_eq!(info.allocation_mode, AllocationMode::OnDemand);
        assert_eq!(info.state, "Allocated");
        assert_eq!((info.shard, info.map), (None, None));
        assert_eq!((server.port, server.netimgui_port), (0, 0));
    }

    #[test]
    fn an_unscheduled_server_has_no_address_and_is_not_ready() {
        let server = GameServerResults::from_agones(&agones(
            serde_json::json!({"believer.dev/version": SHA}),
            serde_json::json!({"state": "Creating", "address": ""}),
        ))
        .unwrap();
        assert_eq!(server.ip, None);
        assert!(!server.ready);

        let no_status = GameServerResults::from_agones(&agones(
            serde_json::json!({"believer.dev/version": SHA}),
            serde_json::Value::Null,
        ))
        .unwrap();
        assert_eq!(no_status.ip, None);
    }

    #[test]
    fn a_server_without_a_version_label_is_skipped() {
        assert_eq!(
            GameServerResults::from_agones(&agones(serde_json::json!({}), serde_json::json!({}))),
            None
        );
    }

    #[test]
    fn friendshipper_servers_serialize_without_agones() {
        let json = serde_json::to_value(GameServerResults {
            name: "s".to_string(),
            display_name: "s".to_string(),
            ip: None,
            port: 0,
            netimgui_port: 0,
            version: SHA.to_string(),
            creation_timestamp: Time(k8s_openapi::jiff::Timestamp::UNIX_EPOCH),
            ready: false,
            agones: None,
        })
        .unwrap();
        assert!(json.get("agones").is_none());
    }
}
