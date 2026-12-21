## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = 分数
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = わる
math-end-fraction = 分数終わり

# The numerators of common fractions.
math-one = 1わる
math-two = 2わる
math-three = 3わる
math-four = 4わる
math-five = 5わる
math-six = 6わる
math-seven = 7わる
math-eight = 8わる
math-nine = 9わる

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = 2
math-halves = 2
math-third = 3
math-thirds = 3
math-quarter = 4
math-quarters = 4
math-fifth = 5
math-fifths = 5
math-sixth = 6
math-sixths = 6
math-seventh = 7
math-sevenths = 7
math-eighth = 8
math-eighths = 8
math-ninth = 9
math-ninths = 9
math-tenth = 10
math-tenths = 10

# Ordinals of roots and powers.
math-fourth = 4

# Scripts.
math-squared = の2乗
math-cubed = の3乗
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = の指数
math-ordinal-power = 乗
math-to-the-power = の累乗
math-end-power = 累乗終わり
math-sub = 下付き
math-with-subscript = の添字
math-end-subscript = 添字終わり
math-left-sub = 左下付き
math-left-super = 左上付き
math-prime = プライム
math-double-prime = ダブルプライム
math-triple-prime = トリプルプライム
math-degrees = 度
math-quantity = 全体
math-end-quantity = 全体終わり
# The base of a logarithm: "log base 2 of x".
math-base = 底

# Roots.
math-square-root-of = ルート
math-cube-root-of = 3乗根
math-ordinal-root-of = 乗根
math-index-root-of = { $number }乗根
math-root-with-index = 累乗根、根指数
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = { "" }
math-end-root = ルート終わり

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = と
math-below = が下
math-above = が上
math-hat = ハット
math-bar = バー
math-vector = ベクトル
math-tilde = チルダ
math-dot = ドット
math-double-dot = ダブルドット
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = チェック
math-breve = ブレーヴェ
math-underline = 下線

# Large operators and limits.
math-sum = 総和
math-product = 総乗
math-coproduct = 余積
math-integral = 積分
math-double-integral = 二重積分
math-triple-integral = 三重積分
math-contour-integral = 周回積分
math-big-union = 和集合
math-big-intersection = 共通部分
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = 下端
math-to = 上端
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = 範囲
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = 、
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = ただし

# Functions.
math-sine = サイン
math-cosine = コサイン
math-tangent = タンジェント
math-cotangent = コタンジェント
math-secant = セカント
math-cosecant = コセカント
math-arc-sine = アークサイン
math-arc-cosine = アークコサイン
math-arc-tangent = アークタンジェント
math-hyperbolic-sine = ハイパボリックサイン
math-hyperbolic-cosine = ハイパボリックコサイン
math-hyperbolic-tangent = ハイパボリックタンジェント
math-log = ログ
math-natural-log = 自然対数
math-exponential = 指数関数
math-limit = 極限
math-maximum = 最大値
math-minimum = 最小値
math-supremum = 上限
math-infimum = 下限
math-determinant = 行列式
math-gcd = 最大公約数
math-lcm = 最小公倍数
math-mod = モッド

# Fences.
math-open-paren = かっこ
math-close-paren = かっことじ
math-open-bracket = 角かっこ
math-close-bracket = 角かっことじ
math-open-brace = 波かっこ
math-close-brace = 波かっことじ
math-open-angle = 山かっこ
math-close-angle = 山かっことじ
math-vertical-bar = 縦線
math-double-vertical-bar = 二重縦線
math-absolute-value-of = 絶対値
math-end-absolute-value = 絶対値終わり
math-norm-of = ノルム
math-end-norm = ノルム終わり
math-floor-of = 床関数
math-end-floor = 床関数終わり
math-ceiling-of = 天井関数
math-end-ceiling = 天井関数終わり

# Tables.
math-matrix = { $rows }行{ $columns }列の行列
math-end-matrix = 行列終わり
math-determinant-size = { $rows }行{ $columns }列の行列式
math-end-determinant = 行列式終わり
math-table = { $rows }行{ $columns }列の表
math-end-table = 表終わり
math-row = { $number }行目

