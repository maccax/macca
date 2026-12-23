-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : le joueur : soigner, invincible, invisible

State.invincible = false
State.invisible = false

-- Debout, la santé pleine, propre et sec. À terre, le jeu le relève d'abord.
local function heal()
    local ped = PlayerPedId()
    if IsEntityDead(ped) then ResurrectPed(ped) end
    ReviveInjuredPed(ped)
    SetEntityHealth(ped, GetEntityMaxHealth(ped))
    ClearPedBloodDamage(ped)
    ClearPedWetness(ped)
    return 'Vous êtes en pleine santé.'
end

Levels.player = function()
    return {
        title = 'Joueur',
        items = {
            {
                label = 'Soigner',
                description = 'Votre santé revient au maximum, le sang et l’eau s’en vont. À terre, vous vous relevez.',
                action = heal,
            },
            {
                type = 'checkbox',
                label = 'Invincible',
                description = 'Plus rien ne vous blesse.',
                value = State.invincible,
                change = function(enabled)
                    State.invincible = enabled == true
                    SetEntityCanBeDamaged(PlayerPedId(), not State.invincible)
                    Keep('invincible', State.invincible and function(ped) SetEntityCanBeDamaged(ped, false) end or nil)
                    return State.invincible and 'Plus rien ne vous blesse.' or 'Vous pouvez de nouveau être blessé.'
                end,
            },
            {
                type = 'checkbox',
                label = 'Invisible',
                description = 'Votre personnage disparaît, pour vous et pour les autres joueurs.',
                value = State.invisible,
                change = function(enabled)
                    State.invisible = enabled == true
                    SetEntityVisible(PlayerPedId(), not State.invisible)
                    Keep('invisible', State.invisible and function(ped) SetEntityVisible(ped, false) end or nil)
                    return State.invisible and 'Vous êtes invisible.' or 'On vous voit de nouveau.'
                end,
            },
        },
    }
end
