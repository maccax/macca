---
name: IsPedModel
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedModel

Checks whether the ped uses the supplied model identifier.

```lua
IsPedModel(ped: Ped, modelId: Model): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

true if the ped uses the supplied model identifier, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedModel(PlayerPedId(), 0))
```

See also: DoesEntityExist, IsEntityAPed
