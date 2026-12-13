---
name: RequestPedEmotionalPreset
kind: native
category: PED
status: experimental
confidence: strong
---

# RequestPedEmotionalPreset

Requests an emotional preset for the ped.

```lua
RequestPedEmotionalPreset(ped: Ped, presetHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `presetHash` (Hash): Identifier of the preset appropriate to this action.

## Returns

No return value.

## Notes

Client only.

See also: RemovePedEmotionalPreset, HasPedEmotionalPresetLoaded
