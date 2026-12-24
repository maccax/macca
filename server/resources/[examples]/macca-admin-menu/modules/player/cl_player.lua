-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : the player: heal, invincible, invisible

State.invincible = false
State.invisible = false

-- On their feet, full health, clean and dry. On the ground, the game gets them up first.
function Heal()
    local ped = PlayerPedId()
    if IsEntityDead(ped) then ResurrectPed(ped) end
    ReviveInjuredPed(ped)
    SetEntityHealth(ped, GetEntityMaxHealth(ped))
    ClearPedBloodDamage(ped)
    ClearPedWetness(ped)
    return T('You are in full health.')
end

Levels.player = function()
    return {
        title = T('Player'),
        items = {
            {
                label = T('Heal'),
                description = T('Your health is back to full, blood and water go away. Down, you get up.'),
                action = Heal,
            },
            {
                type = 'checkbox',
                label = T('Invincible'),
                description = T('Nothing hurts you anymore.'),
                value = State.invincible,
                change = function(enabled)
                    State.invincible = enabled == true
                    SetEntityCanBeDamaged(PlayerPedId(), not State.invincible)
                    Keep('invincible', State.invincible and function(ped) SetEntityCanBeDamaged(ped, false) end or nil)
                    return State.invincible and T('Nothing hurts you anymore.') or T('You can be hurt again.')
                end,
            },
            {
                type = 'checkbox',
                label = T('Invisible'),
                description = T('Your character disappears, for you and for the other players.'),
                value = State.invisible,
                change = function(enabled)
                    State.invisible = enabled == true
                    SetEntityVisible(PlayerPedId(), not State.invisible)
                    Keep('invisible', State.invisible and function(ped) SetEntityVisible(ped, false) end or nil)
                    return State.invisible and T('You are invisible.') or T('You can be seen again.')
                end,
            },
        },
    }
end
