---
name: DisableEntitymask
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# DisableEntitymask

Disables the entity-mask rendering effect.

```lua
DisableEntitymask(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisableEntitymask()
```

See also: RemoveEntityFromEntityMask, EnableEntitymask, AddEntityToEntityMask, AddEntityToEntityMaskWithIntensity
