use anthropic_sdk::types::beta::file::{
    BetaFile, BetaFilePurpose, BetaFileStatus, BetaFileUploadRequest,
};
use anthropic_sdk::types::beta::{
    BetaSkill, BetaSkillDeleted, BetaSkillListResponse, BetaSkillVersion, BetaSkillVersionDeleted,
    BetaSkillVersionListResponse,
};
use serde_json::json;

#[test]
fn beta_file_deserializes_go_file_metadata_shape() {
    let file: BetaFile = serde_json::from_value(json!({
        "id": "file_123",
        "type": "file",
        "created_at": "2025-10-02T12:34:56Z",
        "filename": "demo.txt",
        "mime_type": "text/plain",
        "size_bytes": 12,
        "downloadable": true
    }))
    .expect("deserialize go file metadata");

    assert_eq!(file.id, "file_123");
    assert_eq!(file.object, "file");
    assert_eq!(file.created_at, "2025-10-02T12:34:56Z");
    assert_eq!(file.filename, "demo.txt");
    assert_eq!(file.mime_type, "text/plain");
    assert_eq!(file.size_bytes, 12);
    assert!(file.downloadable);
    assert!(file.purpose.is_none());
    assert!(file.status.is_none());
}

#[test]
fn beta_file_deserializes_legacy_alias_shape() {
    let file: BetaFile = serde_json::from_value(json!({
        "id": "file_legacy",
        "type": "file",
        "created_at": "2025-10-02T12:34:56Z",
        "filename": "legacy.txt",
        "media_type": "text/markdown",
        "bytes": 99,
        "purpose": "assistants",
        "status": "ready"
    }))
    .expect("deserialize legacy file metadata aliases");

    assert_eq!(file.mime_type, "text/markdown");
    assert_eq!(file.size_bytes, 99);
    assert_eq!(file.purpose, Some(BetaFilePurpose::Assistants));
    assert_eq!(file.status, Some(BetaFileStatus::Ready));
    assert!(!file.downloadable);
}

#[test]
fn beta_file_upload_request_serializes_go_primary_keys() {
    let request = BetaFileUploadRequest {
        file: vec![1, 2, 3],
        filename: Some("demo.txt".to_string()),
        purpose: Some(BetaFilePurpose::Assistants),
        data_base64: None,
        mime_type: Some("text/plain".to_string()),
    };

    let value = serde_json::to_value(&request).expect("serialize beta file upload request");

    assert_eq!(value["file"], json!([1, 2, 3]));
    assert_eq!(value["filename"], "demo.txt");
    assert_eq!(value["purpose"], "assistants");
    assert_eq!(value["mime_type"], "text/plain");
    assert!(value.get("media_type").is_none());
}

#[test]
fn beta_skill_deserializes_go_shape() {
    let skill: BetaSkill = serde_json::from_value(json!({
        "id": "skill_123",
        "created_at": "2025-10-02T12:34:56Z",
        "display_title": "Demo Skill",
        "latest_version": "1759178010641129",
        "source": "custom",
        "type": "skill",
        "updated_at": "2025-10-02T12:35:10Z"
    }))
    .expect("deserialize go skill shape");

    assert_eq!(skill.id, "skill_123");
    assert_eq!(skill.object, "skill");
    assert_eq!(skill.display_title, "Demo Skill");
    assert_eq!(skill.latest_version, "1759178010641129");
    assert_eq!(skill.source, "custom");
}

#[test]
fn beta_skill_delete_and_list_response_deserialize_go_shapes() {
    let deleted: BetaSkillDeleted = serde_json::from_value(json!({
        "id": "skill_123",
        "type": "skill_deleted"
    }))
    .expect("deserialize go skill delete shape");

    assert_eq!(deleted.id, "skill_123");
    assert_eq!(deleted.object, "skill_deleted");

    let list: BetaSkillListResponse<BetaSkill> = serde_json::from_value(json!({
        "data": [{
            "id": "skill_123",
            "created_at": "2025-10-02T12:34:56Z",
            "display_title": "Demo Skill",
            "latest_version": "1759178010641129",
            "source": "custom",
            "type": "skill",
            "updated_at": "2025-10-02T12:35:10Z"
        }],
        "has_more": true,
        "next_page": "next-skills-page"
    }))
    .expect("deserialize go skill list page shape");

    assert_eq!(list.data.len(), 1);
    assert_eq!(list.data[0].id, "skill_123");
    assert_eq!(list.has_more, Some(true));
    assert_eq!(list.next_page.as_deref(), Some("next-skills-page"));
}

#[test]
fn beta_skill_version_deserializes_go_shape() {
    let version: BetaSkillVersion = serde_json::from_value(json!({
        "id": "sv_123",
        "created_at": "2025-10-02T12:34:56Z",
        "description": "Demo description",
        "directory": "demo",
        "name": "Demo",
        "skill_id": "skill_123",
        "type": "skill_version",
        "version": "1759178010641129"
    }))
    .expect("deserialize go skill version shape");

    assert_eq!(version.id, "sv_123");
    assert_eq!(version.object, "skill_version");
    assert_eq!(version.skill_id, "skill_123");
    assert_eq!(version.version, "1759178010641129");
}

#[test]
fn beta_skill_version_delete_and_list_response_deserialize_go_shapes() {
    let deleted: BetaSkillVersionDeleted = serde_json::from_value(json!({
        "id": "1759178010641129",
        "type": "skill_version_deleted"
    }))
    .expect("deserialize go skill version delete shape");

    assert_eq!(deleted.id, "1759178010641129");
    assert_eq!(deleted.object, "skill_version_deleted");

    let list: BetaSkillVersionListResponse<BetaSkillVersion> = serde_json::from_value(json!({
        "data": [{
            "id": "sv_123",
            "created_at": "2025-10-02T12:34:56Z",
            "description": "Demo description",
            "directory": "demo",
            "name": "Demo",
            "skill_id": "skill_123",
            "type": "skill_version",
            "version": "1759178010641129"
        }],
        "has_more": false,
        "next_page": null
    }))
    .expect("deserialize go skill version list page shape");

    assert_eq!(list.data.len(), 1);
    assert_eq!(list.data[0].id, "sv_123");
    assert_eq!(list.has_more, Some(false));
    assert_eq!(list.next_page, None);
}
