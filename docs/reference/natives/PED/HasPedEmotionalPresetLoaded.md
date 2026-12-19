---
name: HasPedEmotionalPresetLoaded
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasPedEmotionalPresetLoaded(PlayerPedId(), presetHash))
```

See also: RequestPedEmotionalPreset, RemovePedEmotionalPreset
