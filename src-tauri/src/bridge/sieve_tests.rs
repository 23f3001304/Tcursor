use super::*;
use crate::bridge::bridge;

#[test]
fn scripts_that_want_out_are_turned_down() {
    let blender = bridge("blender").unwrap();
    for bad in [
        "import subprocess",
        "import os\nos.system('dir')",
        "from socket import create_connection",
        "import urllib.request",
        "bpy.ops.wm.url_open(url='x')",
        "bpy.ops.wm.open_mainfile(filepath=p)",
        "bpy.context.preferences.system",
        "__import__('os')",
        "getattr(os, 'sys' + 'tem')('dir')",
        "open('C:/Users/me/a.txt')",
        "open(\"d:\\\\a.txt\")",
        "open('../a.txt')",
        "open(OUT + '/../a.txt')",
        "bpy.data.images.load('//server/a.png')",
        "x = 'https://example.com'",
        "",
    ] {
        assert!(allowed(blender, bad).is_err(), "{bad}");
    }
    for good in [
        "import bpy, os, math\nbpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, 'a.blend'))",
        "for socket in node.inputs:\n    socket.default_value = 0.5",
        "group.interface.new_socket(name='Size', socket_type='NodeSocketFloat')",
        "bpy.context.scene.render.filepath = OUT + '/a.png'",
        "evaluated = obj.evaluated_get(depsgraph)",
    ] {
        allowed(blender, good).unwrap_or_else(|e| panic!("{good}: {e}"));
    }
    let after = bridge("after_effects").unwrap();
    for bad in [
        "system.callSystem('dir')",
        "var f = new File('a.txt')",
        "new Socket()",
        "$.evalFile(x)",
        "eval('1')",
        "app.open()",
    ] {
        assert!(allowed(after, bad).is_err(), "{bad}");
    }
    let good = "var c = app.project.items.addComp('TCursor', 1920, 1080, 1, 4, 30);\nfunction ease(p) { return p; }\nvar profile = 1;";
    allowed(after, good).unwrap();
}

// The example in the guide is what an AI learns from, so it must pass, and nothing in it may be made up.
#[test]
fn the_guide_to_rendered_shots_names_only_what_the_kit_has() {
    let blender = bridge("blender").unwrap();
    let kit = blender.kit().iter().filter(|(n, _)| n.ends_with(".py"));
    let kit: String = kit.map(|(_, b)| String::from_utf8_lossy(b)).collect();
    let page = crate::ai::director::prompt::how::part("rendered").unwrap();
    let script = page.split("```").nth(1).unwrap().trim();
    assert!(script.starts_with("# "), "the user reads what it makes");
    allowed(blender, script).unwrap();
    let own = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let calls = page.split('(').filter_map(|s| {
        let name = s.rsplit(|c| !own(c)).next()?;
        (!name.is_empty() && name.starts_with(|c: char| c.is_ascii_lowercase())).then_some(name)
    });
    for name in calls.filter(|n| !["print", "f"].contains(n)) {
        assert!(kit.contains(&format!("def {name}(")), "{name}");
    }
}
