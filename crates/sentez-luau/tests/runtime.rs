//! End-to-end: real Luau scripts against a real DataModel.

use sentez_dom::DataModel;
use sentez_luau::{LogKind, LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;

fn rt() -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    (
        LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap(),
        log,
    )
}

fn run(src: &str) -> Vec<String> {
    let (rt, log) = rt();
    rt.run_source(src, "test", None).ok();
    for _ in 0..120 {
        rt.step(1.0 / 60.0);
    }
    log.lines().into_iter().map(|l| l.text).collect()
}

#[test]
fn print_and_datatypes() {
    let out = run(r#"
        local v = Vector3.new(1, 2, 3) + Vector3.new(1, 1, 1) * 2
        print(v, typeof(v), v.Magnitude > 0)
        print(Color3.fromRGB(255, 0, 0).R, typeof(CFrame.new(0, 5, 0)))
        print(Enum.Material.Plastic, Enum.Material.Plastic == Enum.Material.Plastic)
        print(UDim2.new(0.5, 10, 1, 0).X.Offset)
    "#);
    assert_eq!(out[0], "3, 4, 5 Vector3 true");
    assert_eq!(out[1], "1 CFrame");
    assert_eq!(out[2], "Enum.Material.Plastic true");
    assert_eq!(out[3], "10");
}

#[test]
fn instances_properties_and_hierarchy() {
    let out = run(r#"
        local part = Instance.new("Part")
        part.Name = "Brick"
        part.Anchored = true
        part.Size = Vector3.new(4, 1, 2)
        part.Material = Enum.Material.Wood
        part.Parent = workspace
        print(workspace.Brick.Size, workspace:FindFirstChild("Brick") == part, part.Anchored)
        print(part.Material, part:IsA("BasePart"), part.ClassName, part:GetFullName())
        print(#workspace:GetChildren() >= 1, game:GetService("Workspace") == workspace)
        local ok, err = pcall(function() part.Anchored = "yes" end)
        print(ok, err)
        part:Destroy()
        print(workspace:FindFirstChild("Brick"))
    "#);
    assert_eq!(out[0], "4, 1, 2 true true");
    assert_eq!(out[1], "Enum.Material.Wood true Part Workspace.Brick");
    assert_eq!(out[2], "true true");
    assert!(out[3].starts_with("false"), "{:?}", out[3]);
    assert_eq!(out[4], "nil");
}

#[test]
fn task_scheduler_and_signals() {
    let out = run(r#"
        local order = {}
        task.spawn(function() task.wait(0.5); print("waited") end)
        task.delay(0.25, function() print("delay") end)
        local folder = Instance.new("Folder")
        folder.Parent = workspace
        folder.ChildAdded:Connect(function(c) print("added", c.Name) end)
        local p = Instance.new("Part"); p.Name = "Late"; p.Parent = folder
        local be = Instance.new("BindableEvent")
        be.Event:Connect(function(a, b) print("event", a, b) end)
        be:Fire(1, "x")
        task.spawn(function() print("signal wait ->", be.Event:Wait()) end)
        task.wait(0.1)
        be:Fire("go")
        print("main done")
    "#);
    assert!(out.contains(&"added Late".to_string()), "{out:?}");
    assert!(out.contains(&"event 1 x".to_string()), "{out:?}");
    assert!(out.contains(&"signal wait -> go".to_string()), "{out:?}");
    let delay = out.iter().position(|l| l == "delay").unwrap();
    let waited = out.iter().position(|l| l == "waited").unwrap();
    assert!(delay < waited);
}

#[test]
fn errors_reach_output_with_error_kind() {
    let (rt, log) = rt();
    let _ = rt.run_source("local x = nil; x.y = 1", "bad", None);
    let _ = rt.run_source("error('boom')", "bad2", None);
    let errors: Vec<_> = log
        .lines()
        .into_iter()
        .filter(|l| l.kind == LogKind::Error)
        .collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[1].text.contains("boom"));
}

#[test]
fn unimplemented_api_fails_loudly() {
    let out = run(r#"
        local ok, err = pcall(function() workspace:GetAwakeRootParts() end)
        print(ok, err)
    "#);
    assert!(out[0].contains("not implemented"), "{out:?}");
}

#[test]
fn module_scripts_and_wait_for_child() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    {
        let mut d = dm.borrow_mut();
        let rs = d.get_service("ReplicatedStorage").unwrap();
        let m = d.create("ModuleScript").unwrap();
        d.set_property(m, "Name", sentez_types::Variant::String("Util".into()))
            .unwrap();
        d.set_property(
            m,
            "Source",
            sentez_types::Variant::String("return { answer = 42 }".into()),
        )
        .unwrap();
        d.set_parent(m, Some(rs)).unwrap();
    }
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
        local rs = game:GetService("ReplicatedStorage")
        print(require(rs:WaitForChild("Util")).answer)
    "#,
        "main",
        None,
    )
    .unwrap();
    rt.step(0.016);
    let out: Vec<String> = log.lines().into_iter().map(|l| l.text).collect();
    assert_eq!(out, vec!["42"]);
}

#[test]
fn coverage_report_counts_implemented_members() {
    let r = sentez_luau::coverage_report();
    assert!(r.implemented_functions >= 25, "{}", r.implemented_functions);
    assert!(r.total_functions > 1000);
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"FindFirstChild".to_string()));
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"WaitForChild".to_string()));
}

