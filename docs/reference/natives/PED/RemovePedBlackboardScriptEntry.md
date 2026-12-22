---
name: RemovePedBlackboardScriptEntry
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedBlackboardScriptEntry

Removes a script key from the ped's blackboard and its tracking list.

```lua
RemovePedBlackboardScriptEntry(ped: Ped, key: Hash): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `key` (Hash): Hash of the ped's blackboard key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedBlackboardScriptEntry(PlayerPedId(), key)
```
