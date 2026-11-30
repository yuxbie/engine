//! End-to-end: real Luau scripts against a real DataModel.

use sn_dom::DataModel;
use sn_luau::{LogKind, LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;

fn rt() -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sn_reflection::embedded())));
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
        local ok, err = pcall(function() workspace:GetPartBoundsInBox(CFrame.new(), Vector3.new()) end)
        print(ok, err)
    "#);
    assert!(out[0].contains("not implemented"), "{out:?}");
}

#[test]
fn module_scripts_and_wait_for_child() {
    let dm = Rc::new(RefCell::new(DataModel::new(sn_reflection::embedded())));
    {
        let mut d = dm.borrow_mut();
        let rs = d.get_service("ReplicatedStorage").unwrap();
        let m = d.create("ModuleScript").unwrap();
        d.set_property(m, "Name", sn_types::Variant::String("Util".into()))
            .unwrap();
        d.set_property(
            m,
            "Source",
            sn_types::Variant::String("return { answer = 42 }".into()),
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
    let r = sn_luau::coverage_report();
    assert!(r.implemented_functions >= 25, "{}", r.implemented_functions);
    assert!(r.total_functions > 1000);
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"FindFirstChild".to_string()));
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"WaitForChild".to_string()));
}
