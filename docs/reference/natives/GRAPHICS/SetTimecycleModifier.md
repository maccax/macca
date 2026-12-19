---
name: SetTimecycleModifier
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTimecycleModifier

Selects a timecycle modifier by code, clears the secondary selection and requests a graphics update.

```lua
SetTimecycleModifier(modifierCode: uint32): void
```

## Parameters

- `modifierCode` (uint32): Code used to look up the desired timecycle modifier.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTimecycleModifier(0)
```

See also: ClearTimecycleModifier, SetTimecycleModifierStrength
