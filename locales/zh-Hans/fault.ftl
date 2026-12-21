## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = 磁盘已满。请在磁盘上腾出空间，然后重试。
fault-disk-error = 磁盘无法读取或写入文件。请检查磁盘，然后重试。
fault-no-access = { -brand-name } 没有更改所需文件或文件夹的权限。请为 { -brand-name } 授予访问权限，然后重试。
fault-read-only = 磁盘为只读，因此 { -brand-name } 无法在其上保存。请将磁盘设为可写，然后重试。
fault-folder-gone = { -brand-name } 所需的文件夹已不存在。请重新连接其所在的磁盘，或放回该文件夹，然后重试。
fault-file-gone = { -brand-name } 所需的文件已不存在。请放回该文件，然后重试。
fault-file-in-use = 另一个程序正在使用 { -brand-name } 所需的文件。请关闭该程序，然后重试。
fault-low-memory = 内存不足。请退出其他应用，然后重试。

### The network.

fault-network-lost = 连接已断开。请在连接恢复后重试。
fault-network-slow = 连接速度太慢。请稍后重试。
fault-network-offline = { $system ->
    [mac] 这台 Mac 未连接到互联网。请连接到互联网，然后重试。
   *[other] 这台电脑未连接到互联网。请连接到互联网，然后重试。
}
fault-network-portal = 此网络要求登录。请在浏览器中登录该网络，然后重试。

### An e-reader.

fault-device-gone = 电子阅读器已断开连接。请重新连接，然后重试。
fault-device-read-only = 电子阅读器为只读，因此 { -brand-name } 无法在其上保存。请将电子阅读器设为可写，然后重试。
