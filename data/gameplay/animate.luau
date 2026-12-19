-- Public locomotion state for character cosmetics; no animation assets required.
local humanoid=script.Parent:FindFirstChildOfClass('@{api_Humanoid}')
if humanoid then
    local function sync(state)
        script:SetAttribute('LocomotionState',state.Name)
    end
    sync(humanoid:GetState())
    humanoid.StateChanged:Connect(function(_,state) sync(state) end)
end
