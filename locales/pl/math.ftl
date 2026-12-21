## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = początek ułamka
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = przez
math-end-fraction = koniec ułamka

# The numerators of common fractions.
math-one = jedna
math-two = dwie
math-three = trzy
math-four = cztery
math-five = pięć
math-six = sześć
math-seven = siedem
math-eight = osiem
math-nine = dziewięć

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = druga
math-halves = drugie
math-third = trzecia
math-thirds = trzecie
math-quarter = czwarta
math-quarters = czwarte
math-fifth = piąta
math-fifths = piąte
math-sixth = szósta
math-sixths = szóste
math-seventh = siódma
math-sevenths = siódme
math-eighth = ósma
math-eighths = ósme
math-ninth = dziewiąta
math-ninths = dziewiąte
math-tenth = dziesiąta
math-tenths = dziesiąte

# Ordinals of roots and powers.
math-fourth = czwarta

# Scripts.
math-squared = do kwadratu
math-cubed = do sześcianu
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = do
math-ordinal-power = potęgi
math-to-the-power = do potęgi
math-end-power = koniec potęgi
math-sub = indeks dolny
math-with-subscript = z indeksem dolnym
math-end-subscript = koniec indeksu dolnego
math-left-sub = lewy indeks dolny
math-left-super = lewy indeks górny
math-prime = prim
math-double-prime = bis
math-triple-prime = tercja
math-degrees = stopni
math-quantity = początek wyrażenia
math-end-quantity = koniec wyrażenia
# The base of a logarithm: "log base 2 of x".
math-base = o podstawie

# Roots.
math-square-root-of = pierwiastek kwadratowy z
math-cube-root-of = pierwiastek sześcienny z
math-ordinal-root-of = pierwiastek z
math-index-root-of = pierwiastek stopnia { $number } z
math-root-with-index = początek: pierwiastek stopnia
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = początek:
math-end-root = koniec pierwiastka

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = z
math-below = poniżej
math-above = powyżej
math-hat = z daszkiem
math-bar = z kreską
math-vector = ze strzałką
math-tilde = z tyldą
math-dot = z kropką
math-double-dot = z dwiema kropkami
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = z haczkiem
math-breve = z łuczkiem
math-underline = z podkreśleniem

# Large operators and limits.
math-sum = suma
math-product = iloczyn
math-coproduct = koprodukt
math-integral = całka
math-double-integral = całka podwójna
math-triple-integral = całka potrójna
math-contour-integral = całka krzywoliniowa
math-big-union = suma zbiorów
math-big-intersection = przekrój zbiorów
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = od
math-to = do
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = po
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = z
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = gdy

# Functions.
math-sine = sinus
math-cosine = cosinus
math-tangent = tangens
math-cotangent = cotangens
math-secant = secans
math-cosecant = cosecans
math-arc-sine = arcus sinus
math-arc-cosine = arcus cosinus
math-arc-tangent = arcus tangens
math-hyperbolic-sine = sinus hiperboliczny
math-hyperbolic-cosine = cosinus hiperboliczny
math-hyperbolic-tangent = tangens hiperboliczny
math-log = logarytm
math-natural-log = logarytm naturalny
math-exponential = funkcja wykładnicza
math-limit = granica
math-maximum = maksimum
math-minimum = minimum
math-supremum = supremum
math-infimum = infimum
math-determinant = wyznacznik
math-gcd = największy wspólny dzielnik
math-lcm = najmniejsza wspólna wielokrotność
math-mod = modulo

# Fences.
math-open-paren = nawias otwierający
math-close-paren = nawias zamykający
math-open-bracket = nawias kwadratowy otwierający
math-close-bracket = nawias kwadratowy zamykający
math-open-brace = nawias klamrowy otwierający
math-close-brace = nawias klamrowy zamykający
math-open-angle = nawias ostrokątny otwierający
math-close-angle = nawias ostrokątny zamykający
math-vertical-bar = kreska pionowa
math-double-vertical-bar = podwójna kreska pionowa
math-absolute-value-of = wartość bezwzględna z
math-end-absolute-value = koniec wartości bezwzględnej
math-norm-of = norma z
math-end-norm = koniec normy
math-floor-of = podłoga z
math-end-floor = koniec podłogi
math-ceiling-of = sufit z
math-end-ceiling = koniec sufitu

