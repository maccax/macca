---
name: DoesGuardZoneExist
kind: native
category: PED
status: experimental
confidence: strong
---

# DoesGuardZoneExist

Checks whether a guard zone is registered.

```lua
DoesGuardZoneExist(guardZoneHash: Hash): boolean
```

## Parameters

- `guardZoneHash` (Hash): Hash of an existing guard zone.

## Returns

Checks whether a guard zone is registered.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesGuardZoneExist(guardZoneHash)
```
