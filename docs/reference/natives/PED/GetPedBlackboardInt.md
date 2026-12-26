---
name: GetPedBlackboardInt
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardInt

Reads an integer from the ped's blackboard, or zero for a missing ped.

```lua
GetPedBlackboardInt(ped: Ped, key: Hash): integer
```

## Parameters

- `ped` (Ped): Current ped handle.
- `key` (Hash): Hash of the ped's blackboard key.

## Returns

The integer stored in the ped's behavior memory, or 0 if the ped is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardInt(PlayerPedId(), key))
```
