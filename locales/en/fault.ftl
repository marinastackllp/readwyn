## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message.

### A disk, a folder, or a file.

fault-disk-full = The disk is full. Make space on the disk, then try again.
fault-disk-error = The disk could not read or write a file. Check the disk, then try again.
fault-no-access = { -brand-name } has no permission to change a file or a folder that it needs. Give { -brand-name } access, then try again.
fault-read-only = The disk is read-only, so { -brand-name } cannot save on it. Make the disk writable, then try again.
fault-folder-gone = A folder that { -brand-name } needs is gone. Connect its disk again, or put the folder back, then try again.
fault-file-gone = A file that { -brand-name } needs is gone. Put the file back, then try again.
fault-file-in-use = Another program uses a file that { -brand-name } needs. Close that program, then try again.
fault-low-memory = There is not enough memory. Quit other apps, then try again.
# An error that has no message of its own. It is also for a file of an e-reader.
fault-file-failed = { -brand-name } could not read or write a file. Try again.

### The network.

fault-network-lost = The connection was lost. Try again when the connection works.
fault-network-slow = The connection is too slow. Try again later.
fault-network-offline = { $system ->
    [mac] This Mac is not connected to the internet. Connect to the internet, then try again.
   *[other] This computer is not connected to the internet. Connect to the internet, then try again.
}
fault-network-portal = The network asks for a sign-in. Sign in to the network in a browser, then try again.

### An e-reader.

fault-device-gone = The e-reader was disconnected. Connect it again, then try again.
fault-device-read-only = The e-reader is read-only, so { -brand-name } cannot save on it. Make the e-reader writable, then try again.
fault-device-unreadable = { -brand-name } can’t read the e-reader. Disconnect it, connect it again, then try again.
