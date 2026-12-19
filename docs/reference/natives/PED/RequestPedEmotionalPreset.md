---
name: RequestPedEmotionalPreset
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestPedEmotionalPreset(PlayerPedId(), presetHash)
```

See also: RemovePedEmotionalPreset, HasPedEmotionalPresetLoaded
