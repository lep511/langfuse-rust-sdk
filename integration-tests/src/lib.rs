//! Empty library: this package only holds the integration tests and examples
//! of `langfuse-rust-sdk` that need rig or the AWS SDK (see `Cargo.toml`).

// The tests and examples use these crates, but they must be normal
// dependencies (the features forward to the SDK's own, and dev-dependencies
// cannot be optional): this keeps cargo's `unused_dependencies` lint quiet.
#[cfg(feature = "bedrock")]
use aws_config as _;
use langfuse_rust_sdk as _;
#[cfg(feature = "tracing-layer")]
use rig_agent as _;
