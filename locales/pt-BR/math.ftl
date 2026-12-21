## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = a fração
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = sobre
math-end-fraction = fim da fração

# The numerators of common fractions.
math-one = um
math-two = dois
math-three = três
math-four = quatro
math-five = cinco
math-six = seis
math-seven = sete
math-eight = oito
math-nine = nove

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = meio
math-halves = meios
math-third = terço
math-thirds = terços
math-quarter = quarto
math-quarters = quartos
math-fifth = quinto
math-fifths = quintos
math-sixth = sexto
math-sixths = sextos
math-seventh = sétimo
math-sevenths = sétimos
math-eighth = oitavo
math-eighths = oitavos
math-ninth = nono
math-ninths = nonos
math-tenth = décimo
math-tenths = décimos

# Ordinals of roots and powers.
math-fourth = quarta

# Scripts.
math-squared = ao quadrado
math-cubed = ao cubo
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = elevado a
math-ordinal-power = potência
math-to-the-power = elevado à potência
math-end-power = fim da potência
math-sub = índice
math-with-subscript = com índice
math-end-subscript = fim do índice
math-left-sub = índice à esquerda
math-left-super = expoente à esquerda
math-prime = linha
math-double-prime = duas linhas
math-triple-prime = três linhas
math-degrees = graus
math-quantity = a quantidade
math-end-quantity = fim da quantidade
# The base of a logarithm: "log base 2 of x".
math-base = base

# Roots.
math-square-root-of = raiz quadrada de
math-cube-root-of = raiz cúbica de
math-ordinal-root-of = raiz de
math-index-root-of = raiz de índice { $number } de
math-root-with-index = a raiz com índice
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = a
math-end-root = fim da raiz

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = com
math-below = abaixo
math-above = acima
math-hat = chapéu
math-bar = barra
math-vector = vetor
math-tilde = til
math-dot = ponto
math-double-dot = dois pontos
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = caron
math-breve = breve
math-underline = sublinhado

# Large operators and limits.
math-sum = somatório
math-product = produtório
math-coproduct = coproduto
math-integral = integral
math-double-integral = integral dupla
math-triple-integral = integral tripla
math-contour-integral = integral de contorno
math-big-union = união
math-big-intersection = interseção
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = de
math-to = até
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = sobre
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = de
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = quando

# Functions.
math-sine = seno
math-cosine = cosseno
math-tangent = tangente
math-cotangent = cotangente
math-secant = secante
math-cosecant = cossecante
math-arc-sine = arco seno
math-arc-cosine = arco cosseno
math-arc-tangent = arco tangente
math-hyperbolic-sine = seno hiperbólico
math-hyperbolic-cosine = cosseno hiperbólico
math-hyperbolic-tangent = tangente hiperbólica
math-log = log
math-natural-log = logaritmo natural
math-exponential = exponencial
math-limit = limite
math-maximum = máximo
math-minimum = mínimo
math-supremum = supremo
math-infimum = ínfimo
math-determinant = determinante
math-gcd = máximo divisor comum
math-lcm = mínimo múltiplo comum
math-mod = mod

# Fences.
math-open-paren = abre parêntese
math-close-paren = fecha parêntese
math-open-bracket = abre colchete
math-close-bracket = fecha colchete
math-open-brace = abre chave
math-close-brace = fecha chave
math-open-angle = abre colchete angular
math-close-angle = fecha colchete angular
math-vertical-bar = barra vertical
math-double-vertical-bar = barra vertical dupla
math-absolute-value-of = função módulo de
math-end-absolute-value = fim do módulo
math-norm-of = norma de
math-end-norm = fim da norma
math-floor-of = função piso de
math-end-floor = fim do piso
math-ceiling-of = função teto de
math-end-ceiling = fim do teto

# Tables.
math-matrix = a matriz { $rows } por { $columns }
math-end-matrix = fim da matriz
math-determinant-size = o determinante { $rows } por { $columns }
math-end-determinant = fim do determinante
math-table = a tabela { $rows } por { $columns }
math-end-table = fim da tabela
math-row = linha { $number }

