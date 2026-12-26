---
name: GetPedBlackboardAlternateBool
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardAlternateBool

Reads a boolean from an alternate blackboard channel. A missing ped returns false.

```lua
GetPedBlackboardAlternateBool(ped: Ped, key: Hash): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `key` (Hash): Hash of the ped's blackboard key.

## Returns

True if the stored boolean on the alternate channel is true, false if the ped is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardAlternateBool(PlayerPedId(), key))
```
