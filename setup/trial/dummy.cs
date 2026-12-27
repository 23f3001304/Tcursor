// Stands in for TCursor in the trial of the setup. The argument says how it behaves when it is asked
// to close: "busy" saves for a moment first, "stays" refuses, "helper" has no window at all.
using System;
using System.Drawing;
using System.IO;
using System.Threading;
using System.Windows.Forms;

class Dummy : Form {
    readonly string mode;

    Dummy(string mode) {
        this.mode = mode;
        Text = "TCursorTrial";
        StartPosition = FormStartPosition.Manual;
        Location = new Point(-9000, 200);
        FormClosing += (s, e) => {
            if (mode == "stays") { e.Cancel = true; return; }
            if (mode == "busy") Thread.Sleep(1500);
            File.WriteAllText(Path.Combine(Path.GetTempPath(), "tcursor-trial-saved.txt"), mode);
        };
    }

    // No taskbar button, and the focus stays where it is.
    protected override CreateParams CreateParams {
        get { var p = base.CreateParams; p.ExStyle |= 0x80 | 0x08000000; return p; }
    }
    protected override bool ShowWithoutActivation { get { return true; } }

    [STAThread]
    static void Main(string[] args) {
        var mode = args.Length > 0 ? args[0] : "quick";
        if (mode == "helper") Thread.Sleep(Timeout.Infinite);
        Application.Run(new Dummy(mode));
    }
}
