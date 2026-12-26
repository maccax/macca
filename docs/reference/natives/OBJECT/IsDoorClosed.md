---
name: IsDoorClosed
kind: native
category: OBJECT
status: stable
confidence: strong
---

# IsDoorClosed

Tests whether the door's opening magnitude is below its closed threshold.

```lua
IsDoorClosed(doorId: int64): boolean
```

## Parameters

- `doorId` (int64): 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.

## Returns

True if the door's opening magnitude is below its closed threshold.

## Notes

Client only. The closed threshold is an absolute opening value below 0.005. A door that does not exist yields false. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsDoorClosed(0))
```
