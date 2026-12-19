---
name: IsVolumeLockRequestValid2
kind: native
category: VOLUME
status: stable
confidence: strong
---

# IsVolumeLockRequestValid2

Checks whether a volume lock request is still recognized.

```lua
IsVolumeLockRequestValid2(lockRequest: integer): boolean
```

## Parameters

- `lockRequest` (integer): Identifier returned for a request to lock a volume.

## Returns

True if a volume lock request is still recognized, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsVolumeLockRequestValid2(0))
```
