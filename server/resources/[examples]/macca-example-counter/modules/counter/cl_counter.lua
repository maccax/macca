-- Authors : Macca
-- Date    : 2026-12-05
-- Desc    : un compteur que les autres ressources lisent et font avancer par des exports

local total = 0
-- Les fonctions à rappeler quand un seuil est atteint : { threshold = n, callback = f }.
local waiting = {}

-- exports['macca-example-counter']:add(n) : ajoute n (Config.Step sans argument), rend le total.
exports('add', function(n)
    total = total + (tonumber(n) or Config.Step)
    for i = #waiting, 1, -1 do
        if total >= waiting[i].threshold then
            -- La fonction vient d'une autre ressource : l'appel repart chez elle, le total y arrive par copie.
            waiting[i].callback(total)
            table.remove(waiting, i)
        end
    end
    return total
end)

-- exports['macca-example-counter']:read() : le total, et la ressource qui le demande.
exports('read', function()
    return total, GetInvokingResource()
end)

-- exports['macca-example-counter']:whenReached(threshold, callback) : callback(total) dès que le total atteint le seuil.
exports('whenReached', function(threshold, callback)
    waiting[#waiting + 1] = { threshold = threshold, callback = callback }
end)
