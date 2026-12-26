---
name: InitializePedBlackboardScriptFloat
kind: native
category: PED
status: stable
confidence: verified
---

# InitializePedBlackboardScriptFloat

Registers or refreshes a ped blackboard key and initializes its float value to zero.

```lua
InitializePedBlackboardScriptFloat(ped: Ped, key: Hash, entrySettingArg: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `key` (Hash): Hash of the ped's blackboard key.
- `entrySettingArg` (integer): Integer stored beside the registration time. Its unit and effect are unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
InitializePedBlackboardScriptFloat(PlayerPedId(), key, 0)
```
