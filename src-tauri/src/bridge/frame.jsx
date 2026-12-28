// Runs the script beside this file, puts its film into the list for rendering and writes down how it went.
(function () {
  var here = File($.fileName).parent;
  var said = { ok: false, why: "", line: 0, comp: "" };
  var text = function (v) { return '"' + String(v).replace(/[\\"]/g, "\\$&").replace(/[\r\n\t]+/g, " ") + '"'; };
  app.beginSuppressDialogs();
  try {
    OUT = Folder(here.fsName + "/out");
    app.newProject();
    $.evalFile(File(here.fsName + "/script.jsx"));
    var comp = null;
    for (var i = 1; i <= app.project.numItems; i++) {
      var it = app.project.item(i);
      if (it instanceof CompItem && (!comp || it.name === "TCursor")) comp = it;
    }
    if (!comp) throw new Error("The script made no composition");
    said.comp = comp.name;
    var om = app.project.renderQueue.items.add(comp).outputModule(1), names = om.templates, way = "";
    // The names differ from language to language, but all of them write "alpha".
    for (var n = 0; n < names.length; n++) if (/alpha/i.test(names[n]) && !/^_HIDDEN/.test(names[n])) { way = names[n]; break; }
    if (way) om.applyTemplate(way);
    om.file = File(here.fsName + "/out/" + "film.mov");
    app.project.save(File(here.fsName + "/project.aep"));
    said.ok = true;
  } catch (e) {
    said.why = e.message || String(e);
    said.line = e.line || 0;
  }
  var f = File(here.fsName + "/said.json");
  f.encoding = "UTF-8";
  if (f.open("w")) {
    f.write('{"ok":' + said.ok + ',"why":' + text(said.why) + ',"line":' + Number(said.line) + ',"said":' + text(said.comp) + "}");
    f.close();
  }
  app.endSuppressDialogs(false);
  app.project.close(CloseOptions.DO_NOT_SAVE_CHANGES);
  app.quit();
})();
