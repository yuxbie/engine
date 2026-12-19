local engine=...
function engine.controls(p,scripts)
    if scripts:FindFirstChild('ControlScript') or scripts:FindFirstChild('PlayerScriptsLoader') then return end
    local custom=scripts:FindFirstChild('PlayerModule')
    if custom then if custom:IsA('ModuleScript') then require(custom) end; return end
    local cas=game:GetService('ContextActionService')
    local held={}
    local active=false
    local K=Enum.KeyCode
    local function handle(_,state,input)
        local key=input.KeyCode.Name
        held[key]=state==Enum.UserInputState.Begin and 1 or 0
        active=true
        return Enum.ContextActionResult.Pass
    end
    cas:BindActionAtPriority('SentezMovement',handle,false,1000,K.W,K.A,K.S,K.D,K.Space,K.LeftShift)
    game:GetService('RunService').PreSimulation:Connect(function()
        if not active or not p.Character then return end
        local h=p.Character:FindFirstChildOfClass('Humanoid')
        if not h then return end
        local x=(held.D or 0)-(held.A or 0)
        local z=(held.S or 0)-(held.W or 0)
        local v=Vector3.new(x,0,z)
        local camera=workspace.CurrentCamera
        if camera then
            local look=camera.CFrame.LookVector
            local forward=Vector3.new(look.X,0,look.Z)
            if forward.Magnitude>.001 then v=camera.CFrame.RightVector*x-forward.Unit*z end
        end
        if v.Magnitude>0 then v=v.Unit end
        h:Move(v*(held.LeftShift==1 and .5 or 1))
        if held.Space==1 then h.Jump=true end
        active=v.Magnitude>0 or held.Space==1
    end)
end
