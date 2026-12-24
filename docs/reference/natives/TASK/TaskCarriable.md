---
name: TaskCarriable
kind: native
category: TASK
status: stable
confidence: strong
---

# TaskCarriable

Assigns an action involving a carriable entity.

```lua
TaskCarriable(carriable: Entity, carryConfig: Hash, carrier: Entity, slot: integer, flags: uint32): void
```

## Parameters

- `carriable` (Entity): Entity to carry or release.
- `carryConfig` (Hash): Key for the carrying configuration.
- `carrier` (Entity): Ped carrying the entity.
- `slot` (integer): Requested carry slot.
- `flags` (uint32): Carry options. Individual bits are only partly understood.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function carry(ped, object, config)
    TaskCarriable(object, config, ped, 0, 0)
end
```
