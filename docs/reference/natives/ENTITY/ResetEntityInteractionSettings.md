---
name: ResetEntityInteractionSettings
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ResetEntityInteractionSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets entity interaction settings if the component exists.

```lua
ResetEntityInteractionSettings(entity: Entity): void
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ResetEntityInteractionSettings(PlayerPedId())
```
