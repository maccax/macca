---
name: GetPedBlackboardAlternateHash
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardAlternateHash

Reads a hash from an alternate blackboard channel, or zero for a missing ped.

```lua
GetPedBlackboardAlternateHash(ped: Ped, key: Hash): Hash
```

## Parameters

- `ped` (Ped): Current ped handle.
- `key` (Hash): Hash of the ped's blackboard key.

## Returns

The hash stored on the alternate memory channel, or 0 if the ped is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardAlternateHash(PlayerPedId(), key))
```
