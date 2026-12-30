smart-field-status = ステータス
smart-field-pages = ページ数
smart-field-language = 言語
smart-field-author = 著者
smart-field-genre = ジャンル
smart-field-rating = 評価
smart-field-last-read = 最後に読んだ日
smart-field-date-added = 追加日
smart-field-tag = タグ
smart-field-shelf = 本棚
smart-field-series = シリーズ
smart-field-format = 形式
smart-condition-is = が次と一致
smart-condition-is-not = が次と一致しない
smart-condition-contains = が次を含む
smart-condition-is-under = が次より小さい
smart-condition-is-over = が次より大きい
smart-condition-in-last-days = が次の期間内
smart-condition-not-in-last-days = が次の期間外
smart-condition-not-rated = が未設定
smart-condition-never = がない

smart-title-new = 新規スマート本棚
smart-title-edit = スマート本棚を編集
smart-sheet-line = 本はこの本棚に自動で追加され、自動で取り除かれます。
smart-title-shelf = 本棚を編集
smart-sheet-line-hand = この本棚の本は、手動で追加したものです。
smart-name = 名前
smart-name-placeholder = 本棚の名前を入力
smart-name-taken = この名前の本棚がすでにあります。別の名前を入力してください。
smart-matching-before = 次のルールの
smart-matching-after = に一致する本
smart-match-all = すべて
smart-match-any = いずれか
smart-matching-spoken = 次のルールの{ $matching ->
    [all] すべて
    [any] いずれか
   *[other] { $matching }
}に一致する本
smart-rule-field-spoken = ルール{ $number }、フィールド：{ $value }
smart-rule-condition-spoken = ルール{ $number }、条件：{ $value }
smart-rule-value-spoken = ルール{ $number }、値：{ $value }
smart-choice-description = 選択肢のメニューを開きます
smart-rule-value-field-spoken = ルール{ $number }、値
smart-remove-rule-spoken = ルール{ $number }を取り除く
smart-add-rule = ルールを追加
smart-rule-unknown = このルールは新しいバージョンの{ -brand-name }で作成されました。ここではどの本にも一致しません。
smart-rule-days-unit = { $count ->
   *[other] 日
}
smart-value-none = まだありません
smart-no-status = ステータスなし
smart-placeholder-days = 数値
smart-placeholder-pages = ページ数
smart-placeholder-status = ステータスを選択
smart-placeholder-language = 言語を選択
smart-placeholder-genre = ジャンルを選択
smart-placeholder-rating = 評価を選択
smart-placeholder-shelf = 本棚を選択
smart-placeholder-format = 形式を選択
smart-placeholder-author = 名前
smart-placeholder-tag = タグ
smart-placeholder-series = シリーズ
smart-rating-stars = { $count ->
   *[other] 星{ $stars }
}
smart-rating-stars-half = { $whole ->
   *[other] 星{ $stars }
}
smart-save = 保存
smart-create = 本棚を作成
smart-cancel = キャンセル
smart-delete = 本棚を削除…

smart-panel-no-rules = ルールがまだありません
smart-panel-no-rules-line = ルールを追加すると、一致する本が表示されます。
smart-panel-none-complete = 入力が完了したルールがまだありません
smart-panel-none-complete-line = ルールの入力を完了すると、一致する本が表示されます。
smart-panel-counting = 集計中…
smart-panel-failed = 現在、本を集計できません。
smart-panel-failed-line = しばらくしてから、もう一度お試しください。
smart-panel-no-match = 一致する本はありません
smart-panel-match = { $count ->
   *[other] { $shown }冊が一致
}
smart-panel-not-complete = { $count ->
   *[other] { $count }個のルールの入力が完了していません。まだ適用されません。
}
smart-panel-finishing-leaves = 読み終えた本は、この本棚から外れます。
smart-no-match = 本は、ルールに一致するとすぐにこの本棚に追加されます。
smart-no-match-unknown = { $system ->
    [mac] この本棚には、すべてのルールに一致する本だけが入りますが、このMacでは読み取れないルールがあります。{ -brand-name }をアップデートするか、ルールを変更してください。
   *[other] この本棚には、すべてのルールに一致する本だけが入りますが、このコンピューターでは読み取れないルールがあります。{ -brand-name }をアップデートするか、ルールを変更してください。
}

smart-delete-title = 「{ $name }」を削除しますか？
smart-delete-message = { $count ->
    [0] 本はライブラリに残ります。
   *[other] { $shown }冊の本はライブラリに残ります。
}{ $system ->
    [mac] すべてのMacから、この本棚だけが削除されます。
   *[other] すべてのコンピューターから、この本棚だけが削除されます。
}この操作は元に戻せません。
smart-delete-hand-message = { $system ->
    [mac] すべてのMacで、
   *[other] すべてのコンピューターで、
}{ $count ->
    [0] 本はライブラリに残り、この本棚から外れます。
   *[other] { $shown }冊の本はライブラリに残り、この本棚から外れます。
}この操作は元に戻せません。
smart-delete-confirm = 本棚を削除
smart-not-saved = 本棚は保存されませんでした。{ $reason }
smart-not-deleted = 本棚は削除されませんでした。{ $reason }
