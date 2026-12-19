---
name: ReleaseLockVolume
kind: native
category: VOLUME
status: stable
confidence: verified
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

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseLockVolume(0, 0)
```
