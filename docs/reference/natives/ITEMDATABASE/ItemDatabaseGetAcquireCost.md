---
name: ItemDatabaseGetAcquireCost
kind: native
category: ITEMDATABASE
status: stable
confidence: verified
---

# ItemDatabaseGetAcquireCost

Reads one entry from an item's list of acquisition costs.

```lua
ItemDatabaseGetAcquireCost(itemHash: Hash, costIndex: integer, costOption: integer = 0, costContext: integer = 0): (boolean, bytes[32], table)
```

## Parameters

- `itemHash` (Hash): Item definition key. Use the registered name or its 32-bit hash.
- `costIndex` (integer): Zero-based index below the acquisition-cost count for this key.
- `costOption` (integer): Compatibility selector for the cost context. This read uses the basic cost path and does not consult the selector. Pass 0. Observed literals include 0.
- `costContext` (integer): Additional evaluation context. Pass 0. This basic cost lookup bypasses contextual evaluation. Observed literals include 0.

## Returns

- `success` (boolean): True on successful lookup.
- `outCost` (bytes[32]): The cost record: its first 32-bit word is the kind of cost (0xC96FEC6B: the usual purchase price).
- `parts` (table): What the cost asks, one row per part: { currency, amount }. The currency is an item key (0x7C407083 for the money of the game, its category 0xCE91D59E in ItemDatabaseFillOutItemInfo). Empty when the cost asks nothing.

## Notes

Client only. Seen in game on 22/12/2026: the military bulletproof vest costs 250, three Caesar haircuts 34, 43 and 50. One haircut has a second cost of another kind (0x3B58793B) that asks nothing. The parts are read by Macca from the list the cost record points to, right after the call.

## Example

```lua
-- The usual price of an item, in the money of the game.
local function price(item)
    for i = 0, ItemDatabaseGetAcquireCostsCount(item, 0) - 1 do
        local ok, cost, parts = ItemDatabaseGetAcquireCost(item, i)
        if ok and string.unpack('<I4', cost) == 0xC96FEC6B then
            for _, part in ipairs(parts) do
                if part[1] % 4294967296 == 0x7C407083 then return part[2] end
            end
        end
    end
end
```

See also: ItemDatabaseGetAcquireCostsCount, ItemDatabaseGetBundleAcquireCost
