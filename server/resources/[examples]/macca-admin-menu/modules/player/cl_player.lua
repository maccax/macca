-- Authors : Macca
-- Date    : 2026-12-06
-- Desc    : le joueur : soigner, invincible, invisible

State.invincible = false
State.invisible = false

-- Un personnage changé (une mission, un échange) n'a plus l'état d'avant : tant qu'une case est cochée, il est
-- reposé une fois par seconde, et la boucle s'arrête quand plus rien n'est coché.
local watching = false
local function watch()
    if watching then return end
    watching = true
    CreateThread(function()
        while State.invincible or State.invisible do
            local ped = PlayerPedId()
            if State.invincible then SetEntityCanBeDamaged(ped, false) end
            if State.invisible then SetEntityVisible(ped, false) end
            Wait(1000)
        end
        watching = false
    end)
end

Levels.player = function()
    return {
        title = 'Joueur',
        items = {
            {
                label = 'Soigner',
                description = 'Votre santé revient au maximum.',
                action = function()
                    RestorePedHealth(PlayerPedId())
                    return 'Santé au maximum.'
                end,
            },
            {
                type = 'checkbox',
                label = 'Invincible',
                description = 'Plus rien ne vous blesse.',
                value = State.invincible,
                change = function(enabled)
                    State.invincible = enabled == true
                    SetEntityCanBeDamaged(PlayerPedId(), not State.invincible)
                    watch()
                    return State.invincible and 'Invincible : plus rien ne vous blesse.' or 'Vous pouvez de nouveau être blessé.'
                end,
            },
            {
                type = 'checkbox',
                label = 'Invisible',
                description = 'Votre personnage disparaît de la vue.',
                value = State.invisible,
                change = function(enabled)
                    State.invisible = enabled == true
                    SetEntityVisible(PlayerPedId(), not State.invisible)
                    watch()
                    return State.invisible and 'Invisible.' or 'De nouveau visible.'
                end,
            },
        },
    }
end
