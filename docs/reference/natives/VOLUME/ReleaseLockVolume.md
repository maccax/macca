---
name: ReleaseLockVolume
kind: native
category: VOLUME
status: experimental
confidence: probable
---

# ReleaseLockVolume

Releases a volume lock request with the specified release mode.

```lua
ReleaseLockVolume(lockRequest: integer, releaseMode: integer): void
```

## Parameters

- `lockRequest` (integer): Identifier returned for a request to lock a volume.
- `releaseMode` (integer): Release mode word. The meanings of the individual mode values remain unconfirmed. Observed examples include 0, 1.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
