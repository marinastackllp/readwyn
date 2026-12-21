## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = la frazione
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = fratto
math-end-fraction = fine frazione

# The numerators of common fractions.
math-one = una
math-two = due
math-three = tre
math-four = quattro
math-five = cinque
math-six = sei
math-seven = sette
math-eight = otto
math-nine = nove

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = metà
math-halves = mezzi
math-third = terza parte
math-thirds = terzi
math-quarter = quarta parte
math-quarters = quarti
math-fifth = quinta
math-fifths = quinti
math-sixth = sesta
math-sixths = sesti
math-seventh = settima
math-sevenths = settimi
math-eighth = ottava
math-eighths = ottavi
math-ninth = nona
math-ninths = noni
math-tenth = decima
math-tenths = decimi

# Ordinals of roots and powers.
math-fourth = quarta

# Scripts.
math-squared = al quadrato
math-cubed = al cubo
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = alla
math-ordinal-power = potenza
math-to-the-power = alla potenza
math-end-power = fine potenza
math-sub = pedice
math-with-subscript = con pedice
math-end-subscript = fine pedice
math-left-sub = pedice sinistro
math-left-super = apice sinistro
math-prime = primo
math-double-prime = secondo
math-triple-prime = terzo
math-degrees = gradi
math-quantity = la quantità
math-end-quantity = fine quantità
# The base of a logarithm: "log base 2 of x".
math-base = in base

# Roots.
math-square-root-of = radice quadrata di
math-cube-root-of = radice cubica di
math-ordinal-root-of = radice di
math-index-root-of = radice { $number }-esima di
math-root-with-index = la radice con indice
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = inizio
math-end-root = fine radice

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = con
math-below = sotto
math-above = sopra
math-hat = cappello
math-bar = segnato
math-vector = vettore
math-tilde = tilde
math-dot = punto
math-double-dot = doppio punto
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = caron
math-breve = breve
math-underline = sottolineato

# Large operators and limits.
math-sum = sommatoria
math-product = produttoria
math-coproduct = coprodotto
math-integral = integrale
math-double-integral = integrale doppio
math-triple-integral = integrale triplo
math-contour-integral = integrale di linea chiusa
math-big-union = unione
math-big-intersection = intersezione
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = da
math-to = a
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = su
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = di
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = per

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
math-hyperbolic-sine = seno iperbolico
math-hyperbolic-cosine = coseno iperbolico
math-hyperbolic-tangent = tangente iperbolica
math-log = logaritmo
math-natural-log = logaritmo naturale
math-exponential = esponenziale
math-limit = limite
math-maximum = massimo
math-minimum = minimo
math-supremum = estremo superiore
math-infimum = estremo inferiore
math-determinant = determinante
math-gcd = massimo comun divisore
math-lcm = minimo comune multiplo
math-mod = modulo

# Fences.
math-open-paren = parentesi tonda aperta
math-close-paren = parentesi tonda chiusa
math-open-bracket = parentesi quadra aperta
math-close-bracket = parentesi quadra chiusa
math-open-brace = parentesi graffa aperta
math-close-brace = parentesi graffa chiusa
math-open-angle = parentesi angolare aperta
math-close-angle = parentesi angolare chiusa
math-vertical-bar = barra verticale
math-double-vertical-bar = doppia barra verticale
math-absolute-value-of = valore assoluto di
math-end-absolute-value = fine valore assoluto
math-norm-of = norma di
math-end-norm = fine norma
math-floor-of = parte intera inferiore di
math-end-floor = fine parte intera inferiore
math-ceiling-of = parte intera superiore di
math-end-ceiling = fine parte intera superiore

# Tables.
math-matrix = la matrice { $rows } per { $columns }
math-end-matrix = fine matrice
math-determinant-size = il determinante { $rows } per { $columns }
math-end-determinant = fine determinante
math-table = la tabella { $rows } per { $columns }
math-end-table = fine tabella
math-row = riga { $number }

