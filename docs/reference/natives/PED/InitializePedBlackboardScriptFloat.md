---
name: InitializePedBlackboardScriptFloat
kind: native
category: PED
status: experimental
confidence: verified
---

# InitializePedBlackboardScriptFloat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
InitializePedBlackboardScriptFloat(ped, key, entrySettingArg)
```
