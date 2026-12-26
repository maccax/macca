---
name: DoesGuardZoneExist
kind: native
category: PED
status: stable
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

True if the guard zone is registered.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesGuardZoneExist(guardZoneHash))
```