# Operators.
math-plus = più
math-minus = meno
math-times = per
math-divided-by = diviso
math-plus-or-minus = più o meno
math-minus-or-plus = meno o più
math-factorial = fattoriale
math-percent = per cento
math-composed-with = composto con
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = e
math-or = o
math-not = non
math-union = unione
math-intersection = intersezione
math-set-minus = privato di
math-direct-sum = somma diretta
math-tensor-product = prodotto tensoriale
math-ellipsis = puntini

# Relations.
math-equals = uguale
math-not-equal = è diverso da
math-less-than = è minore di
math-greater-than = è maggiore di
math-less-or-equal = è minore o uguale a
math-greater-or-equal = è maggiore o uguale a
math-much-less = è molto minore di
math-much-greater = è molto maggiore di
math-approximately = è circa uguale a
math-equivalent = è equivalente a
math-similar = è simile a
math-congruent = è congruente a
math-proportional = è proporzionale a
math-defined-as = è definito come
math-element-of = appartiene a
math-not-element-of = non appartiene a
math-contains = contiene
math-subset-of = è un sottoinsieme di
math-subset-or-equal = è contenuto o uguale a
math-superset-of = è un sovrainsieme di
math-superset-or-equal = contiene o è uguale a
math-divides = divide
math-perpendicular = è perpendicolare a
math-parallel = è parallelo a

# Arrows and logic.
math-goes-to = tende a
math-maps-to = va in
math-left-arrow = freccia a sinistra
math-up-arrow = freccia su
math-down-arrow = freccia giù
math-implies = implica
math-implied-by = è implicato da
math-if-and-only-if = se e solo se
math-for-all = per ogni
math-exists = esiste
math-therefore = quindi
math-because = poiché

# Symbols.
math-infinity = infinito
math-partial = d tonda
math-del = nabla
math-empty-set = l’insieme vuoto
math-angle = angolo
math-aleph = aleph
math-h-bar = h tagliato
math-ell = elle corsiva

# Letters.
math-capital = maiuscola { $letter }
math-double-struck = { $letter } a doppio tratto
math-alpha = alfa
math-beta = beta
math-gamma = gamma
math-delta = delta
math-epsilon = epsilon
math-zeta = zeta
math-eta = eta
math-theta = theta
math-iota = iota
math-kappa = kappa
math-lambda = lambda
math-mu = mi
math-nu = ni
math-xi = csi
math-omicron = omicron
math-pi = pi greco
math-rho = ro
math-sigma = sigma
math-tau = tau
math-upsilon = ipsilon
math-phi = fi
math-chi = chi
math-psi = psi
math-omega = omega

# Enclosures.
math-crossed-out = barrato
math-end-crossed-out = fine barrato

# The roles of the parts, for navigation.
math-role-math = formula
math-role-row = gruppo
math-role-identifier = identificativo
math-role-number = numero
math-role-operator = operatore
math-role-text = testo
math-role-fraction = frazione
math-role-numerator = numeratore
math-role-denominator = denominatore
math-role-square-root = radice quadrata
math-role-root = radice
math-role-radicand = sotto la radice
math-role-index = indice
math-role-scripted = con apici e pedici
# The base of a part with scripts: x in "x squared".
math-role-base = base
math-role-subscript = pedice
math-role-superscript = apice
math-role-underscript = sotto
math-role-overscript = sopra
math-role-pre-subscript = pedice sinistro
math-role-pre-superscript = apice sinistro
math-role-fenced = gruppo tra delimitatori
math-role-table = tabella
math-role-table-row = riga
math-role-table-cell = cella
math-role-enclosed = racchiuso

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = il markup non ha un elemento math
math-error-malformed = il markup della formula è danneggiato
math-error-too-deep = la formula ha troppi livelli annidati
math-error-too-large = la formula è troppo grande
