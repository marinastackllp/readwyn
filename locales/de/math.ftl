## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = Anfang Bruch
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = durch
math-end-fraction = Ende Bruch

# The numerators of common fractions.
math-one = ein
math-two = zwei
math-three = drei
math-four = vier
math-five = fünf
math-six = sechs
math-seven = sieben
math-eight = acht
math-nine = neun

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = halb
math-halves = Halbe
math-third = Drittel
math-thirds = Drittel
math-quarter = Viertel
math-quarters = Viertel
math-fifth = fünfte
math-fifths = Fünftel
math-sixth = sechste
math-sixths = Sechstel
math-seventh = siebte
math-sevenths = Siebtel
math-eighth = achte
math-eighths = Achtel
math-ninth = neunte
math-ninths = Neuntel
math-tenth = zehnte
math-tenths = Zehntel

# Ordinals of roots and powers.
math-fourth = vierte

# Scripts.
math-squared = Quadrat
math-cubed = hoch drei
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = hoch
math-ordinal-power = Potenz
math-to-the-power = mit dem Exponenten
math-end-power = Ende Exponent
math-sub = tiefgestellt
math-with-subscript = mit Tiefstellung
math-end-subscript = Ende Tiefstellung
math-left-sub = links tiefgestellt
math-left-super = links hochgestellt
math-prime = Strich
math-double-prime = zwei Strich
math-triple-prime = drei Strich
math-degrees = Grad
math-quantity = Anfang Ausdruck
math-end-quantity = Ende Ausdruck
# The base of a logarithm: "log base 2 of x".
math-base = zur Basis

# Roots.
math-square-root-of = Quadratwurzel aus
math-cube-root-of = Kubikwurzel aus
math-ordinal-root-of = Wurzel aus
math-index-root-of = { $number }-te Wurzel aus
math-root-with-index = Anfang Wurzel mit dem Index
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = Anfang
math-end-root = Ende Wurzel

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = mit
math-below = unten
math-above = oben
math-hat = Dach
math-bar = quer
math-vector = Vektor
math-tilde = Tilde
math-dot = Punkt
math-double-dot = zwei Punkt
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = Hatschek
math-breve = Breve
math-underline = unterstrichen

# Large operators and limits.
math-sum = Summe
math-product = Produkt
math-coproduct = Koprodukt
math-integral = Integral
math-double-integral = Doppelintegral
math-triple-integral = Dreifachintegral
math-contour-integral = Umlaufintegral
math-big-union = Vereinigung
math-big-intersection = Durchschnitt
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = von
math-to = bis
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = über
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = von
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = für

# Functions.
math-sine = Sinus
math-cosine = Kosinus
math-tangent = Tangens
math-cotangent = Kotangens
math-secant = Sekans
math-cosecant = Kosekans
math-arc-sine = Arkussinus
math-arc-cosine = Arkuskosinus
math-arc-tangent = Arkustangens
math-hyperbolic-sine = Sinus hyperbolicus
math-hyperbolic-cosine = Kosinus hyperbolicus
math-hyperbolic-tangent = Tangens hyperbolicus
math-log = Logarithmus
math-natural-log = natürlicher Logarithmus
math-exponential = Exponentialfunktion
math-limit = Limes
math-maximum = Maximum
math-minimum = Minimum
math-supremum = Supremum
math-infimum = Infimum
math-determinant = Determinante
math-gcd = größter gemeinsamer Teiler
math-lcm = kleinstes gemeinsames Vielfaches
math-mod = modulo

# Fences.
math-open-paren = Klammer auf
math-close-paren = Klammer zu
math-open-bracket = eckige Klammer auf
math-close-bracket = eckige Klammer zu
math-open-brace = geschweifte Klammer auf
math-close-brace = geschweifte Klammer zu
math-open-angle = spitze Klammer auf
math-close-angle = spitze Klammer zu
math-vertical-bar = senkrechter Strich
math-double-vertical-bar = doppelter senkrechter Strich
math-absolute-value-of = Betrag von
math-end-absolute-value = Ende Betrag
math-norm-of = Norm von
math-end-norm = Ende Norm
math-floor-of = untere Gaußklammer von
math-end-floor = Ende untere Gaußklammer
math-ceiling-of = obere Gaußklammer von
math-end-ceiling = Ende obere Gaußklammer

