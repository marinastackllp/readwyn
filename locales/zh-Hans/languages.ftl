languages-section = 语言
languages-choice = 语言
languages-same-as-system = { $system ->
    [mac] 跟随 Mac
   *[other] 跟随系统
}
languages-system-now = 当前：{ $language }
languages-choice-note = { -brand-name } 将在下次启动时切换到新语言。
languages-restart = 立即重新启动
languages-needs-font = 需要字体 · { $size }
languages-font-downloading = 正在下载字体 · { $progress }

languages-fonts = 语言字体
languages-fonts-note = { $system ->
    [mac] { -brand-name } 使用这台 Mac 上的字体或你下载的 { -brand-name } 字体来显示这些文字。
   *[other] { -brand-name } 使用这台电脑上的字体或你下载的 { -brand-name } 字体来显示这些文字。
}
languages-script-tamil = 泰米尔文
languages-script-japanese = 日文
languages-script-simplified-chinese = 简体中文
languages-script-traditional-chinese = 繁体中文
languages-script-korean = 韩文
languages-font-system = 系统字体 · { $name }
languages-font-readwyn = { -brand-name } 字体
languages-font-none = { $system ->
    [mac] 这台 Mac 上没有字体
   *[other] 这台电脑上没有字体
}
languages-download = 下载 · { $size }
languages-cancel = 取消
languages-retry = 重试
languages-use-readwyn = { -brand-name } 字体
languages-use-system = 系统字体
languages-remove = 移除
languages-remove-title = 要移除{ $script }字体吗？
languages-remove-message = { $system ->
    [mac] { -brand-name } 的语言是{ $language }，而这台 Mac 上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用英语。
   *[other] { -brand-name } 的语言是{ $language }，而这台电脑上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用英语。
}
languages-remove-message-next = { $system ->
    [mac] { -brand-name } 的语言是{ $language }，而这台 Mac 上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用{ $next }。
   *[other] { -brand-name } 的语言是{ $language }，而这台电脑上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用{ $next }。
}
languages-font-ready-spoken = { $script }字体已下载。
languages-font-progress-spoken = { $script }字体，百分之 { $percent }

languages-offer = { -brand-name } 现已支持{ $language }。请下载{ $script }字体（{ $size }）。
languages-offer-download = 下载
languages-offer-not-now = 暂不
languages-offer-downloading = 正在下载{ $script }字体 · { $progress }
languages-offer-ready = { $script }字体已就绪。
languages-offer-restart = 以{ $language }重新启动
languages-offer-retry = 重试

languages-reader-offer = 这本书使用{ $script }。下载{ $script }字体（{ $size }）即可阅读。
languages-reader-download = 下载
languages-reader-not-now = 暂不
languages-reader-downloading = 正在下载{ $script }字体 · { $progress }
languages-reader-retry = 重试
languages-not-loaded = 无法加载语言。{ $reason }
languages-font-not-downloaded = 语言的字体未能下载。{ $reason }
