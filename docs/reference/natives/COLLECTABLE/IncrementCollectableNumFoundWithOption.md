---
name: IncrementCollectableNumFoundWithOption
kind: native
category: COLLECTABLE
status: experimental
confidence: strong
---

# IncrementCollectableNumFoundWithOption

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- collectable: collectable item key
-- amount: amount to add, one observed
IncrementCollectableNumFoundWithOption(collectable, amount, true)
```
