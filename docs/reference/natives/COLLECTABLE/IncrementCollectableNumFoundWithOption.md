---
name: IncrementCollectableNumFoundWithOption
kind: native
category: COLLECTABLE
status: stable
confidence: strong
---

# IncrementCollectableNumFoundWithOption

Adds to the number found with an extra option whose effect is unknown.

```lua
IncrementCollectableNumFoundWithOption(collectable: Hash, amount: integer, enabled: boolean): void
```

## Parameters

- `collectable` (Hash): Collectable item key.
- `amount` (integer): Amount to add, one observed.
- `enabled` (boolean): Extra switch, true in the short form.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
IncrementCollectableNumFoundWithOption(collectable, 0, true)
```
