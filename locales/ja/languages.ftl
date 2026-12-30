languages-section = 言語
languages-choice = 言語
languages-same-as-system = { $system ->
    [mac] Macと同じ
   *[other] システムと同じ
}
languages-system-now = 現在は{ $language }
languages-choice-note = { -brand-name }は次回の起動時に新しい言語に切り替わります。
languages-restart = 今すぐ再起動
languages-needs-font = フォントが必要 · { $size }
languages-font-downloading = フォントをダウンロード中 · { $progress }

languages-fonts = 言語用のフォント
languages-fonts-note = { $system ->
    [mac] { -brand-name }は、これらの言語の文字をこのMacのフォント、またはダウンロードした{ -brand-name }フォントで表示します。
   *[other] { -brand-name }は、これらの言語の文字をこのコンピューターのフォント、またはダウンロードした{ -brand-name }フォントで表示します。
}
languages-script-tamil = タミル語
languages-script-japanese = 日本語
languages-script-simplified-chinese = 簡体字中国語
languages-script-traditional-chinese = 繁体字中国語
languages-script-korean = 韓国語
languages-font-system = システムフォント · { $name }
languages-font-readwyn = { -brand-name }フォント
languages-font-none = { $system ->
    [mac] このMacにはフォントがありません
   *[other] このコンピューターにはフォントがありません
}
languages-download = ダウンロード · { $size }
languages-cancel = キャンセル
languages-retry = 再試行
languages-use-readwyn = { -brand-name }フォント
languages-use-system = システムフォント
languages-remove = 削除
languages-remove-title = { $script }フォントを削除しますか？
languages-remove-message = { $system ->
    [mac] { -brand-name }は{ $language }で表示されていて、このMacにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は英語で起動します。
   *[other] { -brand-name }は{ $language }で表示されていて、このコンピューターにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は英語で起動します。
}
languages-remove-message-next = { $system ->
    [mac] { -brand-name }は{ $language }で表示されていて、このMacにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は{ $next }で起動します。
   *[other] { -brand-name }は{ $language }で表示されていて、このコンピューターにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は{ $next }で起動します。
}
languages-font-ready-spoken = { $script }フォントをダウンロードしました。
languages-font-progress-spoken = { $script }フォント、{ $percent }パーセント

languages-offer = { -brand-name }は{ $language }で利用できます。{ $script }フォント（{ $size }）をダウンロードしてください。
languages-offer-download = ダウンロード
languages-offer-not-now = 今はしない
languages-offer-downloading = { $script }フォントをダウンロード中 · { $progress }
languages-offer-ready = { $script }フォントの準備ができました。
languages-offer-restart = { $language }で再起動
languages-offer-retry = 再試行

languages-reader-offer = この本は{ $script }で書かれています。読むには{ $script }フォント（{ $size }）をダウンロードしてください。
languages-reader-download = ダウンロード
languages-reader-not-now = 今はしない
languages-reader-downloading = { $script }フォントをダウンロード中 · { $progress }
languages-reader-retry = 再試行
languages-not-loaded = 言語を読み込めませんでした。{ $reason }
languages-font-not-downloaded = 言語のフォントはダウンロードされませんでした。{ $reason }
