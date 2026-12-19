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
function engine.view() end
function engine.camera() end
