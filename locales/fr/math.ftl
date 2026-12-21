## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = la fraction
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = sur
math-end-fraction = fin de la fraction

# The numerators of common fractions.
math-one = un
math-two = deux
math-three = trois
math-four = quatre
math-five = cinq
math-six = six
math-seven = sept
math-eight = huit
math-nine = neuf

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = demi
math-halves = demis
math-third = tiers
math-thirds = tiers
math-quarter = quart
math-quarters = quarts
math-fifth = cinquième
math-fifths = cinquièmes
math-sixth = sixième
math-sixths = sixièmes
math-seventh = septième
math-sevenths = septièmes
math-eighth = huitième
math-eighths = huitièmes
math-ninth = neuvième
math-ninths = neuvièmes
math-tenth = dixième
math-tenths = dixièmes

# Ordinals of roots and powers.
math-fourth = quatrième

# Scripts.
math-squared = au carré
math-cubed = au cube
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = à la
math-ordinal-power = puissance
math-to-the-power = puissance
math-end-power = fin de la puissance
math-sub = indice
math-with-subscript = avec l’indice
math-end-subscript = fin de l’indice
math-left-sub = indice à gauche
math-left-super = exposant à gauche
math-prime = prime
math-double-prime = seconde
math-triple-prime = tierce
math-degrees = degrés
math-quantity = la quantité
math-end-quantity = fin de la quantité
# The base of a logarithm: "log base 2 of x".
math-base = en base

# Roots.
math-square-root-of = racine carrée de
math-cube-root-of = racine cubique de
math-ordinal-root-of = racine de
math-index-root-of = racine { $number }-ième de
math-root-with-index = la racine d’indice
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = la
math-end-root = fin de la racine

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = avec
math-below = en dessous
math-above = au-dessus
math-hat = chapeau
math-bar = barre
math-vector = vecteur
math-tilde = tilde
math-dot = point
math-double-dot = double point
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = caron
math-breve = brève
math-underline = souligné

# Large operators and limits.
math-sum = somme
math-product = produit
math-coproduct = coproduit
math-integral = intégrale
math-double-integral = intégrale double
math-triple-integral = intégrale triple
math-contour-integral = intégrale curviligne fermée
math-big-union = union
math-big-intersection = intersection
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = de
math-to = à
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = sur
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = de
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = quand

# Functions.
math-sine = sinus
math-cosine = cosinus
math-tangent = tangente
math-cotangent = cotangente
math-secant = sécante
math-cosecant = cosécante
math-arc-sine = arc sinus
math-arc-cosine = arc cosinus
math-arc-tangent = arc tangente
math-hyperbolic-sine = sinus hyperbolique
math-hyperbolic-cosine = cosinus hyperbolique
math-hyperbolic-tangent = tangente hyperbolique
math-log = logarithme
math-natural-log = logarithme népérien
math-exponential = exponentielle
math-limit = limite
math-maximum = maximum
math-minimum = minimum
math-supremum = borne supérieure
math-infimum = borne inférieure
math-determinant = déterminant
math-gcd = plus grand commun diviseur
math-lcm = plus petit commun multiple
math-mod = modulo

# Fences.
math-open-paren = parenthèse ouvrante
math-close-paren = parenthèse fermante
math-open-bracket = crochet ouvrant
math-close-bracket = crochet fermant
math-open-brace = accolade ouvrante
math-close-brace = accolade fermante
math-open-angle = chevron ouvrant
math-close-angle = chevron fermant
math-vertical-bar = barre verticale
math-double-vertical-bar = double barre verticale
math-absolute-value-of = valeur absolue de
math-end-absolute-value = fin de la valeur absolue
math-norm-of = norme de
math-end-norm = fin de la norme
math-floor-of = partie entière de
math-end-floor = fin de la partie entière
math-ceiling-of = partie entière supérieure de
math-end-ceiling = fin de la partie entière supérieure

