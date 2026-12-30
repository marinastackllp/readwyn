## The notice of a new version: crates/ryn-api/src/update.rs, crates/ryn-ui/src/update/, and
## the board LinuxUpdateServer.dc.html of design/quire/.

update-app-title = { -brand-name } { $version } is out
update-server-title = { -brand-name } server { $version } is out
update-app-line = You have { $current }. Your libraries and settings stay.
# The server has a name: "Sid’s NAS has 0.1.0. …".
update-server-line = { $name } has { $current }. Install the new package there; its libraries stay.
update-server-line-unnamed = The server has { $current }. Install the new package there; its libraries stay.
# The buttons of the notice.
update-download = Download
update-later = Later
# The error of the notices about new versions.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
update-not-loaded = The news about updates did not load. { $reason }
