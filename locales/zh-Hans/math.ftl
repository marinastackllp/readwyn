## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = 分数
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = 除以
math-end-fraction = 分数结束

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
math-to-the = 的
math-ordinal-power = 次方
math-to-the-power = 的指数为
math-end-power = 指数结束
math-sub = 下标
math-with-subscript = 下标为
math-end-subscript = 下标结束
math-left-sub = 左下标
math-left-super = 左上标
math-prime = 撇
math-double-prime = 双撇
math-triple-prime = 三撇
math-degrees = 度
math-quantity = 整体
math-end-quantity = 整体结束
# The base of a logarithm: "log base 2 of x".
math-base = 底数为

# Roots.
math-square-root-of = 根号下
math-cube-root-of = 三次根号下
math-ordinal-root-of = 次根号下
math-index-root-of = { $number } 次根号下
math-root-with-index = 根式，根指数为
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = 整个
math-end-root = 根号结束

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = 带
math-below = 在下方
math-above = 在上方
math-hat = 帽
math-bar = 拔
math-vector = 向量
math-tilde = 波浪
math-dot = 点
math-double-dot = 双点
math-check = 倒帽
math-breve = 短音符
math-underline = 下划线

# Large operators and limits.
math-sum = 求和
math-product = 连乘
math-coproduct = 余积
math-integral = 积分
math-double-integral = 二重积分
math-triple-integral = 三重积分
math-contour-integral = 环路积分
math-big-union = 并集
math-big-intersection = 交集
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = 从
math-to = 到
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = 范围为
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = 作用于
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = 当

# Functions.
math-sine = 正弦
math-cosine = 余弦
math-tangent = 正切
math-cotangent = 余切
math-secant = 正割
math-cosecant = 余割
math-arc-sine = 反正弦
math-arc-cosine = 反余弦
math-arc-tangent = 反正切
math-hyperbolic-sine = 双曲正弦
math-hyperbolic-cosine = 双曲余弦
math-hyperbolic-tangent = 双曲正切
math-log = 对数
math-natural-log = 自然对数
math-exponential = 指数函数
math-limit = 极限
math-maximum = 最大值
math-minimum = 最小值
math-supremum = 上确界
math-infimum = 下确界
math-determinant = 行列式
math-gcd = 最大公约数
math-lcm = 最小公倍数
math-mod = 模

# Fences.
math-open-paren = 左括号
math-close-paren = 右括号
math-open-bracket = 左方括号
math-close-bracket = 右方括号
math-open-brace = 左花括号
math-close-brace = 右花括号
math-open-angle = 左尖括号
math-close-angle = 右尖括号
math-vertical-bar = 竖线
math-double-vertical-bar = 双竖线
math-absolute-value-of = 绝对值
math-end-absolute-value = 绝对值结束
math-norm-of = 范数
math-end-norm = 范数结束
math-floor-of = 向下取整
math-end-floor = 向下取整结束
math-ceiling-of = 向上取整
math-end-ceiling = 向上取整结束

# Tables.
math-matrix = { $rows } 行 { $columns } 列矩阵
math-end-matrix = 矩阵结束
math-determinant-size = { $rows } 行 { $columns } 列行列式
math-end-determinant = 行列式结束
math-table = { $rows } 行 { $columns } 列表格
math-end-table = 表格结束
math-row = 第 { $number } 行

# Operators.
math-plus = 加
math-minus = 减
math-times = 乘
math-divided-by = 除以
math-plus-or-minus = 正负
math-minus-or-plus = 负正
math-factorial = 的阶乘
math-percent = 百分号
math-composed-with = 复合
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = 与
math-or = 或
math-not = 非
math-union = 并
math-intersection = 交
math-set-minus = 差
math-direct-sum = 直和
math-tensor-product = 张量积
math-ellipsis = 省略号

# Relations.
math-equals = 等于
math-not-equal = 不等于
math-less-than = 小于
math-greater-than = 大于
math-less-or-equal = 小于等于
math-greater-or-equal = 大于等于
math-much-less = 远小于
math-much-greater = 远大于
math-approximately = 约等于
math-equivalent = 恒等于
math-similar = 相似于
math-congruent = 全等于
math-proportional = 正比于
math-defined-as = 定义为
math-element-of = 属于
math-not-element-of = 不属于
math-contains = 含有
math-subset-of = 真包含于
math-subset-or-equal = 包含于
math-superset-of = 真包含
math-superset-or-equal = 包含
math-divides = 整除
math-perpendicular = 垂直于
math-parallel = 平行于

# Arrows and logic.
math-goes-to = 趋于
math-maps-to = 映射到
math-left-arrow = 左箭头
math-up-arrow = 上箭头
math-down-arrow = 下箭头
math-implies = 推出
math-implied-by = 蕴含于
math-if-and-only-if = 当且仅当
math-for-all = 对任意
math-exists = 存在
math-therefore = 所以
math-because = 因为

# Symbols.
math-infinity = 无穷大
math-partial = 偏
math-del = 倒三角
math-empty-set = 空集
math-angle = 角
math-aleph = 阿列夫
math-h-bar = h 拔
math-ell = 花体 l

# Letters.
math-capital = 大写 { $letter }
math-double-struck = 空心 { $letter }
math-alpha = 阿尔法
math-beta = 贝塔
math-gamma = 伽马
math-delta = 德尔塔
math-epsilon = 艾普西隆
math-zeta = 泽塔
math-eta = 伊塔
math-theta = 西塔
math-iota = 约塔
math-kappa = 卡帕
math-lambda = 兰姆达
math-mu = 缪
math-nu = 纽
math-xi = 克西
math-omicron = 奥密克戎
math-pi = 派
math-rho = 柔
math-sigma = 西格玛
math-tau = 陶
math-upsilon = 宇普西隆
math-phi = 斐
math-chi = 希
math-psi = 普西
math-omega = 欧米伽

# Enclosures.
math-crossed-out = 划掉
math-end-crossed-out = 划掉结束

# The roles of the parts, for navigation.
math-role-math = 公式
math-role-row = 组
math-role-identifier = 标识符
math-role-number = 数字
math-role-operator = 运算符
math-role-text = 文本
math-role-fraction = 分数
math-role-numerator = 分子
math-role-denominator = 分母
math-role-square-root = 平方根
math-role-root = 根式
math-role-radicand = 被开方数
math-role-index = 根指数
math-role-scripted = 带上下标
# The base of a part with scripts: x in "x squared".
math-role-base = 底数
math-role-subscript = 下标
math-role-superscript = 上标
math-role-underscript = 下方
math-role-overscript = 上方
math-role-pre-subscript = 左下标
math-role-pre-superscript = 左上标
math-role-fenced = 括号组
math-role-table = 表格
math-role-table-row = 行
math-role-table-cell = 单元格
math-role-enclosed = 包围

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = 标记中没有 math 元素
math-error-malformed = 公式的标记已损坏
math-error-too-deep = 公式嵌套过深
math-error-too-large = 公式过大
