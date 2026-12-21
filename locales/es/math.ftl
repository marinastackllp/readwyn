## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = la fracción
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = sobre
math-end-fraction = fin de la fracción

# The numerators of common fractions.
math-one = una
math-two = dos
math-three = tres
math-four = cuatro
math-five = cinco
math-six = seis
math-seven = siete
math-eight = ocho
math-nine = nueve

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = mitad
math-halves = medios
math-third = tercera parte
math-thirds = tercios
math-quarter = cuarta parte
math-quarters = cuartos
math-fifth = quinta
math-fifths = quintos
math-sixth = sexta
math-sixths = sextos
math-seventh = séptima
math-sevenths = séptimos
math-eighth = octava
math-eighths = octavos
math-ninth = novena
math-ninths = novenos
math-tenth = décima
math-tenths = décimos

# Ordinals of roots and powers.
math-fourth = cuarta

# Scripts.
math-squared = al cuadrado
math-cubed = al cubo
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = a la
math-ordinal-power = potencia
math-to-the-power = elevado a la potencia
math-end-power = fin de la potencia
math-sub = subíndice
math-with-subscript = con subíndice
math-end-subscript = fin del subíndice
math-left-sub = subíndice izquierdo
math-left-super = superíndice izquierdo
math-prime = prima
math-double-prime = doble prima
math-triple-prime = triple prima
math-degrees = grados
math-quantity = la expresión
math-end-quantity = fin de la expresión
# The base of a logarithm: "log base 2 of x".
math-base = en base

# Roots.
math-square-root-of = raíz cuadrada de
math-cube-root-of = raíz cúbica de
math-ordinal-root-of = raíz de
math-index-root-of = raíz { $number }-ésima de
math-root-with-index = la raíz de índice
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = inicio
math-end-root = fin de la raíz

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = con
math-below = debajo
math-above = encima
math-hat = circunflejo
math-bar = barra
math-vector = vector
math-tilde = tilde
math-dot = punto
math-double-dot = doble punto
math-check = carón
math-breve = breve
math-underline = subrayado

# Large operators and limits.
math-sum = suma
math-product = producto
math-coproduct = coproducto
math-integral = integral
math-double-integral = integral doble
math-triple-integral = integral triple
math-contour-integral = integral de contorno
math-big-union = unión
math-big-intersection = intersección
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = desde
math-to = hasta
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = sobre
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = de
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = cuando

# Functions.
math-sine = seno
math-cosine = coseno
math-tangent = tangente
math-cotangent = cotangente
math-secant = secante
math-cosecant = cosecante
math-arc-sine = arcoseno
math-arc-cosine = arcocoseno
math-arc-tangent = arcotangente
math-hyperbolic-sine = seno hiperbólico
math-hyperbolic-cosine = coseno hiperbólico
math-hyperbolic-tangent = tangente hiperbólica
math-log = logaritmo
math-natural-log = logaritmo natural
math-exponential = exponencial
math-limit = límite
math-maximum = máximo
math-minimum = mínimo
math-supremum = supremo
math-infimum = ínfimo
math-determinant = determinante
math-gcd = máximo común divisor
math-lcm = mínimo común múltiplo
math-mod = módulo

# Fences.
math-open-paren = abre paréntesis
math-close-paren = cierra paréntesis
math-open-bracket = abre corchete
math-close-bracket = cierra corchete
math-open-brace = abre llave
math-close-brace = cierra llave
math-open-angle = abre paréntesis angular
math-close-angle = cierra paréntesis angular
math-vertical-bar = barra vertical
math-double-vertical-bar = doble barra vertical
math-absolute-value-of = valor absoluto de
math-end-absolute-value = fin del valor absoluto
math-norm-of = norma de
math-end-norm = fin de la norma
math-floor-of = parte entera inferior de
math-end-floor = fin de la parte entera inferior
math-ceiling-of = parte entera superior de
math-end-ceiling = fin de la parte entera superior

