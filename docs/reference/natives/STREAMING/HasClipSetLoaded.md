---
name: HasClipSetLoaded
kind: native
category: STREAMING
status: stable
confidence: strong
---

# HasClipSetLoaded

Tests whether a movement clip set is resident.

```lua
HasClipSetLoaded(clipHash: Hash): boolean
```

## Parameters

- `clipHash` (Hash): Name key of a movement clip set.

## Returns

True if a movement clip set is resident, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasClipSetLoaded(clipHash))
```

See also: RequestClipSet, RemoveClipSet
