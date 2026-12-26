---
name: IsEntityRadioActive
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityRadioActive

Checks activity of the entity's radio. The option changes the check performed.

```lua
IsEntityRadioActive(entity: Entity, alternate: boolean): boolean
```

## Parameters

- `entity` (Entity): Entity in the world.
- `alternate` (boolean): False applies the extra check, true reads the state directly on the usual path.

## Returns

True if the entity's radio is active according to the selected check.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityRadioActive(PlayerPedId(), true))
```
