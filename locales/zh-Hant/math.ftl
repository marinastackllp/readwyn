## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = 分數
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = 除以
math-end-fraction = 分數結束

# The numerators of common fractions.
math-one = 一除以
math-two = 二除以
math-three = 三除以
math-four = 四除以
math-five = 五除以
math-six = 六除以
math-seven = 七除以
math-eight = 八除以
math-nine = 九除以

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = 二
math-halves = 二
math-third = 三
math-thirds = 三
math-quarter = 四
math-quarters = 四
math-fifth = 五
math-fifths = 五
math-sixth = 六
math-sixths = 六
math-seventh = 七
math-sevenths = 七
math-eighth = 八
math-eighths = 八
math-ninth = 九
math-ninths = 九
math-tenth = 十
math-tenths = 十

# Ordinals of roots and powers.
math-fourth = 四

# Scripts.
math-squared = 的平方
math-cubed = 的立方
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = 的指數為
math-ordinal-power = 次方
math-to-the-power = 的指數為
math-end-power = 指數結束
math-sub = 下標
math-with-subscript = 下標為
math-end-subscript = 下標結束
math-left-sub = 左下標
math-left-super = 左上標
math-prime = 撇
math-double-prime = 雙撇
math-triple-prime = 三撇
math-degrees = 度
math-quantity = 整體
math-end-quantity = 整體結束
# The base of a logarithm: "log base 2 of x".
math-base = 底數為

# Roots.
math-square-root-of = 根號
math-cube-root-of = 三次根號
math-ordinal-root-of = 次根號
math-index-root-of = { $number } 次根號
math-root-with-index = 根式，根指數為
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = 整個
math-end-root = 根號結束

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = 帶有
math-below = 在下方
math-above = 在上方
math-hat = 帽
math-bar = 槓
math-vector = 向量
math-tilde = 波浪
math-dot = 點
math-double-dot = 雙點
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = 倒帽
math-breve = 短音符
math-underline = 底線

# Large operators and limits.
math-sum = 總和
math-product = 連乘積
math-coproduct = 餘積
math-integral = 積分
math-double-integral = 二重積分
math-triple-integral = 三重積分
math-contour-integral = 環路積分
math-big-union = 聯集
math-big-intersection = 交集
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = 從
math-to = 到
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = 範圍為
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = 作用於
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = 當

# Functions.
math-sine = 正弦
math-cosine = 餘弦
math-tangent = 正切
math-cotangent = 餘切
math-secant = 正割
math-cosecant = 餘割
math-arc-sine = 反正弦
math-arc-cosine = 反餘弦
math-arc-tangent = 反正切
math-hyperbolic-sine = 雙曲正弦
math-hyperbolic-cosine = 雙曲餘弦
math-hyperbolic-tangent = 雙曲正切
math-log = 對數
math-natural-log = 自然對數
math-exponential = 指數函數
math-limit = 極限
math-maximum = 最大值
math-minimum = 最小值
math-supremum = 上確界
math-infimum = 下確界
math-determinant = 行列式
math-gcd = 最大公因數
math-lcm = 最小公倍數
math-mod = 模

# Fences.
math-open-paren = 左括號
math-close-paren = 右括號
math-open-bracket = 左方括號
math-close-bracket = 右方括號
math-open-brace = 左大括號
math-close-brace = 右大括號
math-open-angle = 左角括號
math-close-angle = 右角括號
math-vertical-bar = 垂直線
math-double-vertical-bar = 雙垂直線
math-absolute-value-of = 絕對值
math-end-absolute-value = 絕對值結束
math-norm-of = 範數
math-end-norm = 範數結束
math-floor-of = 向下取整
math-end-floor = 向下取整結束
math-ceiling-of = 向上取整
math-end-ceiling = 向上取整結束

# Tables.
math-matrix = { $rows } 列 { $columns } 行矩陣
math-end-matrix = 矩陣結束
math-determinant-size = { $rows } 列 { $columns } 行的行列式
math-end-determinant = 行列式結束
math-table = { $rows } 列 { $columns } 行表格
math-end-table = 表格結束
math-row = 第 { $number } 列

