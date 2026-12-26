---
name: AppendEntityDamageSources
kind: native
category: PED
status: experimental
confidence: strong
---

# AppendEntityDamageSources

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds identifiable sources of damage to the victim to a list. Skips duplicates and can filter older damage.

```lua
AppendEntityDamageSources(victim: Entity, damageSources: int64, maxAge: uint32): int64
```

## Parameters

- `victim` (Entity): Entity whose damage history is checked.
- `damageSources` (int64): Address of a managed entity list reference. A null reference requests a new list.
- `maxAge` (uint32): Inclusive age limit in game timer units, or zero for all retained history.

## Returns

Adds identifiable sources of damage to the victim to a list. Skips duplicates and can filter older damage.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendEntityDamageSources(victim, damageSources, maxAge)
```
