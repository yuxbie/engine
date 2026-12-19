local engine,methods=...
local api={}
methods.Camera=api
local V=Vector3.new
local function lens(cam)
    local s=cam.ViewportSize
    return s.X/2,s.Y/2,s.Y/2/math.tan(math.rad(math.clamp(cam.FieldOfView,1,120))/2)
end
function api.WorldToViewportPoint(cam,point)
    local x,y,f=lens(cam)
    local p=cam.CFrame:PointToObjectSpace(point)
    local z=-p.Z
    local u,v=x+p.X*f/z,y-p.Y*f/z
    return V(u,v,z),z>0 and u>=0 and u<2*x and v>=0 and v<2*y
end
api.WorldToScreenPoint=api.WorldToViewportPoint
function api.ViewportPointToRay(cam,u,v,depth)
    local x,y,f=lens(cam)
    local dir=cam.CFrame:VectorToWorldSpace(V(u-x,y-v,-f)).Unit
    return Ray.new(cam.CFrame.Position+dir*(depth or 0),dir)
end
api.ScreenPointToRay=api.ViewportPointToRay
local yaw,pitch,zoom=0,.31,12
local width,height=1280,720
function engine.view(w,h,dx,dy,wheel)
    width,height=math.max(w,1),math.max(h,1)
    yaw-=dx*.005
    pitch=math.clamp(pitch+dy*.005,-1.35,1.45)
    zoom=math.clamp(zoom*math.exp(-wheel*.003),2,100)
    local cam=workspace.CurrentCamera
    if cam then engine.set(cam,'ViewportSize',Vector2.new(width,height)) end
end
function engine.camera(c,h)
    local cam=workspace.CurrentCamera
    if not cam then cam=Instance.new('Camera',workspace);workspace.CurrentCamera=cam end
    engine.view(width,height,0,0,0)
    if not engine.assigned(cam,'CameraType') then cam.CameraType=Enum.CameraType.Custom end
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
        local part=subject:IsA('Humanoid') and subject.RootPart or subject
        if not part:IsA('BasePart') then return end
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
    local conn=game:GetService('RunService').RenderStepped:Connect(update)
    return function() conn:Disconnect() end
end