# Tables.
math-matrix = die { $rows }-mal-{ $columns }-Matrix
math-end-matrix = Ende Matrix
math-determinant-size = die { $rows }-mal-{ $columns }-Determinante
math-end-determinant = Ende Determinante
math-table = die { $rows }-mal-{ $columns }-Tabelle
math-end-table = Ende Tabelle
math-row = Zeile { $number }

# Operators.
math-plus = plus
math-minus = minus
math-times = mal
math-divided-by = geteilt durch
math-plus-or-minus = plus minus
math-minus-or-plus = minus plus
math-factorial = Fakultät
math-percent = Prozent
math-composed-with = verkettet mit
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = und
math-or = oder
math-not = nicht
math-union = vereinigt mit
math-intersection = geschnitten mit
math-set-minus = ohne
math-direct-sum = direkte Summe
math-tensor-product = Tensorprodukt
math-ellipsis = Punkt Punkt Punkt

# Relations.
math-equals = gleich
math-not-equal = ist ungleich
math-less-than = ist kleiner als
math-greater-than = ist größer als
math-less-or-equal = ist kleiner oder gleich
math-greater-or-equal = ist größer oder gleich
math-much-less = ist viel kleiner als
math-much-greater = ist viel größer als
math-approximately = ist ungefähr gleich
math-equivalent = ist äquivalent zu
math-similar = ist ähnlich zu
math-congruent = ist kongruent zu
math-proportional = ist proportional zu
math-defined-as = ist definiert als
math-element-of = ist Element von
math-not-element-of = ist nicht Element von
math-contains = enthält
math-subset-of = ist Teilmenge von
math-subset-or-equal = ist Teilmenge oder gleich
math-superset-of = ist Obermenge von
math-superset-or-equal = ist Obermenge oder gleich
math-divides = teilt
math-perpendicular = ist senkrecht zu
math-parallel = ist parallel zu

# Arrows and logic.
math-goes-to = gegen
math-maps-to = wird abgebildet auf
math-left-arrow = Pfeil nach links
math-up-arrow = Pfeil nach oben
math-down-arrow = Pfeil nach unten
math-implies = impliziert
math-implied-by = folgt aus
math-if-and-only-if = genau dann, wenn
math-for-all = für alle
math-exists = es existiert
math-therefore = folglich
math-because = weil

# Symbols.
math-infinity = unendlich
math-partial = partiell
math-del = Nabla
math-empty-set = die leere Menge
math-angle = Winkel
math-aleph = Aleph
math-h-bar = h quer
math-ell = Schreibschrift-l

# Letters.
math-capital = groß { $letter }
math-double-struck = Doppelstrich { $letter }
math-alpha = Alpha
math-beta = Beta
math-gamma = Gamma
math-delta = Delta
math-epsilon = Epsilon
math-zeta = Zeta
math-eta = Eta
math-theta = Theta
math-iota = Iota
math-kappa = Kappa
math-lambda = Lambda
math-mu = My
math-nu = Ny
math-xi = Xi
math-omicron = Omikron
math-pi = Pi
math-rho = Rho
math-sigma = Sigma
math-tau = Tau
math-upsilon = Ypsilon
math-phi = Phi
math-chi = Chi
math-psi = Psi
math-omega = Omega

# Enclosures.
math-crossed-out = durchgestrichen
math-end-crossed-out = Ende durchgestrichen

# The roles of the parts, for navigation.
math-role-math = Formel
math-role-row = Gruppe
math-role-identifier = Bezeichner
math-role-number = Zahl
math-role-operator = Operator
math-role-text = Text
math-role-fraction = Bruch
math-role-numerator = Zähler
math-role-denominator = Nenner
math-role-square-root = Quadratwurzel
math-role-root = Wurzel
math-role-radicand = unter der Wurzel
# The index of a root: the 3 of a cube root. Not a subscript.
math-role-index = Index
math-role-scripted = mit Hoch- oder Tiefstellung
# The base of a part with scripts: x in "x squared".
math-role-base = Basis
math-role-subscript = tiefgestellt
math-role-superscript = hochgestellt
math-role-underscript = unten
math-role-overscript = oben
math-role-pre-subscript = links tiefgestellt
math-role-pre-superscript = links hochgestellt
math-role-fenced = Klammergruppe
math-role-table = Tabelle
math-role-table-row = Zeile
math-role-table-cell = Zelle
math-role-enclosed = umschlossen

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = das Markup hat kein Element „math“
math-error-malformed = das Markup der Formel ist fehlerhaft
math-error-too-deep = die Formel ist zu tief verschachtelt
math-error-too-large = die Formel ist zu groß