# Operators.
math-plus = mais
math-minus = menos
math-times = vezes
math-divided-by = dividido por
math-plus-or-minus = mais ou menos
math-minus-or-plus = menos ou mais
math-factorial = fatorial
math-percent = por cento
math-composed-with = composta com
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = e
math-or = ou
math-not = não
math-union = união
math-intersection = interseção
math-set-minus = menos
math-direct-sum = soma direta
math-tensor-product = produto tensorial
math-ellipsis = reticências

# Relations.
math-equals = igual a
math-not-equal = é diferente de
math-less-than = é menor que
math-greater-than = é maior que
math-less-or-equal = é menor ou igual a
math-greater-or-equal = é maior ou igual a
math-much-less = é muito menor que
math-much-greater = é muito maior que
math-approximately = é aproximadamente igual a
math-equivalent = é equivalente a
math-similar = é semelhante a
math-congruent = é congruente a
math-proportional = é proporcional a
math-defined-as = é definido como
math-element-of = pertence a
math-not-element-of = não pertence a
math-contains = contém
math-subset-of = é subconjunto de
math-subset-or-equal = é subconjunto de ou igual a
math-superset-of = é superconjunto de
math-superset-or-equal = é superconjunto de ou igual a
math-divides = divide
math-perpendicular = é perpendicular a
math-parallel = é paralelo a

# Arrows and logic.
math-goes-to = tende a
math-maps-to = é levado em
math-left-arrow = seta para a esquerda
math-up-arrow = seta para cima
math-down-arrow = seta para baixo
math-implies = implica
math-implied-by = é implicado por
math-if-and-only-if = se e somente se
math-for-all = para todo
math-exists = existe
math-therefore = portanto
math-because = pois

# Symbols.
math-infinity = infinito
math-partial = parcial
math-del = nabla
math-empty-set = o conjunto vazio
math-angle = ângulo
math-aleph = álef
math-h-bar = h cortado
math-ell = l cursivo

# Letters.
math-capital = { $letter } maiúsculo
math-double-struck = { $letter } com traço duplo
math-alpha = alfa
math-beta = beta
math-gamma = gama
math-delta = delta
math-epsilon = épsilon
math-zeta = zeta
math-eta = eta
math-theta = teta
math-iota = iota
math-kappa = capa
math-lambda = lambda
math-mu = mi
math-nu = ni
math-xi = csi
math-omicron = ômicron
math-pi = pi
math-rho = rô
math-sigma = sigma
math-tau = tau
math-upsilon = úpsilon
math-phi = fi
math-chi = qui
math-psi = psi
math-omega = ômega

# Enclosures.
math-crossed-out = riscado
math-end-crossed-out = fim do riscado

# The roles of the parts, for navigation.
math-role-math = fórmula
math-role-row = grupo
math-role-identifier = identificador
math-role-number = número
math-role-operator = operador
math-role-text = texto
math-role-fraction = fração
math-role-numerator = numerador
math-role-denominator = denominador
math-role-square-root = raiz quadrada
math-role-root = raiz
math-role-radicand = sob a raiz
math-role-index = índice
math-role-scripted = com índices
# The base of a part with scripts: x in "x squared".
math-role-base = base
math-role-subscript = subscrito
math-role-superscript = sobrescrito
math-role-underscript = abaixo
math-role-overscript = acima
math-role-pre-subscript = subscrito à esquerda
math-role-pre-superscript = sobrescrito à esquerda
math-role-fenced = grupo entre delimitadores
math-role-table = tabela
math-role-table-row = linha
math-role-table-cell = célula
math-role-enclosed = cercado

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = a marcação não tem elemento math
math-error-malformed = a marcação da fórmula está corrompida
math-error-too-deep = a fórmula tem aninhamento profundo demais
math-error-too-large = a fórmula é grande demais
