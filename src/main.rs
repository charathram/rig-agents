use rig_core::providers::azure;
use rig_core::client::{CompletionClient};
use rig_core::completion::Prompt;
use rig_core::tool_macro;
use rig_core::tool::ToolError;

/// Lists the entries in `dir`, returning their file names (like `ls`).
#[tool_macro(description = "Lists the entries in a directory.")]
async fn list_files(dir: String) -> Result<Vec<String>, ToolError> {
    let mut entries = tokio::fs::read_dir(dir)
        .await
        .map_err(|e| ToolError::ToolCallError(Box::new(e)))?;
    let mut files = Vec::new();

    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|e| ToolError::ToolCallError(Box::new(e)))?
    {
        files.push(entry.file_name().to_string_lossy().into_owned());
    }

    Ok(files)
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv().ok();

    let api_key = std::env::var("AZURE_API_KEY")?;
    let azure_endpoint = std::env::var("AZURE_ENDPOINT")?;
    let model = std::env::var("AZURE_MODEL")?;

    let client = azure::Client::builder()
    .api_key(&api_key)
    .azure_endpoint(azure_endpoint)
    .build()?;

    let os_agent = client.agent(&model).preamble("You are a helpful utility that uses the given tools to perform operating system tasks.").tool(ListFiles).build();

    let prompt = "List the files in the current directory and return them as a JSON array of strings.";

    println!("Prompt: {}", prompt);

    let response  = os_agent.prompt(prompt).await?;
    println!("Response: {}", response);

    Ok(())
}
