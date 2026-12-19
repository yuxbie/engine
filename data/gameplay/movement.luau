local engine,methods=...
local api=methods.Humanoid
local S=Enum.HumanoidStateType
local V=Vector3.new
local up=V(0,1,0)
local function flat(v) return V(v.X,0,v.Z) end
function api.Move(h,v,relative)
    local d=engine.record(h)
    d.target=nil
    if relative and workspace.CurrentCamera then v=workspace.CurrentCamera.CFrame:VectorToWorldSpace(v) end
    v=flat(v)
    d.direction=v.Magnitude>1 and v.Unit or v
    engine.set(h,'@{api_MoveDirection}',d.direction)
end
function api.MoveTo(h,point,part)
    local d=engine.record(h)
    d.target,d.part,d.timeout=point,part,8
end
local function advance(c,h,d,dt)
    local root=c.PrimaryPart
    if not root or h.Health<=0 then return end
    local pos=root.Position
    if d.target then
        local goal=d.part and d.part.CFrame*d.target or d.target
        local delta=flat(goal-pos)
        d.timeout-=dt
        if delta.Magnitude<.5 or d.timeout<=0 then
            h:Move(V())
            engine.fire(h,'MoveToFinished',delta.Magnitude<.5)
        else
            d.direction=delta.Unit
            engine.set(h,'@{api_MoveDirection}',d.direction)
        end
    end
    local idle=h.Sit or h.PlatformStand
    local speed=idle and 0 or h.WalkSpeed
    local offset=d.direction*(speed*dt)
    local height=h.HipHeight+root.Size.Y/2
    local minNormal=math.cos(math.rad(h.MaxSlopeAngle))
    if offset.Magnitude>0 then
        local wall=workspace:Blockcast(CFrame.new(pos),V(1.4,3.6,1.4),offset,d.params)
        if wall and wall.Normal.Y<minNormal then
            offset=offset.Unit*math.max(0,wall.Distance-.02)
        end
    end
    local nextPos=pos+offset
    local floor=workspace:Raycast(nextPos,-up*(height+math.max(.08,-d.velocity*dt+.08)),d.params)
    if floor and (floor.Normal.Y<minNormal or height-floor.Distance>1.1) then
        nextPos=pos
        floor=workspace:Raycast(pos,-up*(height+.08),d.params)
        if floor and floor.Normal.Y<minNormal then floor=nil end
    end
    local grounded=floor and d.velocity<=0
    local gravity=workspace.Gravity
    local state=d.state
    if grounded then
        nextPos=V(nextPos.X,floor.Position.Y+height,nextPos.Z)
        d.velocity=0
        if floor.Instance~=d.floor then
            d.floor=floor.Instance
            engine.fire(d.floor,'Touched',root)
            engine.fire(root,'Touched',d.floor)
        end
        if h.PlatformStand then h:ChangeState(S.PlatformStanding)
        elseif h.Sit then h:ChangeState(S.Seated)
        elseif state==S.PlatformStanding or state==S.Seated then h:ChangeState(S.GettingUp)
        elseif (h.Jump or state==S.Jumping) and h:GetStateEnabled(S.Jumping) then
            d.velocity=h.UseJumpPower and h.JumpPower*1.06 or math.sqrt(2*gravity*h.JumpHeight)
            h:ChangeState(S.Jumping)
        elseif state==S.Freefall then h:ChangeState(S.Landed)
        else h:ChangeState(S.Running) end
    else
        d.floor=nil
        if state~=S.Swimming and state~=S.Climbing then h:ChangeState(S.Freefall) end
    end
    if h.Jump then h.Jump=false end
    if not grounded or d.velocity>0 then
        local dy=d.velocity*dt-gravity*dt*dt/2
        d.velocity-=gravity*dt
        if state==S.Swimming or state==S.Climbing then dy=speed*dt*.7; d.velocity=0 end
        if dy>0 and workspace:Raycast(nextPos,up*(2.3+dy),d.params) then dy=0;d.velocity=0 end
        nextPos+=up*dy
    end
    local cf=CFrame.new(nextPos)*root.CFrame.Rotation
    if h.AutoRotate and offset.Magnitude>.0001 then cf=cf:Lerp(CFrame.lookAt(nextPos,nextPos+offset),1-math.exp(-24*dt)) end
    if (nextPos-pos).Magnitude>.00001 then c:PivotTo(cf) end
    if nextPos.Y<workspace.FallenPartsDestroyHeight then h.Health=0 end
end
function engine.motion(h,c)
    local d=engine.record(h)
    d.params=RaycastParams.new()
    d.params.FilterDescendantsInstances={c}
    d.params.RespectCanCollide=true
    for _,part in c:GetDescendants() do if part:IsA('@{api_BasePart}') then part.Anchored=true end end
    local conn=game:GetService('@{api_RunService}').PreSimulation:Connect(function(dt)
        local left=math.min(dt,.25)
        while left>0 do
            local step=math.min(left,1/120)
            advance(c,h,d,step)
            left-=step
        end
    end)
    return function() conn:Disconnect() end
end
