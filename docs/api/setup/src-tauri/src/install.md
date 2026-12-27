# setup/src-tauri/src/install.rs

Install, update, repair and going back to this version. They are the same steps over whatever is there:

1. write the installer to a temporary file, so a setup that cannot install does not remove either
2. ask TCursor to close
3. take away a copy the MSI made for everyone
4. let the old uninstaller take its files away
5. run the installer silently and measure the folder

## Say

Where a job reports its steps. The window passes on every one, the trial collects them.

## install

The steps above. The order matters: nothing is removed before the payload is written and TCursor is closed.

## close

Turns "still open" into a stop. Shared with the uninstall.

## clear

Runs the old uninstaller with `/S /UPDATE`, so files the new version no longer has do not stay behind.
`/UPDATE` leaves the shortcuts and the autostart entry alone. It does not matter much if this fails: the
new files then go over the old ones, as the plain installer does it.

## remove_shared

`msiexec /x`. Windows asks for permission, and saying no there is an answer, not an error to retry.

## put

Runs the installer and turns the size of the folder into a percent. With `/UPDATE` over an old copy, so a
desktop shortcut that somebody deleted does not come back; without it on a new install.
