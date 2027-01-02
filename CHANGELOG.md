# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Changelog entries are grouped by type, with the following types:

- `Added` for new features.
- `Changed` for changes in existing functionality.
- `Deprecated` for soon-to-be removed features.
- `Removed` for now removed features.
- `Fixed` for any bug fixes.
- `Security` in case of vulnerabilities.

<!-- next-header -->

## [Unreleased] - ReleaseDate

## [0.6.32] - 2027-01-02

### Changed

- Updated model capabilities from models.dev: 19 new models and 4 capability updates across 11 providers.

## [0.6.31] - 2026-12-31

### Changed

- Updated model capabilities from models.dev: 64 new models and 12 capability updates across 13 providers.

## [0.6.30] - 2026-12-28

### Changed

- Updated model capabilities from models.dev: 45 new models and 5 capability updates across 13 providers.

## [0.6.29] - 2026-12-25

### Changed

- Updated model capabilities from models.dev: 86 new models and 10 capability updates across 24 providers.

## [0.6.28] - 2026-12-21

### Changed

- Updated model capabilities from models.dev: 18 new models and 26 capability updates across 11 providers.

## [0.6.27] - 2026-12-19

### Changed

- Updated model capabilities from models.dev: 43 new models and 1 capability updates across 14 providers.

## [0.6.26] - 2026-12-18

### Changed

- Updated model capabilities from models.dev: 117 new models and 7 capability updates across 24 providers.

## [0.6.25] - 2026-12-15

### Changed

- Updated model capabilities from models.dev: 14 new models and 3 capability updates across 9 providers.

## [0.6.24] - 2026-12-13

### Changed

- Updated model capabilities from models.dev: 18 new models and 1 capability updates across 11 providers.

## [0.6.23] - 2026-12-10

### Changed

- Updated model capabilities from models.dev: 85 new models and 9 capability updates across 15 providers.

## [0.6.22] - 2026-12-06

### Changed

- Updated model capabilities from models.dev: 13 new models and 0 capability updates across 5 providers.

## [0.6.21] - 2026-12-05

### Changed

- Updated model capabilities from models.dev: 29 new models and 0 capability updates across 13 providers.

## [0.6.20] - 2026-12-04

### Changed

- Updated model capabilities from models.dev: 20 new models and 5 capability updates across 9 providers.

## [0.6.19] - 2026-12-03

### Changed

- Updated model capabilities from models.dev: 15 new models and 15 capability updates across 12 providers.

## [0.6.18] - 2026-12-02

### Changed

- Updated model capabilities from models.dev: 48 new models and 12 capability updates across 14 providers.

## [0.6.17] - 2026-11-29

### Changed

- Updated model capabilities from models.dev: 28 new models and 3 capability updates across 6 providers.

## [0.6.16] - 2026-11-28

### Changed

- Updated model capabilities from models.dev: 33 new models and 2 capability updates across 4 providers.

## [0.6.15] - 2026-11-27

### Changed

- Updated model capabilities from models.dev: 30 new models and 3 capability updates across 10 providers.

## [0.6.14] - 2026-11-25

### Changed

- Updated model capabilities from models.dev: 53 new models and 18 capability updates across 11 providers.

## [0.6.13] - 2026-11-24

### Changed

- Updated model capabilities from models.dev: 43 new models and 14 capability updates across 13 providers.

## [0.6.12] - 2026-11-23

### Changed

- Updated model capabilities from models.dev: 14 new models and 11 capability updates across 11 providers.

## [0.6.11] - 2026-11-21

### Changed

- Updated model capabilities from models.dev: 17 new models and 0 capability updates across 5 providers.

## [0.6.10] - 2026-11-19

### Changed

- Updated model capabilities from models.dev: 64 new models and 8 capability updates across 16 providers.

## [0.6.9] - 2026-11-17

### Changed

- Updated model capabilities from models.dev: 30 new models and 10 capability updates across 8 providers.

## [0.6.8] - 2026-11-15

### Changed

- Updated model capabilities from models.dev: 30 new models and 1 capability updates across 12 providers.

## [0.6.7] - 2026-11-13

