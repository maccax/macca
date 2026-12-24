---
name: HasEntityDamageShareAboveThreshold
kind: native
category: PED
status: stable
confidence: strong
---

# HasEntityDamageShareAboveThreshold

Checks if a source exceeds a share of the damage taken. A zero threshold checks for its presence.

```lua
HasEntityDamageShareAboveThreshold(victim: Entity, source: Entity, maxAge: uint32, share: number): boolean
```

## Parameters

- `victim` (Entity): Entity whose damage history is checked.
- `source` (Entity): Entity to look up as the damage source.
- `maxAge` (uint32): Inclusive age limit in game timer units, or zero for all retained history.
- `share` (number): Fraction from 0 to 1 to exceed. Zero tests for any matching entry.

## Returns

Checks if a source exceeds a share of the damage taken. A zero threshold checks for its presence.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- did 'ped' cause more than half of the damage the player took?
local function mostlyBy(ped, maxAge)
    return HasEntityDamageShareAboveThreshold(PlayerPedId(), ped, maxAge, 0.5)
end
```
