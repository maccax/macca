---
name: HasPedEmotionalPresetLoaded
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedEmotionalPresetLoaded

Checks whether the emotional preset is loaded for the ped.

```lua
HasPedEmotionalPresetLoaded(ped: Ped, presetHash: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `presetHash` (Hash): Identifier of the preset appropriate to this action.

## Returns

true if the emotional preset is loaded for the ped, otherwise false.

## Notes

Client only.

See also: RequestPedEmotionalPreset, RemovePedEmotionalPreset
