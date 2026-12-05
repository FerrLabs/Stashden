use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::blob::BlobHash;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "postgres", derive(sqlx::Type))]
#[cfg_attr(
    feature = "postgres",
    sqlx(type_name = "node_kind", rename_all = "lowercase")
)]
#[serde(rename_all = "lowercase")]
pub enum NodeKind {
    Directory,
    File,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "postgres", derive(sqlx::FromRow))]
pub struct Hit {
    #[cfg_attr(feature = "postgres", sqlx(flatten))]
    #[serde(flatten)]
    pub node: Node,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "postgres", derive(sqlx::FromRow))]
pub struct Node {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub kind: NodeKind,
    #[serde(skip)]
    pub blob_hash: Option<BlobHash>,
    pub size: i64,
    pub etag: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trashed {
    #[serde(flatten)]
    pub node: Node,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime<Utc>>,
}

impl Node {
    #[must_use]
    pub fn is_trashed(&self) -> bool {
        self.deleted_at.is_some()
    }
}

#[must_use]
pub fn etag_for_file(hash: BlobHash) -> String {
    format!("\"{}\"", &hash.to_hex()[..32])
}

#[must_use]
pub fn etag_for_directory() -> String {
    format!("\"{}\"", Uuid::now_v7().simple())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_etag_is_derived_from_content() {
        let hash = BlobHash::from(blake3::hash(b"same bytes"));
        assert_eq!(etag_for_file(hash), etag_for_file(hash));
    }

    #[test]
    fn file_etag_changes_with_content() {
        let a = etag_for_file(BlobHash::from(blake3::hash(b"before")));
        let b = etag_for_file(BlobHash::from(blake3::hash(b"after")));
        assert_ne!(a, b);
    }

    #[test]
    fn etags_are_quoted_per_rfc9110() {
        let etag = etag_for_file(BlobHash::from(blake3::hash(b"x")));
        assert!(etag.starts_with('"') && etag.ends_with('"'));
        assert!(!etag[1..etag.len() - 1].contains('"'));
    }

    #[test]
    fn directory_etags_are_unique_per_change() {
        assert_ne!(etag_for_directory(), etag_for_directory());
    }

    fn node(deleted_at: Option<DateTime<Utc>>) -> Node {
        Node {
            id: Uuid::from_u128(1),
            owner_id: Uuid::from_u128(2),
            parent_id: None,
            name: "a.txt".to_owned(),
            kind: NodeKind::File,
            blob_hash: Some(BlobHash::from(blake3::hash(b"secret internals"))),
            size: 3,
            etag: "\"e\"".to_owned(),
            created_at: DateTime::UNIX_EPOCH,
            updated_at: DateTime::UNIX_EPOCH,
            deleted_at,
        }
    }

    #[test]
    fn a_node_is_trashed_exactly_when_it_has_a_deletion_time() {
        assert!(!node(None).is_trashed());
        assert!(node(Some(DateTime::UNIX_EPOCH)).is_trashed());
    }

    #[test]
    fn a_file_etag_is_the_quoted_first_half_of_the_hash() {
        let hash = BlobHash::from(blake3::hash(b"x"));
        let etag = etag_for_file(hash);
        assert_eq!(etag, format!("\"{}\"", &hash.to_hex()[..32]));
        assert_eq!(etag.len(), 34);
    }

    #[test]
    fn the_blob_hash_never_reaches_the_wire() {
        let json = serde_json::to_value(node(None)).expect("serializes");
        assert!(json.get("blob_hash").is_none());
        assert!(json.get("deleted_at").is_none(), "a live node omits it");
        assert_eq!(json["kind"], "file");
    }

    #[test]
    fn a_node_from_the_wire_has_no_blob_hash_and_a_missing_deletion_time_means_live() {
        let json = serde_json::to_string(&node(None)).expect("serializes");
        let back: Node = serde_json::from_str(&json).expect("parses");
        assert_eq!(back.blob_hash, None);
        assert_eq!(back.deleted_at, None);
        assert_eq!(back.name, "a.txt");
    }

    #[test]
    fn a_trashed_entry_flattens_the_node_next_to_its_expiry() {
        let trashed = Trashed {
            node: node(Some(DateTime::UNIX_EPOCH)),
            expires_at: Some(DateTime::UNIX_EPOCH),
        };
        let json = serde_json::to_value(&trashed).expect("serializes");
        assert_eq!(json["name"], "a.txt");
        assert!(json.get("expires_at").is_some());

        let back: Trashed = serde_json::from_value(json).expect("parses");
        assert!(back.node.is_trashed());
        assert_eq!(back.expires_at, Some(DateTime::UNIX_EPOCH));
    }

    #[test]
    fn a_hit_flattens_the_node_next_to_its_path() {
        let json = serde_json::json!({
            "id": Uuid::from_u128(1),
            "owner_id": Uuid::from_u128(2),
            "parent_id": null,
            "name": "a.txt",
            "kind": "directory",
            "size": 0,
            "etag": "\"e\"",
            "created_at": DateTime::UNIX_EPOCH,
            "updated_at": DateTime::UNIX_EPOCH,
            "path": "docs/a.txt",
        });
        let hit: Hit = serde_json::from_value(json).expect("parses");
        assert_eq!(hit.path, "docs/a.txt");
        assert_eq!(hit.node.kind, NodeKind::Directory);
    }

    #[test]
    fn an_unknown_kind_is_rejected() {
        assert!(serde_json::from_str::<NodeKind>("\"symlink\"").is_err());
    }
}
