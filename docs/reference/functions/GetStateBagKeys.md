---
name: GetStateBagKeys
kind: function
category: DATA
status: stable
confidence: verified
---

# GetStateBagKeys

Lists the keys of a state.

```lua
GetStateBagKeys(stateName: string): {string}
```

## Parameters

- `stateName` (string): The name of a state: 'player:3', 'entity:16777223' or 'global'.

## Returns

The keys, sorted.

## Notes

Client and server.

## Example

```lua
for _, key in ipairs(GetStateBagKeys('player:3')) do print(key) end
```

See also: GetStateBagValue, StateBagHasKey
