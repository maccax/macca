---
name: LookupKeyPairInSelectedTable
kind: native
category: MISC
status: experimental
confidence: strong
---

# LookupKeyPairInSelectedTable

Looks up a key pair in table 1, 2 or 3. Any other selector returns 4294967295.

```lua
LookupKeyPairInSelectedTable(firstKey: uint32, secondKey: integer, selector: integer): uint32
```

## Parameters

- `firstKey` (uint32): First lookup key.
- `secondKey` (integer): Second lookup key.
- `selector` (integer): Table number from 1 to 3.

## Returns

Looks up a key pair in table 1, 2 or 3. Any other selector returns 4294967295.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstKey: first lookup key
-- secondKey: second lookup key
-- selector: table number from 1 to 3
print(LookupKeyPairInSelectedTable(firstKey, secondKey, selector))
```
