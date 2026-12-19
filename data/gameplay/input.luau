local engine,methods=...
local keys,actions={},{}
local mouse,player,uis
local location=Vector2.new(0,0)
local function setup(p)
    player=p
    uis=game:GetService('@{api_UserInputService}')
    mouse=engine.create('@{api_PlayerMouse}')
end
engine.inputSetup=setup
function methods.Player.GetMouse(p) return mouse end
methods.UserInputService={
    IsKeyDown=function(_,key) return keys[key.Name]~=nil end,
    GetMouseLocation=function() return location end,
    GetFocusedTextBox=function() return nil end,
    GetKeysPressed=function()
        local list={}
        for _,item in keys do table.insert(list,item) end
        return list
    end,
}
local cas={}
methods.ContextActionService=cas
local serial=0
function cas.BindActionAtPriority(_,name,fn,touch,priority,...)
    serial+=1
    actions[name]={name=name,fn=fn,priority=priority,order=serial,inputs={...}}
end
function cas.BindAction(self,name,fn,touch,...) cas.BindActionAtPriority(self,name,fn,touch,2000,...) end
function cas.UnbindAction(_,name) actions[name]=nil end
function cas.UnbindAllActions() table.clear(actions) end
local function dispatch(item)
    local list={}
    for _,a in actions do
        for _,k in a.inputs do
            if k==item.KeyCode or k==item.UserInputType then table.insert(list,a);break end
        end
    end
    table.sort(list,function(a,b)
        if a.priority==b.priority then return a.order>b.order end
        return a.priority>b.priority
    end)
    for _,a in list do
        if a.fn(a.name,item.UserInputState,item)~=Enum.ContextActionResult.Pass then return true end
    end
    return false
end
local function interact(item)
    local c=player.Character
    if not c or not c.PrimaryPart then return end
    local pos=c.PrimaryPart.Position
    if item.UserInputType==Enum.UserInputType.MouseButton1 and mouse.Target then
        local d=mouse.Target:FindFirstChildOfClass('@{api_ClickDetector}')
        if d and (pos-mouse.Hit.Position).Magnitude<=d.MaxActivationDistance then engine.fire(d,'MouseClick',player) end
    elseif item.UserInputType==Enum.UserInputType.Keyboard then
        for _,v in workspace:GetDescendants() do
            if v:IsA('@{api_ProximityPrompt}') and v.Enabled and v.KeyboardKeyCode==item.KeyCode and v.Parent:IsA('@{api_BasePart}') and (v.Parent.Position-pos).Magnitude<=v.MaxActivationDistance then
                engine.fire(v,'Triggered',player);break
            end
        end
    end
end
function engine.input(kind,name,state,x,y,z)
    if not uis then return end
    if kind=='Blur' then
        for key in table.clone(keys) do engine.input('Keyboard',key,'End',x,y,0) end
        return
    end
    local code=Enum.KeyCode:FromName(name) or Enum.KeyCode['@{key_none}']
    local delta=Vector3.new(x-location.X,y-location.Y,0)
    location=Vector2.new(x,y)
    local item={UserInputType=Enum.UserInputType[kind],KeyCode=code,UserInputState=Enum.UserInputState[state],Position=Vector3.new(x,y,z),Delta=delta}
    if kind=='Keyboard' then
        if state=='Begin' then keys[name]=item else keys[name]=nil end
    else
        engine.set(mouse,'@{api_X}',math.floor(x));engine.set(mouse,'@{api_Y}',math.floor(y))
        local cam=workspace.CurrentCamera
        if cam then
            local ray=cam:ViewportPointToRay(x,y)
            local params=RaycastParams.new()
            params.FilterDescendantsInstances={player.Character}
            local hit=workspace:Raycast(ray.Origin,ray.Direction*1000,params)
            engine.set(mouse,'@{api_Hit}',CFrame.new(hit and hit.Position or ray.Origin+ray.Direction*1000))
            engine.set(mouse,'@{api_Target}',hit and hit.Instance or nil)
        end
        if kind=='MouseMovement' then engine.fire(mouse,'Move')
        elseif kind=='MouseWheel' then engine.fire(mouse,z>0 and 'WheelForward' or 'WheelBackward')
        else engine.fire(mouse,string.sub(kind,6)..(state=='Begin' and '@{api_Down}' or '@{api_Up}')) end
    end
    local consumed=dispatch(item)
    engine.fire(uis,({Begin='InputBegan',End='InputEnded',Change='InputChanged'})[state],item,consumed)
    if not consumed and state=='Begin' then interact(item) end
end
function engine.cursor() return uis.MouseIconEnabled,uis.MouseBehavior.Name end