### Changed

- Updated model capabilities from models.dev: 12 new models and 13 capability updates across 8 providers.

## [0.6.6] - 2026-11-12

### Changed

- Updated model capabilities from models.dev: 4 new models and 0 capability updates across 3 providers.

## [0.6.5] - 2026-11-11

### Changed

- Updated model capabilities from models.dev: 16 new models and 0 capability updates across 7 providers.

## [0.6.4] - 2026-11-10

### Changed

- Updated model capabilities from models.dev: 19 new models and 2 capability updates across 7 providers.

## [0.6.3] - 2026-11-09

### Changed

- Updated model capabilities from models.dev: 6 new models and 0 capability updates across 2 providers.

## [0.6.2] - 2026-11-08

### Changed

- Updated model capabilities from models.dev: 6 new models and 0 capability updates across 4 providers.

## [0.6.1] - 2026-11-07

### Changed

- Updated model capabilities from models.dev: 2777 new models and 285 capability updates across 60 providers.

## [0.6.0] - 2026-11-07

### Added

- Added support for SubAgents
- Added support for custom HTTP headers in `LanguageModelRequest`, allowing request header injection and overriding provider default headers. by [@gaki2](https://github.com/gaki2)
- Added support for custom HTTP headers in `EmbeddingModelRequest`, allowing request header injection and overriding provider default headers.
- Add grok-4-20-beta as a model in xAI provider.
- Added support for custom HTTP request body for `LanguageModelRequest` and all providers, allowing request body injection and overriding provider default body. by [@gaki2](https://github.com/gaki2)
- Added support for custom HTTP request body for `EmbeddingModelRequest`, and for all providers, allowing request body injection and overriding provider default body.
- Added Provider level HTTP headers to `LanguageModelRequest` and `EmbeddingModelRequest`. allowing request header injection on provider intialization.
- Added async tool executor support through `ToolExecute::from_async(...)`.
- Added support for `#[tool] pub async fn ...` tool bodies.
- Added `ToolContext` for tools, enabling runtime-aware execution and access to `LanguageModelOptions`.
- Added optional tool stream sender support in `ToolContext`, allowing tools to emit `LanguageModelStreamChunkType` from the tool body.
- Added new `LanguageModelStreamChunkType` chunk types: `ReasoningStart`, `ReasoningDelta`, `ReasoningEnd`, `ToolCallStart`, `ToolCallDelta`, `ToolCallAvailable`, and `ToolCallEnd`
- Added ToolCall progress stream support for vercel-ai-sdk-ui integration.

### Changed

- `aisdk-macros` 0.4.0: `#[tool]` now generates code for the async, context-aware `ToolExecute` API (`ToolExecute::from_sync` / `ToolExecute::from_async`). `aisdk` now requires `aisdk-macros` 0.4; `aisdk-macros` 0.3 does not work with it.
- `ToolExecute` now uses a trait-based executor abstraction internally, allowing both synchronous and asynchronous tool executors behind the same `Tool` API.
- `ToolExecute::call(...)` is now async and must be awaited. This is a breaking change for direct callers of the tool executor API.
- `ToolList::execute(...)` and `ToolExecute::call(...)` is now async, takes `ToolContext` as the first parameter as the first parameter for runtime-aware execution.
- Removed `ToolExecute::new(...)` in favor of the explicit `from_sync(...)` and `from_async(...)` constructors.
- `Start` and `End` language model stream chunk types are now `TextStart` and `TextEnd`.

## [0.5.2] - 2026-02-25

### Fixed

- Fixed `DynamicModel` builder bug where `.model_name(...)` was overwritten on `.build()`, causing empty model IDs.

### Added

- Added optional jitter feature flag for backoff jitter (pulls in fastrand)
- Added separate shared connection pools
- Added retry logic for transport-level errors (timeout, connection refused)

### Changed

- Switched TLS backend from native-tls to rustls (removes OpenSSL dependency)
- Reduced default max_retries from 5 to 3, initial_wait from 1s to 500ms and reduced default max_wait from 30s to 20s

## [0.5.1] - 2026-02-16

## [0.5.0] - 2026-02-16

### Added

- Added `EmbeddingModel` trait and `EmbeddingModelRequest` for embedding support across providers
- Added embedding support to `OpenAI` provider
- Added embedding support to `Google` provider
- Added embedding support to `OpenRouter` provider (delegates to OpenAI)
- Added embedding support to `TogetherAI` provider (delegates to OpenAI)
- Added embedding support to `Vercel` provider (delegates to OpenAI)
- Added `openai_compatible` provider.
- Added 68 new OpenAI-compatible providers:
  - 302ai, abacus, aihubmix, alibaba, alibaba-cn, amazon_bedrock, bailing, baseten, berget, chutes
  - cloudflare-ai-gateway, cloudflare-workers-ai, cortecs, deepseek, fastrouter, fireworks-ai, firmware, friendli, github-copilot, github-models
  - groq, helicone, huggingface, iflowcn, inception, inference, io-net, jiekou, kuae-cloud-coding-plan, llama, lmstudio
  - lucidquery, mistral, moark, modelscope, moonshotai, moonshotai-cn, morph, nano-gpt, nebius, nova
  - novita-ai, nvidia, ollama-cloud, opencode, openrouter, ovhcloud, poe, requesty, scaleway, siliconflow
  - siliconflow-cn, stackit, stepfun, submodel, synthetic, togetherai, upstage, vercel, vultr, wandb
  - xai, xiaomi, zai, zai-coding-plan, zenmux, zhipuai, zhipuai-coding-plan

## [0.4.0] - 2026-01-24

### Added

- Added `DynamicModel`, `model_name()` methods to set model name dynamically
- Added `Vercel AI Gateway` provider
- Added `OpenRouter` provider
- Added `DeepSeek` provider
- Added `Amazon Bedrock` provider
- Added `TogetherAI` provider
- Added `XAI` provider

### Changed

- Changed Groq provider to use OpenAI's ChatCompletions API

## [0.3.0] - 2025-12-29

### Added

- Added `Messages` type alias for `Vec<Message>`.
- Added seamless integration to work with vercel's ai-sdk-ui.
- Added seamless integration to work with axum + vercel's ai-sdk ui.
- Added Google provider
- Added `Extensions` struct for attaching provider-specific metadata to core SDK structures
- Async accessor methods to `StreamTextResponse` for thread-safe data retrieval (`messages()`, `steps()`, `usage()`, etc.)
- Added `builder()` method for `Tool` for easier construction
- `tool` macro is now re-exported from the main `aisdk` crate for easier access
- Automatic retry logic with exponential backoff for rate limit errors (429)

### Changed

- Model capabilities are now enforced at compile time via marker traits, preventing invalid feature usage (e.g., tool calls on unsupported models).
- Updated tool macro to require a return type of `Tool`
- User does not need to import `aisdk::core::tools::ToolExecute` anymore to work with the tool macro
- `LanguageModel` trait now requires `Clone + 'static` bounds (all providers must implement `Clone`)
- Streaming implementation now uses `tokio::sync::mpsc` instead of `std::sync::mpsc`
- Import path for `tool` macro has changed from `use aisdk_macros::tool` to `use aisdk::macros::tool`
- `Error::ApiError` now uses a struct with `status_code: Option<StatusCode>` and `details: String` fields
- `LanguageModelResponseContentType::Reasoning` now includes an `extensions` field for provider-specific metadata

### Removed

- Removed the tool macro re-export from `src/core/mod.rs`. User should use `aisdk_macros::tool` directly
- Removed async-openai dependency
- `Clone` implementation from `LanguageModelRequest<M>`
- `Deref` implementation from `StreamTextResponse` (direct field access no longer works)

### Fixed

- `aisdk-macros` `#[tool]` function unused variable warning even though it is used
- Anthropic provider API endpoint path corrected from `/messages` to `/v1/messages`
- Anthropic provider serialization/deserialization issues with tool calls
- Stream reliability issues that caused premature termination

## [0.2.1] - 2025-12-02

### Added

- OpenAI provider add verbosity option to default value

## [0.2.0] - 2025-12-02

### Added

- Tooll Call Support
- Hooks (StopWhen, OnStepStart, OnStepFinish) for Language Model Requests
- Reasoning message and configuration options
- Anthropic provider
- Groq provider

### Changed

- Changed standalone (generate_text,stream_text) functions to methods on LanguageModelRequest struct
- Rebranded to aisdk

<!-- next-url -->
[Unreleased]: https://github.com/lazy-hq/aisdk/compare/v0.6.32...HEAD
[0.6.32]: https://github.com/lazy-hq/aisdk/compare/v0.6.31...v0.6.32
[0.6.31]: https://github.com/lazy-hq/aisdk/compare/v0.6.30...v0.6.31
[0.6.30]: https://github.com/lazy-hq/aisdk/compare/v0.6.29...v0.6.30
[0.6.29]: https://github.com/lazy-hq/aisdk/compare/v0.6.28...v0.6.29
[0.6.28]: https://github.com/lazy-hq/aisdk/compare/v0.6.27...v0.6.28
[0.6.27]: https://github.com/lazy-hq/aisdk/compare/v0.6.26...v0.6.27
[0.6.26]: https://github.com/lazy-hq/aisdk/compare/v0.6.25...v0.6.26
[0.6.25]: https://github.com/lazy-hq/aisdk/compare/v0.6.24...v0.6.25
[0.6.24]: https://github.com/lazy-hq/aisdk/compare/v0.6.23...v0.6.24
[0.6.23]: https://github.com/lazy-hq/aisdk/compare/v0.6.22...v0.6.23
[0.6.22]: https://github.com/lazy-hq/aisdk/compare/v0.6.21...v0.6.22
[0.6.21]: https://github.com/lazy-hq/aisdk/compare/v0.6.20...v0.6.21
[0.6.20]: https://github.com/lazy-hq/aisdk/compare/v0.6.19...v0.6.20
[0.6.19]: https://github.com/lazy-hq/aisdk/compare/v0.6.18...v0.6.19
[0.6.18]: https://github.com/lazy-hq/aisdk/compare/v0.6.17...v0.6.18
[0.6.17]: https://github.com/lazy-hq/aisdk/compare/v0.6.16...v0.6.17
[0.6.16]: https://github.com/lazy-hq/aisdk/compare/v0.6.15...v0.6.16
[0.6.15]: https://github.com/lazy-hq/aisdk/compare/v0.6.14...v0.6.15
[0.6.14]: https://github.com/lazy-hq/aisdk/compare/v0.6.13...v0.6.14
[0.6.13]: https://github.com/lazy-hq/aisdk/compare/v0.6.12...v0.6.13
[0.6.12]: https://github.com/lazy-hq/aisdk/compare/v0.6.11...v0.6.12
[0.6.11]: https://github.com/lazy-hq/aisdk/compare/v0.6.10...v0.6.11
[0.6.10]: https://github.com/lazy-hq/aisdk/compare/v0.6.9...v0.6.10
[0.6.9]: https://github.com/lazy-hq/aisdk/compare/v0.6.8...v0.6.9
[0.6.8]: https://github.com/lazy-hq/aisdk/compare/v0.6.7...v0.6.8
[0.6.7]: https://github.com/lazy-hq/aisdk/compare/v0.6.6...v0.6.7
[0.6.6]: https://github.com/lazy-hq/aisdk/compare/v0.6.5...v0.6.6
[0.6.5]: https://github.com/lazy-hq/aisdk/compare/v0.6.4...v0.6.5
[0.6.4]: https://github.com/lazy-hq/aisdk/compare/v0.6.3...v0.6.4
[0.6.3]: https://github.com/lazy-hq/aisdk/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/lazy-hq/aisdk/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/lazy-hq/aisdk/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/lazy-hq/aisdk/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/lazy-hq/aisdk/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/lazy-hq/aisdk/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/lazy-hq/aisdk/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/lazy-hq/aisdk/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/lazy-hq/aisdk/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/lazy-hq/aisdk/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/lazy-hq/aisdk/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/lazy-hq/aisdk/releases/tag/v0.1.0
