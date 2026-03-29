use anthropic_sdk::types::beta::file::{BetaFile, BetaFilePurpose, BetaFileUploadRequest};
use anthropic_sdk::Client;
use serde_json::Value;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !has_api_key() {
        print_api_key_guidance();
        return Ok(());
    }

    let client = Client::builder().build();
    let no_betas: [&str; 0] = [];

    let files: Value = client.beta.files.list(&no_betas).await?;
    let file_count = files
        .get("data")
        .and_then(Value::as_array)
        .map_or(0, std::vec::Vec::len);
    println!("beta.files.list returned {file_count} files");

    let run_upload = matches!(
        std::env::var("ANTHROPIC_RUN_FILE_UPLOAD").ok().as_deref(),
        Some("1")
    );
    if !run_upload {
        println!("Set ANTHROPIC_RUN_FILE_UPLOAD=1 to run upload/get_metadata/delete steps.");
        return Ok(());
    }

    let upload = BetaFileUploadRequest {
        file: b"name,score\nalice,42\n".to_vec(),
        filename: Some("scores.csv".to_string()),
        purpose: Some(BetaFilePurpose::Retrieval),
        data_base64: None,
        mime_type: Some("text/csv".to_string()),
    };

    let created: BetaFile = client.beta.files.upload(&upload, &no_betas).await?;
    println!("uploaded file id: {}", created.id);

    let metadata: BetaFile = client
        .beta
        .files
        .get_metadata(&created.id, &no_betas)
        .await?;
    println!("file status: {:?}", metadata.status);

    let delete_after_upload = matches!(
        std::env::var("ANTHROPIC_DELETE_UPLOADED_FILE")
            .ok()
            .as_deref(),
        Some("1")
    );
    if delete_after_upload {
        let _: Value = client.beta.files.delete(&created.id, &no_betas).await?;
        println!("deleted file {}", created.id);
    }

    Ok(())
}

fn has_api_key() -> bool {
    std::env::var("ANTHROPIC_API_KEY")
        .ok()
        .map(|v| !v.trim().is_empty())
        .unwrap_or(false)
}

fn print_api_key_guidance() {
    println!("Set ANTHROPIC_API_KEY to run this example.");
    println!("Example: export ANTHROPIC_API_KEY=your-key");
}
