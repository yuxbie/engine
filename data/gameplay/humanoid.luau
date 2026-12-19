local engine, methods = ...
local states = Enum.HumanoidStateType
local records = setmetatable({}, {__mode='k'})
local api = {}
methods.Humanoid = api
local function record(h)
    if not records[h] then
        records[h]={state=states.Running,disabled={},hp=h.Health,velocity=0,direction=Vector3.new()}
    end
    return records[h]
end
function api.GetState(h) return record(h).state end
function api.SetStateEnabled(h,state,on)
    local d=record(h).disabled
    if (not d[state.Name]) ~= on then
        d[state.Name]=not on
        engine.fire(h,'StateEnabledChanged',state,on)
    end
end
function api.GetStateEnabled(h,state) return not record(h).disabled[state.Name] end
function api.ChangeState(h,state)
    local data=record(h)
    local old=data.state
    if old==state or data.disabled[state.Name] or old==states.Dead then return end
    data.state=state
    engine.fire(h,'StateChanged',old,state)
    for name,kind in {Jumping=states.Jumping,FreeFalling=states.Freefall,GettingUp=states.GettingUp,PlatformStanding=states.PlatformStanding} do
        if old==kind or state==kind then engine.fire(h,name,state==kind) end
    end
    if old==states.Seated or state==states.Seated then engine.fire(h,'Seated',state==states.Seated,h.SeatPart) end
    if state==states.Dead then
        h.Health=0
        engine.fire(h,'Died')
    end
end
function api.TakeDamage(h,amount)
    if h.Parent and h.Parent:FindFirstChildOfClass('@{api_ForceField}') then return end
    h.Health=math.clamp(h.Health-amount,0,h.MaxHealth)
end
function engine.watch(h,c,p)
    local data=record(h)
    local function update()
        if p.Character~=c then return end
        local hp=math.clamp(h.Health,0,math.max(h.MaxHealth,0))
        if hp~=h.Health then h.Health=hp end
        if hp~=data.hp then
            data.hp=hp
            engine.fire(h,'HealthChanged',hp)
        end
        if hp<=0 then h:ChangeState(states.Dead) end
    end
    h:GetPropertyChangedSignal('@{api_Health}'):Connect(update)
    h:GetPropertyChangedSignal('@{api_MaxHealth}'):Connect(update)
    engine.set(h,'@{api_RootPart}',c.PrimaryPart)
    update()
end
engine.record=record
