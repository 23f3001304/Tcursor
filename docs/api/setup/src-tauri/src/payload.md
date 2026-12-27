# setup/src-tauri/src/payload.rs

The NSIS installer this program carries. The uninstaller that lies beside TCursor is the same program built
without one, which is how it knows what it is.

## is_there

A build without a payload has an empty file in its place.

## stage

Writes the payload to a temporary file and gives its path. It is deleted after a good install and stays
after a failed one, so "Try again" does not have to write it again.
