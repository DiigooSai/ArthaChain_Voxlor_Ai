# SDK API Guarantees

## Version: 1.0.0

This document defines the stability guarantees for the Voxlor SDK.

## Semantic Versioning

The SDK follows [Semantic Versioning 2.0.0](https://semver.org/):

- **MAJOR**: Breaking changes to public API
- **MINOR**: New features, backward compatible
- **PATCH**: Bug fixes, backward compatible

## Stability Guarantees

### Stable (Will Not Break)

| Item | Guarantee |
|------|-----------|
| `VoxlorClient::new()` | Signature stable |
| `VoxlorClient::run()` | Signature stable |
| `VoxlorClient::replay()` | Signature stable |
| `VoxlorClient::inspect_memory()` | Signature stable |
| `SdkError` variants | May add, never remove |
| All struct fields | May add, never remove |

### Non-Exhaustive Types

All public structs and enums are marked `#[non_exhaustive]`:

```rust
#[non_exhaustive]
pub struct ClientConfig { ... }

#[non_exhaustive]
pub enum SdkError { ... }
```

**Impact**: You cannot construct these types with struct literals. Use provided constructors.

## Error Contracts

| Error | Cause | Resolution |
|-------|-------|------------|
| `ClientNotInitialized` | Using client before `new()` | Call `VoxlorClient::new()` first |
| `ModelLoadFailed` | Invalid model path/format | Check path, use SafeTensors |
| `SvdbUnavailable` | Storage inaccessible | Check permissions, path exists |
| `JobNotFound` | Invalid job_id | Verify via `get_trace()` |
| `ReplayMismatch` | Non-determinism detected | Audit required |
| `InferenceFailed` | Model execution error | Check input format |
| `InvalidConfig` | Bad configuration | Review config values |

## Deprecation Policy

1. Deprecated items marked with `#[deprecated]`
2. Minimum 2 minor versions before removal
3. Migration guide provided in release notes

## Thread Safety

- `VoxlorClient` is `Send + Sync`
- All async methods are safe for concurrent use
- SVDB operations are internally synchronized

## Resource Limits

| Resource | Limit |
|----------|-------|
| Max prompt size | 32KB |
| Max memory search results | 100 |
| Job trace retention | Unlimited |

## Breaking Change Examples

**Will NOT break (minor version):**
- Adding new field to `JobResult`
- Adding new variant to `SdkError`
- Adding new method to `VoxlorClient`

**WILL break (major version):**
- Removing a field from `Job`
- Changing return type of `run()`
- Removing an error variant
