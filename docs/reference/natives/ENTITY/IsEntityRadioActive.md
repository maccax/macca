---
name: IsEntityRadioActive
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityRadioActive

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks activity of the entity's radio. The option changes the check performed.

```lua
IsEntityRadioActive(entity: Entity, alternate: boolean): boolean
```

## Parameters

- `entity` (Entity): Entity in the world.
- `alternate` (boolean): False applies the extra check, true reads the state directly on the usual path.

## Returns

Checks activity of the entity's radio. The option changes the check performed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(IsEntityRadioActive(PlayerPedId(), true))
```