# Tables.
math-matrix = la matrice { $rows } par { $columns }
math-end-matrix = fin de la matrice
math-determinant-size = le déterminant { $rows } par { $columns }
math-end-determinant = fin du déterminant
math-table = le tableau { $rows } par { $columns }
math-end-table = fin du tableau
math-row = ligne { $number }

# Operators.
math-plus = plus
math-minus = moins
math-times = fois
math-divided-by = divisé par
math-plus-or-minus = plus ou moins
math-minus-or-plus = moins ou plus
math-factorial = factorielle
math-percent = pour cent
math-composed-with = rond
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = et
math-or = ou
math-not = non
math-union = union
math-intersection = intersection
math-set-minus = privé de
math-direct-sum = somme directe
math-tensor-product = produit tensoriel
math-ellipsis = point point point

# Relations.
math-equals = égale
math-not-equal = est différent de
math-less-than = est inférieur à
math-greater-than = est supérieur à
math-less-or-equal = est inférieur ou égal à
math-greater-or-equal = est supérieur ou égal à
math-much-less = est très inférieur à
math-much-greater = est très supérieur à
math-approximately = est approximativement égal à
math-equivalent = est équivalent à
math-similar = est semblable à
math-congruent = est congru à
math-proportional = est proportionnel à
math-defined-as = est défini comme
math-element-of = appartient à
math-not-element-of = n’appartient pas à
math-contains = contient
math-subset-of = est un sous-ensemble de
math-subset-or-equal = est un sous-ensemble de ou égal à
math-superset-of = est un sur-ensemble de
math-superset-or-equal = est un sur-ensemble de ou égal à
math-divides = divise
math-perpendicular = est perpendiculaire à
math-parallel = est parallèle à

# Arrows and logic.
math-goes-to = tend vers
math-maps-to = a pour image
math-left-arrow = flèche vers la gauche
math-up-arrow = flèche vers le haut
math-down-arrow = flèche vers le bas
math-implies = implique
math-implied-by = est impliqué par
math-if-and-only-if = si et seulement si
math-for-all = pour tout
math-exists = il existe
math-therefore = donc
math-because = car

# Symbols.
math-infinity = infini
math-partial = d rond
math-del = nabla
math-empty-set = l’ensemble vide
math-angle = angle
math-aleph = aleph
math-h-bar = h barre
math-ell = l cursif

# Letters.
math-capital = { $letter } majuscule
math-double-struck = { $letter } ajouré
math-alpha = alpha
math-beta = bêta
math-gamma = gamma
math-delta = delta
math-epsilon = epsilon
math-zeta = dzêta
math-eta = êta
math-theta = thêta
math-iota = iota
math-kappa = kappa
math-lambda = lambda
math-mu = mu
math-nu = nu
math-xi = xi
math-omicron = omicron
math-pi = pi
math-rho = rhô
math-sigma = sigma
math-tau = tau
math-upsilon = upsilon
math-phi = phi
math-chi = khi
math-psi = psi
math-omega = oméga

# Enclosures.
math-crossed-out = barré
math-end-crossed-out = fin du barré

# The roles of the parts, for navigation.
math-role-math = formule
math-role-row = groupe
math-role-identifier = identifiant
math-role-number = nombre
math-role-operator = opérateur
math-role-text = texte
math-role-fraction = fraction
math-role-numerator = numérateur
math-role-denominator = dénominateur
math-role-square-root = racine carrée
math-role-root = racine
math-role-radicand = sous la racine
math-role-index = indice de la racine
math-role-scripted = avec indices et exposants
# The base of a part with scripts: x in "x squared".
math-role-base = base
math-role-subscript = indice
math-role-superscript = exposant
math-role-underscript = en dessous
math-role-overscript = au-dessus
math-role-pre-subscript = indice à gauche
math-role-pre-superscript = exposant à gauche
math-role-fenced = groupe entre délimiteurs
math-role-table = tableau
math-role-table-row = ligne
math-role-table-cell = cellule
math-role-enclosed = entouré

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = le balisage ne contient aucun élément math
math-error-malformed = le balisage de la formule est mal formé
math-error-too-deep = la formule est trop profondément imbriquée
math-error-too-large = la formule est trop grande
