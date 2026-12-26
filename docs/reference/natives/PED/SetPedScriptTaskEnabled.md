---
name: SetPedScriptTaskEnabled
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedScriptTaskEnabled(PlayerPedId(), 0, true)
```