#[test]
fn physics_raycast_touched_and_gravity() {
    let out = run(r#"
        local floor = Instance.new("Part")
        floor.Anchored = true
        floor.Size = Vector3.new(60, 2, 60)
        floor.Parent = workspace
        local brick = Instance.new("Part")
        brick.Position = Vector3.new(0, 10, 0)
        brick.Size = Vector3.new(4, 2, 4)
        brick.Parent = workspace
        local touched = 0
        brick.Touched:Connect(function(other) if other == floor then touched += 1 end end)
        local params = RaycastParams.new()
        params.FilterDescendantsInstances = {brick}
        params.FilterType = Enum.RaycastFilterType.Exclude
        local r = workspace:Raycast(Vector3.new(0, 50, 0), Vector3.new(0, -100, 0), params)
        print(r.Instance == floor, r.Position.Y, r.Distance, typeof(r), r.Normal.Y, r.Material)
        task.wait(1.5)
        print(touched >= 1, math.abs(brick.Position.Y - 2) < 0.2, brick:GetMass() > 0)
        print(#workspace:GetPartBoundsInBox(CFrame.new(0, 2, 0), Vector3.new(2, 2, 2)))
        print(typeof(RaycastParams.new()), typeof(OverlapParams.new()), PhysicalProperties.new(1, 0.5, 0.2).Friction)
        local ok, err = pcall(function() workspace:Raycast(1, 2) end)
        print(ok, err)
    "#);
    assert_eq!(out[0], "true 1 49 RaycastResult 1 Enum.Material.Plastic");
    assert_eq!(out[1], "true true true");
    assert_eq!(out[2], "2");
    assert_eq!(out[3], "RaycastParams OverlapParams 0.5");
    assert!(
        out[4].starts_with("false")
            && out[4].contains("invalid argument #1 to 'Raycast' (Vector3 expected, got number)"),
        "{}",
        out[4]
    );
}

#[test]
fn physics_groups_and_custom_properties() {
    let out = run(r#"
        local PS = game:GetService("PhysicsService")
        PS:RegisterCollisionGroup("Ghosts")
        PS:CollisionGroupSetCollidable("Ghosts", "Default", false)
        print(PS:IsCollisionGroupRegistered("Ghosts"), PS:CollisionGroupsAreCollidable("Ghosts", "Default"), PS:GetMaxCollisionGroups())
        print(pcall(function() PS:RegisterCollisionGroup("Ghosts") end))
        local p = Instance.new("Part")
        p.CustomPhysicalProperties = PhysicalProperties.new(2, 0.5, 0.75)
        print(p.CustomPhysicalProperties.Density, p.CustomPhysicalProperties.Elasticity)
        p.Parent = workspace
        p.Anchored = true
        print(p:IsGrounded(), p:GetPivot().Position == p.Position)
        p:PivotTo(CFrame.new(0, 7, 0))
        print(p.Position.Y)
    "#);
    assert_eq!(out[0], "true false 32");
    assert!(
        out[1].contains("Ghosts is already a registered collision group."),
        "{}",
        out[1]
    );
    assert_eq!(out[2], "2 0.75");
    assert_eq!(out[3], "true true");
    assert_eq!(out[4], "7");
}

#[test]
fn model_http_render_step_and_property_reset() {
    let out = run(r#"
        local m = Instance.new("Model"); m.Parent = workspace
        local a = Instance.new("Part"); a.Size = Vector3.new(2, 2, 2); a.Position = Vector3.new(0, 1, 0); a.Anchored = true; a.Parent = m
        local b = Instance.new("Part"); b.Size = Vector3.new(2, 2, 2); b.Position = Vector3.new(10, 1, 0); b.Anchored = true; b.Parent = m
        local cf, size = m:GetBoundingBox()
        print(cf.Position, size, m:GetExtentsSize() == size)
        m:MoveTo(Vector3.new(0, 5, 0))
        print(a.Position, b.Position)
        m:TranslateBy(Vector3.new(0, 1, 0))
        print(a.Position.Y)
        local HS = game:GetService("HttpService")
        print(HS:JSONEncode({a = 1, b = {1, 2, 3}, c = "x"}))
        local d = HS:JSONDecode('{"x":[1,2,{"y":true}],"n":null,"s":"hi"}')
        print(d.x[3].y, d.s, #d.x, d.n)
        print(HS:UrlEncode("a b&c/\u{fc}"), #HS:GenerateGUID(false), HS:GenerateGUID(true):sub(1, 1))
        print(pcall(function() return HS:JSONDecode("{bad") end))
        print(pcall(function() return HS:GetAsync("http://example.invalid") end))
        local rs = game:GetService("RunService")
        local n = 0
        rs:BindToRenderStep("t", 100, function(dt) n += 1 end)
        task.wait(0.5)
        rs:UnbindFromRenderStep("t")
        local after = n
        task.wait(0.2)
        print(n > 10, n == after)
        local part = Instance.new("Part")
        print(part:IsPropertyModified("Anchored"))
        part.Anchored = true
        print(part:IsPropertyModified("Anchored"))
        part:ResetPropertyToDefault("Anchored")
        print(part.Anchored, workspace:FindFirstDescendant("nope"), m:FindFirstDescendant(a.Name) ~= nil, part:GetActor())
    "#);
    assert_eq!(out[0], "5, 1, 0 12, 2, 2 true");
    assert_eq!(
        out[1],
        "0, 5, 0 10, 5, 0"
            .replace("0, 5, 0 10", "-5, 5, 0 5")
            .as_str()
    );
    assert_eq!(out[2], "6");
    assert_eq!(out[3], r#"{"a":1,"b":[1,2,3],"c":"x"}"#);
    assert_eq!(out[4], "true hi 3 nil");
    assert_eq!(out[5], "a%20b%26c%2F%C3%BC 36 {");
    assert!(
        out[6].starts_with("false") && out[6].contains("Can't parse JSON"),
        "{}",
        out[6]
    );
    assert!(
        out[7].contains("Http requests are not enabled. Enable via game settings"),
        "{}",
        out[7]
    );
    assert_eq!(out[8], "true true");
    assert_eq!(out[9], "false");
    assert_eq!(out[10], "true");
    assert_eq!(out[11], "false nil true nil");
}

#[test]
fn vector_cframe_color_print_like_roblox() {
    let out = run(r#"
        print(Vector3.new(0.1, 0.2, 0.3) * 3)
        print(Vector3.new(1/3, 2, -0.5))
        print(Vector2.new(0.1, 1e-5))
        print(CFrame.new(1, 2, 3))
        print(CFrame.Angles(0, math.rad(90), 0))
        print(Color3.new(0.1, 0.5, 1))
        print(tostring(Vector3.new(1234567, 0, 0)))
        print(string.format("%g %g", 0.1, 100000), 0.1 + 0.2, 1/3, 1e15, 10/2)
    "#);
    assert_eq!(out[0], "0.3, 0.6, 0.9");
    assert_eq!(out[1], "0.333333, 2, -0.5");
    assert_eq!(out[2], "0.1, 1e-05");
    assert_eq!(out[3], "1, 2, 3, 1, 0, 0, 0, 1, 0, 0, 0, 1");
    assert_eq!(
        out[4],
        "0, 0, 0, -4.37114e-08, 0, 1, 0, 1, 0, -1, 0, -4.37114e-08"
    );
    assert_eq!(out[5], "0.1, 0.5, 1");
    assert_eq!(out[6], "1.23457e+06, 0, 0");
    assert_eq!(
        out[7],
        "0.1 100000 0.30000000000000004 0.3333333333333333 1000000000000000 5"
    );
}

#[test]
fn uncaught_errors_use_roblox_format() {
    let (rt, log) = rt();
    let _ = rt.run_source("local t = nil\n\nt.x = 1", "Workspace.Script", None);
    let _ = rt.run_source("error('boom')", "Workspace.Other", None);
    let _ = rt.run_source("local = 1", "Workspace.Syntax", None);
    let texts: Vec<_> = log
        .lines()
        .into_iter()
        .filter(|l| l.kind == LogKind::Error)
        .map(|l| l.text)
        .collect();
    assert!(texts[0].starts_with("Workspace.Script:3: "), "{texts:?}");
    assert_eq!(texts[1], "Workspace.Other:1: boom");
    assert!(texts[2].starts_with("Workspace.Syntax:1: "), "{texts:?}");
    for t in &texts {
        assert!(!t.contains("runtime error"), "{t}");
        assert!(!t.contains("stack traceback"), "{t}");
    }
}

#[test]
fn errors_caught_by_pcall_have_no_rust_prefix_either() {
    let out = run(r#"
        local ok, e1 = pcall(function() error("plain") end)
        local ok2, e2 = pcall(function() local x = nil; return x.y end)
        local ok3, e3 = pcall(function() Instance.new("Part").Anchored = "yes" end)
        local ok4, e4 = pcall(function() error({code = 1}) end)
        print(e1)
        print(e2)
        print(e3)
        print(typeof(e4), e4.code)
    "#);
    assert_eq!(out[0], "test:2: plain");
    assert!(
        out[1].starts_with("test:3: attempt to index nil with 'y'"),
        "{}",
        out[1]
    );
    assert!(!out[2].contains("runtime error"), "{}", out[2]);
    assert!(!out[2].contains("traceback"), "{}", out[2]);
    assert_eq!(out[3], "table 1");
}

#[test]
fn collision_groups_saved_in_the_place_are_loaded_into_play() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut groups = sentez_physics::CollisionGroups::new("Default", 32);
    groups.register("Props").unwrap();
    groups.register("Enemies").unwrap();
    groups.set_collidable("Props", "Enemies", false).unwrap();
    dm.set_metadata("collision_groups", Some(groups.to_data()));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(Rc::new(RefCell::new(dm)), log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
        local ps = game:GetService("PhysicsService")
        print(ps:IsCollisionGroupRegistered("Props"), ps:CollisionGroupsAreCollidable("Props", "Enemies"))
    "#,
        "test",
        None,
    )
    .ok();
    let out: Vec<_> = log.lines().into_iter().map(|l| l.text).collect();
    assert_eq!(out[0], "true false", "{out:?}");
}

#[test]
fn player_lifecycle() {
    let (rt, log) = rt();
    rt.run_source(r#"
local ps = game:GetService('Players')
local s=Instance.new('SpawnLocation', workspace)
s.Position=Vector3.new(12,5,4)
ps.PlayerAdded:Connect(function(p)
print('added',ps.LocalPlayer==p,ps.RespawnTime)
p.CharacterAdded:Connect(function(c) print('spawn',c.PrimaryPart.Position.X,c:FindFirstChildOfClass('ForceField')~=nil) end)
p.CharacterRemoving:Connect(function() print('remove') end)
end)
ps.PlayerRemoving:Connect(function() print('left') end)
"#,"test",None).unwrap();
    rt.run_scripts();
    rt.run_source("game.Players.LocalPlayer:LoadCharacter()", "test", None)
        .unwrap();
    rt.shutdown();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        [
            "added true 5",
            "spawn 12 true",
            "remove",
            "spawn 12 true",
            "remove",
            "left"
        ]
    );
}
#[test]
fn manual_spawn() {
    let (rt, log) = rt();
    rt.run_source(
        "game:GetService('Players').CharacterAutoLoads=false",
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source("local p=game.Players.LocalPlayer; print(p.Character);p:LoadCharacter();print(p.Character.PrimaryPart.Position.Y)","test",None).unwrap();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        ["nil", "10"]
    );
}
#[test]
fn original_avatar_and_starter_copies() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local sp=game:GetService('StarterPlayer')
for _,folder in {sp.StarterPlayerScripts,sp.StarterCharacterScripts} do
local script=Instance.new('LocalScript',folder)
script.Source='print(script.Parent.ClassName)'
end
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(
        r#"
local p=game.Players.LocalPlayer
local c=p.Character
print(c.Humanoid.Animator.ClassName,c.Head.Motor6D.Part0.Name,p:HasAppearanceLoaded())
p:LoadCharacter()
"#,
        "test",
        None,
    )
    .unwrap();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        [
            "PlayerScripts",
            "Model",
            "Animator UpperTorso true",
            "Model"
        ]
    );
}
#[test]
fn death_and_respawn() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.run_source(
        r#"
local ps=game.Players
ps.RespawnTime=0.05
local p=ps.LocalPlayer
local h=p.Character.Humanoid
h.HealthChanged:Connect(function(n) print('hp',n) end)
h.Died:Connect(function() print(h:GetState().Name) end)
p.CharacterAdded:Connect(function(c) print('alive',c.Humanoid.Health) end)
h:TakeDamage(40)
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_source(
        "game.Players.LocalPlayer.Character.Humanoid:TakeDamage(120)",
        "test",
        None,
    )
    .unwrap();
    for _ in 0..10 {
        rt.step(0.01);
    }
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        ["hp 60", "hp 0", "Dead", "alive 100"]
    );
}
#[test]
fn walking_jump_step_and_move_to() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local function block(size,pos)
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=size;b.Position=pos
end
block(Vector3.new(100,2,100),Vector3.new(0,-1,0))
block(Vector3.new(20,1,10),Vector3.new(15,.5,0))
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(r#"
local c=game.Players.LocalPlayer.Character
local h=c.Humanoid
local root=c.PrimaryPart
local peak=0
local function frames(n) for _=1,n do task.wait();peak=math.max(peak,root.Position.Y) end end
frames(45);print('land',math.abs(root.Position.Y-3)<.1)
h:Move(Vector3.new(1,0,0));frames(30);print('walk',math.abs(root.Position.X-8)<.35,'step',math.abs(root.Position.Y-4)<.1)
h:Move(Vector3.new());peak=0;h.UseJumpPower=false;h.Jump=true;frames(55);print('jump',math.abs(peak-11.2)<.15,h:GetState().Name)
h.MoveToFinished:Connect(function(ok) print('goal',ok) end);h:MoveTo(Vector3.new(12,4,0))
"#,"test",None).unwrap();
    for _ in 0..165 {
        rt.step(1. / 60.);
    }
    assert_eq!(
        log.lines()
            .into_iter()
            .take(6)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        [
            "land true",
            "walk true step true",
            "jump true Running",
            "goal true"
        ]
    );
}
#[test]
fn slope_and_disabled_jump() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local function block(cf)
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=Vector3.new(20,1,20);b.CFrame=cf
end
block(CFrame.new(-8,-.5,0));block(CFrame.new(11.5,2.8,0)*CFrame.Angles(0,0,math.rad(20)))
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(r#"
local h=game.Players.LocalPlayer.Character.Humanoid
local function frames(n) for _=1,n do task.wait() end end
frames(40); h:SetStateEnabled(Enum.HumanoidStateType.Jumping,false);h.Jump=true;frames(5);print(h:GetState().Name)
h.Sit=true;frames(2);print(h:GetState().Name);h.Sit=false
h.MaxSlopeAngle=10;h:Move(Vector3.new(1,0,0));frames(20);print('blocked',h.RootPart.Position.X<3)
h.MaxSlopeAngle=30;frames(20);print('climb',h.RootPart.Position.Y>4)
"#,"test",None).unwrap();
    for _ in 0..92 {
        rt.step(1. / 60.);
    }
    assert_eq!(
        log.lines()
            .into_iter()
            .take(6)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        ["Running", "Seated", "blocked true", "climb true"]
    );
}
#[test]
fn camera_projection_and_modes() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.viewport(800., 600., 0., 0., 0.).unwrap();
    rt.run_source(
        r#"
local cam=workspace.CurrentCamera
local v,ok=cam:WorldToViewportPoint(cam.Focus.Position)
print(ok,math.abs(v.X-400)<.01,math.abs(v.Y-300)<.01)
local r=cam:ScreenPointToRay(400,300)
assert(typeof(r)=="Ray" and r.Unit.Direction.Magnitude>0.999)
print(r.Direction:Dot(cam.CFrame.LookVector)>.999)
cam.CameraType=Enum.CameraType.Scriptable
cam.CFrame=CFrame.new(12,3,4)
"#,
        "test",
        None,
    )
    .unwrap();
    rt.step(0.016);
    rt.run_source(
        "print(workspace.CurrentCamera.CFrame.Position)",
        "test",
        None,
    )
    .unwrap();
    assert_eq!(
        log.lines()
            .into_iter()
            .take(5)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        ["true true true", "true", "12, 3, 4"]
    );
}
#[test]
fn input_priority_mouse_and_focus() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.run_source(r#"
local cas=game:GetService('ContextActionService')
local u=game:GetService('UserInputService')
cas:BindAction('low',function() print('low') end,false,Enum.KeyCode.W)
cas:BindActionAtPriority('high',function(n,s) print(n,s.Name) return Enum.ContextActionResult.Sink end,false,3000,Enum.KeyCode.W)
u.InputBegan:Connect(function(i,g) print(i.KeyCode.Name,g,#u:GetKeysPressed()) end)
game.Players.LocalPlayer:GetMouse().Button1Down:Connect(function() print('click') end)
"#,"test",None).unwrap();
    rt.input("Keyboard", "W", "Begin", 20., 20., 0.).unwrap();
    rt.input("Blur", "", "End", 0., 0., 0.).unwrap();
    rt.input("MouseButton1", "Unknown", "Begin", 20., 20., 0.)
        .unwrap();
    assert_eq!(
        log.lines()
            .into_iter()
            .take(7)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        [
            "high Begin",
            "W true 1",
            "high End",
            "click",
            "None false 0"
        ]
    );
}
#[test]
fn replaceable_controller() {
    for custom in [false, true] {
        let (rt, log) = rt();
        if custom {
            rt.run_source("local s=Instance.new('LocalScript',game.StarterPlayer.StarterPlayerScripts);s.Name='ControlScript';s.Source='print(42)'","test",None).unwrap();
        }
        rt.run_scripts();
        rt.input("Keyboard", "W", "Begin", 0., 0., 0.).unwrap();
        rt.step(0.05);
        rt.run_source(
            "print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Z < -0.6)",
            "test",
            None,
        )
        .unwrap();
        let lines = log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>();
        assert_eq!(
            lines,
            if custom {
                vec!["42", "false"]
            } else {
                vec!["true"]
            }
        );
    }
}
