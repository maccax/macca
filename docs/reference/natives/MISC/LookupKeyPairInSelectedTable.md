---
name: LookupKeyPairInSelectedTable
kind: native
category: MISC
status: stable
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

The key pair lookup result in table 1, 2 or 3, or 4294967295 for any other selector.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(LookupKeyPairInSelectedTable(0, 0, 0))
```
