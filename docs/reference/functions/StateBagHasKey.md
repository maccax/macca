---
name: StateBagHasKey
kind: function
category: DATA
status: stable
confidence: verified
---

# StateBagHasKey

Tells whether a state has a key.

```lua
StateBagHasKey(stateName: string, key: string): boolean
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.
- `key` (string): The key.

## Returns

true when the state has this key.

## Notes

Client and server.

## Example

```lua
if StateBagHasKey('player:3', 'job') then print('they work') end
```

See also: GetStateBagKeys
