// Programs that TCursor never works: they run commands, hold secrets, or decide about the computer.
const CLOSED: &str = "cmd.exe, powershell.exe, powershell_ise.exe, pwsh.exe, conhost.exe, openconsole.exe, \
    windowsterminal.exe, wt.exe, wsl.exe, bash.exe, mintty.exe, alacritty.exe, wezterm-gui.exe, putty.exe, \
    regedit.exe, mmc.exe, taskmgr.exe, msconfig.exe, control.exe, systemsettings.exe, \
    credentialuibroker.exe, consent.exe, lockapp.exe, logonui.exe, securityhealthui.exe, \
    1password.exe, bitwarden.exe, keepass.exe, keepassxc.exe, lastpass.exe, dashlane.exe, protonpass.exe, \
    mstsc.exe, teamviewer.exe, anydesk.exe";

pub fn open_to_us(program: &str) -> Result<(), String> {
    let program = program.to_lowercase();
    if program.is_empty() {
        return Err("TCursor cannot tell which program this window belongs to.".into());
    }
    match CLOSED.split(", ").any(|p| p.trim() == program) {
        true => Err(format!("TCursor does not work in {program}. It can run commands, holds secrets or changes your computer.")),
        false => Ok(()),
    }
}
