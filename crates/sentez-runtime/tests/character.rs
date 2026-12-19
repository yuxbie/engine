use sentez_project::{place, templates};
use sentez_runtime::Game;
fn key(g: &Game, k: &str, pressed: bool) {
    g.runtime
        .input(
            "Keyboard",
            k,
            if pressed { "Begin" } else { "End" },
            0.,
            0.,
            0.,
        )
        .unwrap();
}
fn frames(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}
fn lua(g: &Game, src: &str) {
    g.runtime.run_source(src, "probe", None).unwrap();
}
fn lines(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().take(6).map(|l| l.text).collect()
}
#[test]
fn baseplate_play() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=Vector3.new(20,30,1);b.Position=Vector3.new(0,8,-11)
print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Y)
"#,
    );
    key(&g, "W", true);
    frames(&g, 6);
    key(&g, "Space", true);
    frames(&g, 12);
    key(&g, "Space", false);
    lua(&g,"print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Y>8,workspace.CurrentCamera.Focus.Position.Z < -2)");
    frames(&g, 60);
    lua(&g,"local z=game.Players.LocalPlayer.Character.PrimaryPart.Position.Z;print(z < -9 and z > -11)");
    assert_eq!(lines(&g), ["4", "true true", "true"]);
}
#[test]
fn obby_checkpoint_and_kill() {
    let g = Game::from_json(include_str!("../../../examples/obby/game.snplace")).unwrap();
    assert!(g.warnings.is_empty(), "{:?}", g.warnings);
    g.start();
    lua(&g,"local p=game.Players.LocalPlayer;p.Character.Humanoid.Died:Connect(function() print('died') end);p.CharacterAdded:Connect(function(c) print('checkpoint',c.PrimaryPart.Position.Z) end)");
    key(&g, "W", true);
    frames(&g, 85);
    key(&g, "W", false);
    frames(&g, 40);
    assert_eq!(lines(&g), ["died", "checkpoint -17"]);
}
#[test]
fn tilted_pad_respawns_upright() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local pad=Instance.new('SpawnLocation',workspace)
pad.Anchored=true
pad.Size=Vector3.new(12,2,12)
pad.CFrame=CFrame.new(28,8,12)*CFrame.Angles(0,0,0.2)
local p=game.Players.LocalPlayer
p.RespawnLocation=pad
p:LoadCharacter()
local root=p.Character.PrimaryPart
assert(root.CFrame.UpVector.Y>0.999)
assert(math.abs(root.Position.Y-(pad.Position.Y+pad.CFrame.UpVector.Y+root.Size.Y/2+p.Character.Humanoid.HipHeight))<0.001)
print('upright')
"#,
    );
    assert!(
        lines(&g).iter().any(|l| l.contains("upright")),
        "{:?}",
        lines(&g)
    );
}

#[test]
fn rigid_character_after_ten_thousand_frames() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local wall=Instance.new('Part',workspace)
wall.Anchored=true;wall.Size=Vector3.new(40,30,1);wall.Position=Vector3.new(0,8,-6)
local c=game.Players.LocalPlayer.Character
local root=c.PrimaryPart
local initial={}
for _,p in c:GetDescendants() do
 if p:IsA('BasePart') then initial[p]={p.Size,root.CFrame:PointToObjectSpace(p.Position)} end
end
local start=root.Position
local moved,turned,jumped=false,false,false
_G.checkMotion=function() assert(moved and turned and jumped,'expected actual movement') end
_G.checkRigid=function()
 assert(game.Players.LocalPlayer.Character==c and c.Parent==workspace,'unexpected character replacement')
 moved=moved or (root.Position-start).Magnitude>1
 turned=turned or math.abs(root.CFrame.LookVector.X)>.5
 jumped=jumped or root.Position.Y>start.Y+1
 for p,v in initial do
  local f=p.CFrame
  assert(p.Size==v[1],p.Name)
  assert(math.abs(f.RightVector:Dot(f.UpVector))<.0001 and math.abs(f.LookVector:Dot(f.RightVector))<.0001 and math.abs(f.UpVector:Dot(f.LookVector))<.0001,p.Name)
  for _,axis in {f.RightVector,f.UpVector,f.LookVector} do
   assert(math.abs(axis.Magnitude-1)<.0001,p.Name..' axis '..axis.Magnitude)
  end
  assert((root.CFrame:PointToObjectSpace(p.Position)-v[2]).Magnitude<.005,p.Name..' offset')
 end
end
"#,
    );
    let keys = ["W", "D", "A", "S"];
    for i in 0..10000 {
        if i % 32 == 0 {
            key(&g, keys[(i / 32 + 3) % 4], false);
            key(&g, keys[i / 32 % 4], true);
        }
        if i % 100 == 60 || i % 100 == 61 {
            key(&g, "Space", i % 100 == 60);
        }
        g.tick(match i % 400 {
            0 => 1e-7,
            100 => 0.3,
            _ => 1. / 60.,
        });
        lua(&g, "_G.checkRigid()");
        assert!(lines(&g).is_empty(), "frame {i}: {:?}", lines(&g));
    }
    lua(&g, "_G.checkMotion()");
    assert!(lines(&g).is_empty(), "{:?}", lines(&g));
}
#[test]
fn template_script_precedence_and_fallback() {
    use sentez_dom::starters;
    for override_module in [false, true] {
        let mut dm =
            templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0])
                .unwrap();
        let player = starters::container(&dm, false).unwrap();
        let character = starters::container(&dm, true).unwrap();
        let module = starters::existing(&dm, player, "PlayerModule").unwrap();
        let animate = starters::existing(&dm, character, "Animate").unwrap();
        dm.destroy(animate);
        if override_module {
            let id = dm.create("ModuleScript").unwrap();
            dm.set_property(
                id,
                "Name",
                sentez_types::Variant::String("PlayerModule".into()),
            )
            .unwrap();
            dm.set_property(
                id,
                "Source",
                sentez_types::Variant::String("print('override');return {}".into()),
            )
            .unwrap();
            dm.set_parent(id, Some(player)).unwrap();
        } else {
            dm.destroy(module);
        }
        let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
        g.start();
        lua(&g,"local p=game.Players.LocalPlayer; assert(p.PlayerScripts.PlayerModule and p.Character.Animate:GetAttribute('LocomotionState'));print('live')");
        if override_module {
            assert_eq!(lines(&g), ["override", "live"]);
        } else {
            assert_eq!(lines(&g), ["live"]);
        }
    }
}
