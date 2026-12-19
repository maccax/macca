---
name: SetWhistleConfigForPed
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetWhistleConfigForPed

Sets a named whistle configuration value on a ped.

```lua
SetWhistleConfigForPed(ped: Ped, configHash: Hash, value: number): void
```

## Parameters

- `ped` (Ped): Ped whose speech, audio or path state is used. Supply a live ped handle.
- `configHash` (Hash): Name key of the whistle parameter to adjust.
- `value` (number): Floating-point whistle parameter. Its units depend on the configuration key.

## Returns

No direct return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetWhistleConfigForPed(PlayerPedId(), configHash, 1.0)
```
