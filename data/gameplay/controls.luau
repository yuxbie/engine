local module={}
function module.start(p,scripts,engine)
    module.camera(engine)
    if scripts:FindFirstChild('ControlScript') or scripts:FindFirstChild('PlayerScriptsLoader') then return end
    local cas=game:GetService('@{api_ContextActionService}')
    local held={}
    local active=false
    local K=Enum.KeyCode
    local function handle(_,state,input)
        local key=input.KeyCode.Name
        held[key]=state==Enum.UserInputState.Begin and 1 or 0
        active=true
        return Enum.ContextActionResult.Pass
    end
    cas:BindActionAtPriority('SentezMovement',handle,false,1000,K['@{key_forward}'],K['@{key_left}'],K['@{key_back}'],K['@{key_right}'],K['@{key_jump}'],K['@{key_slow}'])
    game:GetService('@{api_RunService}').PreSimulation:Connect(function()
        if not active or not p.Character then return end
        local h=p.Character:FindFirstChildOfClass('@{api_Humanoid}')
        if not h then return end
        local x=(held['@{key_right}'] or 0)-(held['@{key_left}'] or 0)
        local z=(held['@{key_back}'] or 0)-(held['@{key_forward}'] or 0)
        local v=Vector3.new(x,0,z)
        local camera=workspace.CurrentCamera
        if camera then
            local look=camera.CFrame.LookVector
            local forward=Vector3.new(look.X,0,look.Z)
            if forward.Magnitude>.001 then v=camera.CFrame.RightVector*x-forward.Unit*z end
        end
        if v.Magnitude>0 then v=v.Unit end
        h:Move(v*(held['@{key_slow}']==1 and .5 or 1))
        if held['@{key_jump}']==1 then h.Jump=true end
        active=v.Magnitude>0 or held['@{key_jump}']==1
    end)
end
function module.camera(engine)
    local V=Vector3.new
local yaw,pitch,zoom=0,.31,12
local width,height=1280,720
function engine.view(w,h,dx,dy,wheel)
    width,height=math.max(w,1),math.max(h,1)
    yaw-=dx*.005
    pitch=math.clamp(pitch+dy*.005,-1.35,1.45)
    zoom=math.clamp(zoom*math.exp(-wheel*.003),2,100)
    local cam=workspace.CurrentCamera
    if cam then engine.set(cam,'@{api_ViewportSize}',Vector2.new(width,height)) end
end
function engine.camera(c,h)
    local cam=workspace.CurrentCamera
    if not cam then cam=Instance.new('@{api_Camera}',workspace);workspace.CurrentCamera=cam end
    engine.view(width,height,0,0,0)
    if not engine.assigned(cam,'@{api_CameraType}') then cam.CameraType=Enum.CameraType.Custom end
    cam.CameraSubject=h
    local params=RaycastParams.new()
    params.FilterDescendantsInstances={c}
    params.RespectCanCollide=true
    local focus
    local function update(dt)
        local current=workspace.CurrentCamera
        if not current then return end
        local kind=current.CameraType.Name
        if kind=='Scriptable' or kind=='Fixed' then return end
        local subject=current.CameraSubject
        if not subject then return end
        local part=subject:IsA('@{api_Humanoid}') and subject.RootPart or subject
        if not part:IsA('@{api_BasePart}') then return end
        local target=part.Position+V(0,1.5,0)
        local alpha=1-math.exp(-22*dt)
        focus=focus and (focus-target).Magnitude<zoom and focus:Lerp(target,alpha) or target
        if kind=='Follow' then
            local back=-part.CFrame.LookVector
            local delta=math.atan2(back.X,back.Z)-yaw
            yaw+=math.atan2(math.sin(delta),math.cos(delta))*alpha
        end
        local angle=kind=='Orbital' and math.clamp(pitch,.1,1.35) or pitch
        local arm=V(math.sin(yaw)*math.cos(angle),math.sin(angle),math.cos(yaw)*math.cos(angle))*zoom
        local hit=workspace:Raycast(focus,arm,params)
        if hit then arm=arm.Unit*math.max(.2,hit.Distance-.25) end
        current.Focus=CFrame.new(focus)
        current.CFrame=CFrame.lookAt(focus+arm,focus)
    end
    update(0)
    local conn=game:GetService('@{api_RunService}').RenderStepped:Connect(update)
    return function() conn:Disconnect() end
end
end
return module