# Operators.
math-plus = 加
math-minus = 減
math-times = 乘
math-divided-by = 除以
math-plus-or-minus = 正負
math-minus-or-plus = 負正
math-factorial = 階乘
math-percent = 百分號
math-composed-with = 合成
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = 且
math-or = 或
math-not = 非
math-union = 聯集
math-intersection = 交集
math-set-minus = 差集
math-direct-sum = 直和
math-tensor-product = 張量積
math-ellipsis = 省略號

# Relations.
math-equals = 等於
math-not-equal = 不等於
math-less-than = 小於
math-greater-than = 大於
math-less-or-equal = 小於或等於
math-greater-or-equal = 大於或等於
math-much-less = 遠小於
math-much-greater = 遠大於
math-approximately = 約等於
math-equivalent = 等價於
math-similar = 相似於
math-congruent = 全等於
math-proportional = 正比於
math-defined-as = 定義為
math-element-of = 屬於
math-not-element-of = 不屬於
math-contains = 含有
math-subset-of = 包含於
math-subset-or-equal = 包含於或等於
math-superset-of = 包含
math-superset-or-equal = 包含或等於
math-divides = 整除
math-perpendicular = 垂直於
math-parallel = 平行於

# Arrows and logic.
math-goes-to = 趨近於
math-maps-to = 映射到
math-left-arrow = 左箭頭
math-up-arrow = 上箭頭
math-down-arrow = 下箭頭
math-implies = 蘊含
math-implied-by = 被蘊含於
math-if-and-only-if = 若且唯若
math-for-all = 對所有
math-exists = 存在
math-therefore = 所以
math-because = 因為

# Symbols.
math-infinity = 無限大
math-partial = 偏
math-del = 倒三角
math-empty-set = 空集合
math-angle = 角
math-aleph = 阿列夫
math-h-bar = h 槓
math-ell = 草寫 l

# Letters.
math-capital = 大寫 { $letter }
math-double-struck = 雙線 { $letter }
math-alpha = 阿法
math-beta = 貝塔
math-gamma = 伽瑪
math-delta = 德爾塔
math-epsilon = 艾普西隆
math-zeta = 截塔
math-eta = 伊塔
math-theta = 西塔
math-iota = 約塔
math-kappa = 卡帕
math-lambda = 拉姆達
math-mu = 謬
math-nu = 紐
math-xi = 克西
math-omicron = 奧米克戎
math-pi = 派
math-rho = 柔
math-sigma = 西格瑪
math-tau = 陶
math-upsilon = 宇普西隆
math-phi = 斐
math-chi = 凱
math-psi = 普西
math-omega = 歐米茄

# Enclosures.
math-crossed-out = 劃掉
math-end-crossed-out = 劃掉結束

# The roles of the parts, for navigation.
math-role-math = 數學式
math-role-row = 群組
math-role-identifier = 識別字
math-role-number = 數字
math-role-operator = 運算子
math-role-text = 文字
math-role-fraction = 分數
math-role-numerator = 分子
math-role-denominator = 分母
math-role-square-root = 平方根
math-role-root = 根式
math-role-radicand = 根號內
math-role-index = 根指數
math-role-scripted = 帶有上下標
# The base of a part with scripts: x in "x squared".
math-role-base = 底
math-role-subscript = 下標
math-role-superscript = 上標
math-role-underscript = 下方
math-role-overscript = 上方
math-role-pre-subscript = 左下標
math-role-pre-superscript = 左上標
math-role-fenced = 括號群組
math-role-table = 表格
math-role-table-row = 列
math-role-table-cell = 儲存格
math-role-enclosed = 外框

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = 標記中沒有 math 元素
math-error-malformed = 公式的標記已損毀
math-error-too-deep = 公式的巢狀層級太深
math-error-too-large = 公式太大