# Tables.
math-matrix = początek macierzy { $rows } na { $columns }
math-end-matrix = koniec macierzy
math-determinant-size = początek wyznacznika { $rows } na { $columns }
math-end-determinant = koniec wyznacznika
math-table = początek tabeli { $rows } na { $columns }
math-end-table = koniec tabeli
math-row = wiersz { $number }

# Operators.
math-plus = plus
math-minus = minus
math-times = razy
math-divided-by = podzielić przez
math-plus-or-minus = plus minus
math-minus-or-plus = minus plus
math-factorial = silnia
math-percent = procent
math-composed-with = złożone z
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = i
math-or = lub
math-not = nie
math-union = suma
math-intersection = przekrój
math-set-minus = bez
math-direct-sum = suma prosta
math-tensor-product = iloczyn tensorowy
math-ellipsis = wielokropek

# Relations.
math-equals = równa się
math-not-equal = nie równa się
math-less-than = jest mniejsze od
math-greater-than = jest większe od
math-less-or-equal = jest mniejsze lub równe
math-greater-or-equal = jest większe lub równe
math-much-less = jest dużo mniejsze od
math-much-greater = jest dużo większe od
math-approximately = jest w przybliżeniu równe
math-equivalent = jest równoważne
math-similar = jest podobne do
math-congruent = przystaje do
math-proportional = jest proporcjonalne do
math-defined-as = z definicji równa się
math-element-of = należy do
math-not-element-of = nie należy do
math-contains = zawiera
math-subset-of = jest podzbiorem
math-subset-or-equal = jest podzbiorem lub jest równe
math-superset-of = jest nadzbiorem
math-superset-or-equal = jest nadzbiorem lub jest równe
math-divides = dzieli
math-perpendicular = jest prostopadłe do
math-parallel = jest równoległe do

# Arrows and logic.
math-goes-to = dąży do
math-maps-to = przechodzi na
math-left-arrow = strzałka w lewo
math-up-arrow = strzałka w górę
math-down-arrow = strzałka w dół
math-implies = implikuje
math-implied-by = wynika z
math-if-and-only-if = wtedy i tylko wtedy, gdy
math-for-all = dla każdego
math-exists = istnieje
math-therefore = zatem
math-because = ponieważ

# Symbols.
math-infinity = nieskończoność
math-partial = d cząstkowe
math-del = nabla
math-empty-set = zbiór pusty
math-angle = kąt
math-aleph = alef
math-h-bar = h kreślone
math-ell = l pisane

# Letters.
math-capital = duże { $letter }
math-double-struck = { $letter } z podwójną kreską
math-alpha = alfa
math-beta = beta
math-gamma = gamma
math-delta = delta
math-epsilon = epsilon
math-zeta = dzeta
math-eta = eta
math-theta = theta
math-iota = jota
math-kappa = kappa
math-lambda = lambda
math-mu = mi
math-nu = ni
math-xi = ksi
math-omicron = omikron
math-pi = pi
math-rho = ro
math-sigma = sigma
math-tau = tau
math-upsilon = ypsilon
math-phi = fi
math-chi = chi
math-psi = psi
math-omega = omega

# Enclosures.
math-crossed-out = przekreślone
math-end-crossed-out = koniec przekreślenia

# The roles of the parts, for navigation.
math-role-math = wzór
math-role-row = grupa
math-role-identifier = identyfikator
math-role-number = liczba
math-role-operator = operator
math-role-text = tekst
math-role-fraction = ułamek
math-role-numerator = licznik
math-role-denominator = mianownik
math-role-square-root = pierwiastek kwadratowy
math-role-root = pierwiastek
math-role-radicand = pod pierwiastkiem
# The index of a root: the 3 of a cube root. Not a subscript.
math-role-index = stopień
math-role-scripted = z indeksami
# The base of a part with scripts: x in "x squared".
math-role-base = podstawa
math-role-subscript = indeks dolny
math-role-superscript = indeks górny
math-role-underscript = poniżej
math-role-overscript = powyżej
math-role-pre-subscript = lewy indeks dolny
math-role-pre-superscript = lewy indeks górny
math-role-fenced = grupa w nawiasach
math-role-table = tabela
math-role-table-row = wiersz
math-role-table-cell = komórka
math-role-enclosed = w obramowaniu

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = znaczniki nie mają elementu math
math-error-malformed = znaczniki wzoru są uszkodzone
math-error-too-deep = wzór ma zbyt głębokie zagnieżdżenie
math-error-too-large = wzór jest zbyt duży