# Tables.
math-matrix = la matriz de { $rows } por { $columns }
math-end-matrix = fin de la matriz
math-determinant-size = el determinante de { $rows } por { $columns }
math-end-determinant = fin del determinante
math-table = la tabla de { $rows } por { $columns }
math-end-table = fin de la tabla
math-row = fila { $number }

# Operators.
math-plus = más
math-minus = menos
math-times = por
math-divided-by = dividido entre
math-plus-or-minus = más o menos
math-minus-or-plus = menos o más
math-factorial = factorial
math-percent = por ciento
math-composed-with = compuesta con
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = y
math-or = o
math-not = no
math-union = unión
math-intersection = intersección
math-set-minus = sin
math-direct-sum = suma directa
math-tensor-product = producto tensorial
math-ellipsis = puntos suspensivos

# Relations.
math-equals = igual a
math-not-equal = es distinto de
math-less-than = es menor que
math-greater-than = es mayor que
math-less-or-equal = es menor o igual que
math-greater-or-equal = es mayor o igual que
math-much-less = es mucho menor que
math-much-greater = es mucho mayor que
math-approximately = es aproximadamente igual a
math-equivalent = es equivalente a
math-similar = es semejante a
math-congruent = es congruente con
math-proportional = es proporcional a
math-defined-as = se define como
math-element-of = pertenece a
math-not-element-of = no pertenece a
math-contains = contiene
math-subset-of = es subconjunto de
math-subset-or-equal = es subconjunto de o igual a
math-superset-of = es superconjunto de
math-superset-or-equal = es superconjunto de o igual a
math-divides = divide a
math-perpendicular = es perpendicular a
math-parallel = es paralelo a

# Arrows and logic.
math-goes-to = tiende a
math-maps-to = se aplica en
math-left-arrow = flecha izquierda
math-up-arrow = flecha arriba
math-down-arrow = flecha abajo
math-implies = implica
math-implied-by = es implicado por
math-if-and-only-if = si y solo si
math-for-all = para todo
math-exists = existe
math-therefore = por lo tanto
math-because = porque

# Symbols.
math-infinity = infinito
math-partial = parcial
math-del = nabla
math-empty-set = el conjunto vacío
math-angle = ángulo
math-aleph = álef
math-h-bar = h barra
math-ell = ele caligráfica

# Letters.
math-capital = { $letter } mayúscula
math-double-struck = { $letter } de doble trazo
math-alpha = alfa
math-beta = beta
math-gamma = gamma
math-delta = delta
math-epsilon = épsilon
math-zeta = zeta
math-eta = eta
math-theta = theta
math-iota = iota
math-kappa = kappa
math-lambda = lambda
math-mu = mu
math-nu = nu
math-xi = xi
math-omicron = ómicron
math-pi = pi
math-rho = ro
math-sigma = sigma
math-tau = tau
math-upsilon = ípsilon
math-phi = fi
math-chi = ji
math-psi = psi
math-omega = omega

# Enclosures.
math-crossed-out = tachado
math-end-crossed-out = fin del tachado

# The roles of the parts, for navigation.
math-role-math = matemáticas
math-role-row = grupo
math-role-identifier = identificador
math-role-number = número
math-role-operator = operador
math-role-text = texto
math-role-fraction = fracción
math-role-numerator = numerador
math-role-denominator = denominador
math-role-square-root = raíz cuadrada
math-role-root = raíz
math-role-radicand = bajo la raíz
math-role-index = índice
math-role-scripted = con índices
# The base of a part with scripts: x in "x squared".
math-role-base = base
math-role-subscript = subíndice
math-role-superscript = superíndice
math-role-underscript = debajo
math-role-overscript = encima
math-role-pre-subscript = subíndice izquierdo
math-role-pre-superscript = superíndice izquierdo
math-role-fenced = grupo entre delimitadores
math-role-table = tabla
math-role-table-row = fila
math-role-table-cell = celda
math-role-enclosed = encerrado

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = el marcado no tiene ningún elemento math
math-error-malformed = el marcado de la fórmula está dañado
math-error-too-deep = la fórmula tiene demasiados niveles anidados
math-error-too-large = la fórmula es demasiado grande
