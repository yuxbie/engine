local engine, methods = ...
local player, players, stopMotion, stopCamera
local function spawnFor(p)
    local fallback
    for _, s in workspace:GetDescendants() do
        if s:IsA('@{api_SpawnLocation}') and s.Enabled and (s.Neutral or s.TeamColor == p.TeamColor) then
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
local function refill(player,service,class)
    local dest=player:FindFirstChildOfClass(class)
    if not dest then dest=engine.create(class);dest.Parent=player end
    for _,item in dest:GetChildren() do item:Destroy() end
    for _,item in game:GetService(service):GetChildren() do
        if item.Archivable then item:Clone().Parent=dest end
    end
    engine.scripts(dest)
end
function methods.Player.LoadCharacter(p)
    remove(p)
    local s = spawnFor(p)
    local cf = s and s.CFrame * CFrame.new(0,s.Size.Y/2+3,0) or CFrame.new(0,10,0)
    local c,h = engine.avatar(cf)
    if s and c.PrimaryPart then
        local clearance = h.HipHeight + c.PrimaryPart.Size.Y/2
        local top = s.Position + s.CFrame.UpVector*(s.Size.Y/2)
        local dir = s.CFrame.LookVector
        local forward = Vector3.new(dir.X,0,dir.Z)
        local pos = top + Vector3.new(0,clearance,0)
        c:PivotTo(forward.Magnitude > .001 and CFrame.lookAt(pos,pos+forward) or CFrame.new(pos))
    end
    c.Name = p.Name
    c.Parent = workspace
    p.Character = c
    if s and s.Duration > 0 then
        local shield = Instance.new('@{api_ForceField}',c)
        game:GetService('@{api_Debris}'):AddItem(shield,s.Duration)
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
    refill(p,'@{api_StarterGui}','@{api_PlayerGui}')
    refill(p,'@{api_StarterPack}','@{api_Backpack}')
    engine.scripts(c)
    engine.fire(p,'CharacterAppearanceLoaded',c)
end
methods.Player.LoadCharacterAsync = methods.Player.LoadCharacter
function engine.join()
    if player then return end
    players = game:GetService('@{api_Players}')
    player = engine.create('@{api_Player}')
    player.Name = 'Player1'
    player.Parent = players
    engine.set(players,'@{api_LocalPlayer}',player)
    engine.inputSetup(player)
    engine.fire(players,'PlayerAdded',player)
    engine.playerScripts(player)
    if players.CharacterAutoLoads and not player.Character then player:LoadCharacter() end
end
function engine.leave()
    if not player then return end
    remove(player)
    engine.fire(players,'PlayerRemoving',player)
    engine.set(players,'@{api_LocalPlayer}',nil)
    player:Destroy()
    player = nil
end
