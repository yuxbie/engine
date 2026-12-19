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
