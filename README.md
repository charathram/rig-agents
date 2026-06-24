# rig-agents

A small example of building an LLM agent in Rust with [rig](https://crates.io/crates/rig-core), backed by Azure OpenAI.

The agent is given a `list_files` tool (a directory lister, like `ls`) and asked to list the files in the current directory and return them as a JSON array.

## Prerequisites

- Rust (edition 2024)
- An Azure OpenAI resource with a deployed model

## Setup

Copy the example file to `.env` and fill in your Azure OpenAI details:

```sh
cp .env.example .env
```

Then edit `.env`:

```env
AZURE_API_KEY=your-azure-api-key
AZURE_ENDPOINT=https://your-resource.openai.azure.com
AZURE_MODEL=your-deployment-name
```

The `.env` file is gitignored and is loaded at startup via [`dotenvy`](https://crates.io/crates/dotenvy).

## Run

```sh
cargo run
```

Expected output:

```text
Prompt: List the files in the current directory and return them as a JSON array of strings.
Response: ...
```

## How it works

- `list_files` is annotated with rig's `#[tool_macro]`, which turns the function into a `Tool` (the generated struct is `ListFiles`).
- `main` builds an Azure client from the environment variables, constructs an agent with the tool attached, and prompts it.
- The model decides to call `list_files`, rig executes it, and the result is folded back into the final response.
