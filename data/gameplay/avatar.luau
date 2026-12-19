local engine, methods = ...
local V = Vector3.new
local ink, sea, gold = Color3.fromRGB(34,45,70),Color3.fromRGB(26,165,157),Color3.fromRGB(255,188,87)
local rig = {
    {'LowerTorso','HumanoidRootPart',V(0,-.48,0),V(1.7,.7,.85),ink},
    {'UpperTorso','LowerTorso',V(0,.46,0),V(1.8,1.2,.9),sea},
    {'@{api_Head}','UpperTorso',V(0,1.68,0),V(1.38,1.2,1.15),gold},
}
for side,x in {Left=-1,Right=1} do
    for _,row in {
        {'UpperArm','UpperTorso',1.3,.58,.9,sea}, {'LowerArm',side..'UpperArm',1.3,-.31,.84,ink},
        {'Hand',side..'LowerArm',1.3,-1,.48,gold}, {'UpperLeg','LowerTorso',.45,-1.28,.92,ink},
        {'LowerLeg',side..'UpperLeg',.45,-2.18,.84,sea}, {'Foot',side..'LowerLeg',.45,-2.81,.38,ink},
    } do
        local foot = row[1]=='Foot'
        table.insert(rig,{side..row[1],row[2],V(x*row[3],row[4],foot and -.15 or 0),V(.72,row[5],foot and 1.1 or .76),row[6]})
    end
end
local function starter() return game:GetService('@{api_StarterPlayer}') end
local function copy(group,dest)
    local source=starter():FindFirstChild(group)
    if not source then return end
    local children=source:GetChildren()
    for i=#children,1,-1 do
        local child=children[i]
        if child.Archivable and not dest:FindFirstChild(child.Name) then child:Clone().Parent=dest end
    end
end
function engine.scripts(dest)
    for _,item in dest:GetDescendants() do
        if (item:IsA('@{api_LocalScript}') or item:IsA('@{api_Script}')) and not item.Disabled then engine.run(item,item.Source) end
    end
end
function engine.playerScripts(p)
    local dest=engine.create('@{api_PlayerScripts}')
    dest.Parent=p
    copy('@{api_StarterPlayerScripts}',dest)
    engine.scripts(dest)
    local playerModule=dest:FindFirstChild('PlayerModule')
    if playerModule and playerModule:IsA('@{api_ModuleScript}') then
        local module=require(playerModule)
        if type(module)=='table' and type(module.start)=='function' then module.start(p,dest,engine) end
    end
end
function engine.avatar(cf)
    local template=starter():FindFirstChild('StarterCharacter')
    if template and template:IsA('@{api_Model}') and template:FindFirstChildOfClass('@{api_Humanoid}') then
        local c=template:Clone()
        c.PrimaryPart=c:FindFirstChild('HumanoidRootPart') or c.PrimaryPart
        c:PivotTo(cf)
        copy('@{api_StarterCharacterScripts}',c)
        return c,c:FindFirstChildOfClass('@{api_Humanoid}')
    end
    local c=Instance.new('@{api_Model}')
    local root=Instance.new('@{api_Part}',c)
    root.Name='HumanoidRootPart'
    root.Size=V(1.8,2,.9)
    root.Transparency=1
    root.CFrame=cf
    c.PrimaryPart=root
    for _,row in rig do
        local part=Instance.new('@{api_Part}',c)
        part.Name=row[1]
        part.Size=row[4]
        part.Color=row[5]
        part.CanCollide=false
        part.Massless=true
        part.CFrame=cf*CFrame.new(row[3])
        local joint=Instance.new('@{api_Motor6D}',part)
        joint.Part0=c:FindFirstChild(row[2])
        joint.Part1=part
        joint.C0=joint.Part0.CFrame:ToObjectSpace(part.CFrame)
    end
    local h=Instance.new('@{api_Humanoid}',c)
    Instance.new('@{api_Animator}',h)
    copy('@{api_StarterCharacterScripts}',c)
    return c,h
end
function methods.Player.HasAppearanceLoaded(p) return p.Character~=nil end
