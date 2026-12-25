---
name: SetPedScriptTaskEnabled
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedScriptTaskEnabled

Toggles an activation setting for a ped task selected by code.

```lua
SetPedScriptTaskEnabled(ped: Ped, entryCode: uint32, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped to use.
- `entryCode` (uint32): Code recognized by the ped component.
- `enabled` (boolean): True to enable the setting, false to disable it.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryCode: code recognized by the ped component
SetPedScriptTaskEnabled(PlayerPedId(), entryCode, true)
```
