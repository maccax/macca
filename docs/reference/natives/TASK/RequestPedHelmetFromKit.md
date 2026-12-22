---
name: RequestPedHelmetFromKit
kind: native
category: TASK
status: stable
confidence: verified
---

# RequestPedHelmetFromKit

Requests a helmet if the ped's transport and outfit allow it. True means the initial checks passed. Fitting may still fail.

```lua
RequestPedHelmetFromKit(ped: Ped, helmetOption: boolean, helmetKit: Hash, firstKitState: boolean): boolean
```

## Parameters

- `ped` (Ped): A ped on a motorbike.
- `helmetOption` (boolean): Pass true.
- `helmetKit` (Hash): A kit of GetClothesCatalog('helmets'), or 0 for the usual helmet of the ped.
- `firstKitState` (boolean): Pass false.

## Returns

Requests a helmet if the ped's transport and outfit allow it. True means the initial checks passed. Fitting may still fail.

## Notes

Client only. Checked in game on 21 and 22/12/2026, on the player and on eleven other riders at once: on a motorbike the ped puts on the helmet asked for within two to four seconds; on foot it returns false and nothing changes. The helmets slot also holds cycling, football and tactical helmets: the motorbike ones have a model that starts with helmetmotor.

## Example

```lua
-- The first full-face helmet made for a woman.
for _, helmet in ipairs(GetClothesCatalog('helmets')) do
    if helmet.gender == 'female' and helmet.model:find('^helmetmotor') then
        RequestPedHelmetFromKit(PlayerPedId(), true, helmet.kits[1], false)
        break
    end
end
```

See also: RequestPedHelmetRemoval, GetClothesCatalog
