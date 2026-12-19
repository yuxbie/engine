local engine, methods = ...
local player, players, stopMotion, stopCamera
local function spawnFor(p)
    local fallback
    for _, s in workspace:GetDescendants() do
        if s:IsA('SpawnLocation') and s.Enabled and (s.Neutral or s.TeamColor == p.TeamColor) then
            if p.RespawnLocation == s then return s end
            fallback = fallback or s
        end
    end
    return fallback
end
local function remove(p)
    local old = p.Character
    if old then
        if stopCamera then stopCamera();stopCamera=nil end
        if stopMotion then stopMotion();stopMotion=nil end
        engine.fire(p,'CharacterRemoving',old)
        p.Character = nil
        old:Destroy()
    end
end
methods.Players = {
    GetPlayers = function(self) return player and {player} or {} end,
    GetPlayerFromCharacter = function(self,c) if player and player.Character == c then return player end end,
}
methods.Player = {}
function methods.Player.LoadCharacter(p)
    remove(p)
    local s = spawnFor(p)
    local cf = s and s.CFrame * CFrame.new(0,s.Size.Y/2+3,0) or CFrame.new(0,10,0)
    local c,h = engine.avatar(cf)
    c.Name = p.Name
    c.Parent = workspace
    p.Character = c
    if s and s.Duration > 0 then
        local shield = Instance.new('ForceField',c)
        game:GetService('Debris'):AddItem(shield,s.Duration)
    end
    h.Died:Once(function()
        if players.CharacterAutoLoads then
            task.delay(players.RespawnTime,function()
                if p == player and p.Character == c and players.CharacterAutoLoads then p:LoadCharacter() end
            end)
        end
    end)
    engine.watch(h,c,p)
    stopMotion=engine.motion(h,c)
    stopCamera=engine.camera(c,h)
    engine.fire(p,'CharacterAdded',c)
    engine.scripts(c)
    engine.fire(p,'CharacterAppearanceLoaded',c)
end
methods.Player.LoadCharacterAsync = methods.Player.LoadCharacter
function engine.join()
    if player then return end
    players = game:GetService('Players')
    player = engine.create('Player')
    player.Name = 'Player1'
    player.Parent = players
    engine.set(players,'LocalPlayer',player)
    engine.inputSetup(player)
    engine.fire(players,'PlayerAdded',player)
    engine.playerScripts(player)
    if players.CharacterAutoLoads and not player.Character then player:LoadCharacter() end
end
function engine.leave()
    if not player then return end
    remove(player)
    engine.fire(players,'PlayerRemoving',player)
    engine.set(players,'LocalPlayer',nil)
    player:Destroy()
    player = nil
end
