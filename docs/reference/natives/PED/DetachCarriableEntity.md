---
name: DetachCarriableEntity
kind: native
category: PED
status: stable
confidence: verified
---

# DetachCarriableEntity

Detaches an entity that can be carried.

```lua
DetachCarriableEntity(entity: Entity, detachOption: boolean = false): void
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.
- `detachOption` (boolean): Additional detach switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DetachCarriableEntity(PlayerPedId())
```
