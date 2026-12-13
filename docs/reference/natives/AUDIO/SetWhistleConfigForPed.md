---
name: SetWhistleConfigForPed
kind: native
category: AUDIO
status: experimental
confidence: probable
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

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
