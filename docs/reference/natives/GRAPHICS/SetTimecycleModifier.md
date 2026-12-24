---
name: SetTimecycleModifier
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTimecycleModifier

Puts a filter on the whole picture: colour, light, fog, sharpness. One at a time, a new one replaces the last.

```lua
SetTimecycleModifier(modifier: Hash): void
```

## Parameters

- `modifier` (Hash): The filter, by its name or its hash: the 4,326 of the game are in [screen-filters.md](../../screen-filters.md). For example 'EquipmentNightVision', 'Equipment_CCTVLens', 'ARCADE_SUR_1_LF' (mist) or 'ARCADE_SUR_H_1' (red, dying).

## Returns

No return value.

## Notes

Client only: only this player sees it. Seen in game on 22/12/2026. It stays until ClearTimecycleModifier: clear it when your resource stops.

## Example

```lua
SetTimecycleModifier('ARCADE_SUR_1_LF')
SetTimecycleModifierStrength(0.8)
Wait(5000)
ClearTimecycleModifier()
```

See also: SetTimecycleModifierStrength, SetTransitionTimecycleModifier, SetTransitionOutOfTimecycleModifier, ClearTimecycleModifier, AnimpostfxPlayTag