# Operators.
math-plus = プラス
math-minus = マイナス
math-times = かける
math-divided-by = わる
math-plus-or-minus = プラスマイナス
math-minus-or-plus = マイナスプラス
math-factorial = の階乗
math-percent = パーセント
math-composed-with = 合成
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = かつ
math-or = または
math-not = 否定
math-union = 和集合
math-intersection = 共通部分
math-set-minus = 差集合
math-direct-sum = 直和
math-tensor-product = テンソル積
math-ellipsis = てんてんてん

# Relations.
math-equals = イコール
math-not-equal = ノットイコール
math-less-than = 小なり
math-greater-than = 大なり
math-less-or-equal = 小なりイコール
math-greater-or-equal = 大なりイコール
math-much-less = は次よりはるかに小さい
math-much-greater = は次よりはるかに大きい
math-approximately = ニアリーイコール
math-equivalent = は次と同値
math-similar = は次と相似
math-congruent = は次と合同
math-proportional = は次に比例
math-defined-as = は次で定義される
math-element-of = は次の要素
math-not-element-of = は次の要素ではない
math-contains = は次を含む
math-subset-of = は次の部分集合
math-subset-or-equal = は次の部分集合または次と等しい
math-superset-of = は次の上位集合
math-superset-or-equal = は次の上位集合または次と等しい
math-divides = は次を割り切る
math-perpendicular = は次に垂直
math-parallel = は次に平行

# Arrows and logic.
math-goes-to = 矢印
math-maps-to = は次に写る
math-left-arrow = 左矢印
math-up-arrow = 上矢印
math-down-arrow = 下矢印
math-implies = ならば
math-implied-by = は次から導かれる
math-if-and-only-if = のとき、かつそのときに限り
math-for-all = 任意の
math-exists = 存在する
math-therefore = ゆえに
math-because = なぜならば

# Symbols.
math-infinity = 無限大
math-partial = ラウンド
math-del = ナブラ
math-empty-set = 空集合
math-angle = 角
math-aleph = アレフ
math-h-bar = エイチバー
math-ell = 筆記体のエル

# Letters.
math-capital = 大文字の{ $letter }
math-double-struck = 黒板太字の{ $letter }
math-alpha = アルファ
math-beta = ベータ
math-gamma = ガンマ
math-delta = デルタ
math-epsilon = イプシロン
math-zeta = ゼータ
math-eta = イータ
math-theta = シータ
math-iota = イオタ
math-kappa = カッパ
math-lambda = ラムダ
math-mu = ミュー
math-nu = ニュー
math-xi = クシー
math-omicron = オミクロン
math-pi = パイ
math-rho = ロー
math-sigma = シグマ
math-tau = タウ
math-upsilon = ウプシロン
math-phi = ファイ
math-chi = カイ
math-psi = プサイ
math-omega = オメガ

# Enclosures.
math-crossed-out = 取り消し線
math-end-crossed-out = 取り消し線終わり

# The roles of the parts, for navigation.
math-role-math = 数式
math-role-row = グループ
math-role-identifier = 識別子
math-role-number = 数値
math-role-operator = 演算子
math-role-text = テキスト
math-role-fraction = 分数
math-role-numerator = 分子
math-role-denominator = 分母
math-role-square-root = 平方根
math-role-root = 累乗根
math-role-radicand = 根号の中
# The index of a root: the 3 of a cube root. Not a subscript.
math-role-index = 根指数
math-role-scripted = 添字付き
# The base of a part with scripts: x in "x squared".
math-role-base = 本体
math-role-subscript = 下付き文字
math-role-superscript = 上付き文字
math-role-underscript = 下
math-role-overscript = 上
math-role-pre-subscript = 左下付き文字
math-role-pre-superscript = 左上付き文字
math-role-fenced = かっこで囲まれたグループ
math-role-table = 表
math-role-table-row = 行
math-role-table-cell = セル
math-role-enclosed = 囲み

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = マークアップにmath要素がありません
math-error-malformed = 数式のマークアップが壊れています
math-error-too-deep = 数式の入れ子が深すぎます
math-error-too-large = 数式が大きすぎます
