---
name: Unnamed_15067
kind: native
category: ITEMSET
status: experimental
confidence: guess
---

# Unnamed_15067

Runs a spatial query around a point and uses the remaining capacity of the target set to limit each batch to at most 32 entries.

```lua
Unnamed_15067(position: vector3, radius: number, itemSetId: integer): void
```

## Parameters

- `position` (vector3): Position supplied as three coordinates.
- `radius` (number): Search radius around the supplied point. The unit and accepted bounds are unresolved. Observed literals include 50f, 20f.
- `itemSetId` (integer): Identifier of the destination set whose remaining capacity limits the query.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15067` is a placeholder. An idea? Open an issue.
