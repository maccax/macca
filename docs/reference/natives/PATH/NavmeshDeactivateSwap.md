---
name: NavmeshDeactivateSwap
kind: native
category: PATH
status: stable
confidence: verified
---

# NavmeshDeactivateSwap

Goes back to the ordinary walkable ground of a place.

```lua
NavmeshDeactivateSwap(swapId: int64): integer
```

## Parameters

- `swapId` (int64): The walkable ground to use: its name, such as 'minigame_survivor', or its 64-bit number as text ('0x...').

## Returns

The constant integer 1, including before the queued change has been applied.

## Notes

Client only. Takes the name given to NavmeshActivateSwap. Called in game without error on 19/12/2026.

## Example

```lua
NavmeshDeactivateSwap('minigame_survivor')
RemoveIpl('survivor_city')
```

See also: NavmeshActivateSwap
