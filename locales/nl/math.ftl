## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = begin breuk
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = over
math-end-fraction = einde breuk

# The numerators of common fractions.
math-one = een
math-two = twee
math-three = drie
math-four = vier
math-five = vijf
math-six = zes
math-seven = zeven
math-eight = acht
math-nine = negen

# The denominators of common fractions: one, and more than one. The words for one from
# fifth to tenth are also the ordinals of roots and powers, as math-fourth is: "one fifth",
# "fifth root of x", "x to the fifth power".
math-half = half
math-halves = halve
math-third = derde
math-thirds = derde
math-quarter = kwart
math-quarters = kwart
math-fifth = vijfde
math-fifths = vijfde
math-sixth = zesde
math-sixths = zesde
math-seventh = zevende
math-sevenths = zevende
math-eighth = achtste
math-eighths = achtste
math-ninth = negende
math-ninths = negende
math-tenth = tiende
math-tenths = tiende

# Ordinals of roots and powers.
math-fourth = vierde

# Scripts.
math-squared = kwadraat
math-cubed = tot de derde
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = tot de
math-ordinal-power = macht
math-to-the-power = tot de macht
math-end-power = einde macht
math-sub = sub
math-with-subscript = met subscript
math-end-subscript = einde subscript
math-left-sub = linksonder
math-left-super = linksboven
math-prime = accent
math-double-prime = dubbel accent
math-triple-prime = drievoudig accent
math-degrees = graden
math-quantity = begin groep
math-end-quantity = einde groep
# The base of a logarithm: "log base 2 of x".
math-base = grondtal

# Roots.
math-square-root-of = vierkantswortel van
math-cube-root-of = derdemachtswortel van
math-ordinal-root-of = machtswortel van
math-index-root-of = { $number }-de machtswortel van
math-root-with-index = begin wortel met index
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = begin
math-end-root = einde wortel

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = met
math-below = eronder
math-above = erboven
math-hat = dakje
math-bar = streep
math-vector = vector
math-tilde = tilde
math-dot = punt
math-double-dot = twee punten
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = caron
math-breve = boogje
math-underline = onderstreept

# Large operators and limits.
math-sum = som
math-product = product
math-coproduct = coproduct
math-integral = integraal
math-double-integral = dubbele integraal
math-triple-integral = drievoudige integraal
math-contour-integral = kringintegraal
math-big-union = vereniging
math-big-intersection = doorsnede
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = vanaf
math-to = tot
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = over
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = van
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = voor

# Functions.
math-sine = sinus
math-cosine = cosinus
math-tangent = tangens
math-cotangent = cotangens
math-secant = secans
math-cosecant = cosecans
math-arc-sine = arcsinus
math-arc-cosine = arccosinus
math-arc-tangent = arctangens
math-hyperbolic-sine = sinus hyperbolicus
math-hyperbolic-cosine = cosinus hyperbolicus
math-hyperbolic-tangent = tangens hyperbolicus
math-log = log
math-natural-log = natuurlijke log
math-exponential = exponentiële functie
math-limit = limiet
math-maximum = maximum
math-minimum = minimum
math-supremum = supremum
math-infimum = infimum
math-determinant = determinant
math-gcd = grootste gemene deler
math-lcm = kleinste gemene veelvoud
math-mod = modulo

# Fences.
math-open-paren = haakje openen
math-close-paren = haakje sluiten
math-open-bracket = vierkant haakje openen
math-close-bracket = vierkant haakje sluiten
math-open-brace = accolade openen
math-close-brace = accolade sluiten
math-open-angle = punthaak openen
math-close-angle = punthaak sluiten
math-vertical-bar = verticale streep
math-double-vertical-bar = dubbele verticale streep
math-absolute-value-of = absolute waarde van
math-end-absolute-value = einde absolute waarde
math-norm-of = norm van
math-end-norm = einde norm
math-floor-of = afronding naar beneden van
math-end-floor = einde afronding naar beneden
math-ceiling-of = afronding naar boven van
math-end-ceiling = einde afronding naar boven

# Tables.
math-matrix = begin matrix van { $rows } bij { $columns }
math-end-matrix = einde matrix
math-determinant-size = begin determinant van { $rows } bij { $columns }
math-end-determinant = einde determinant
math-table = begin tabel van { $rows } bij { $columns }
math-end-table = einde tabel
math-row = rij { $number }

# Operators.
math-plus = plus
math-minus = min
math-times = maal
math-divided-by = gedeeld door
math-plus-or-minus = plus of min
math-minus-or-plus = min of plus
math-factorial = faculteit
math-percent = procent
math-composed-with = samengesteld met
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = en
math-or = of
math-not = niet
math-union = vereniging
math-intersection = doorsnede
math-set-minus = zonder
math-direct-sum = directe som
math-tensor-product = tensorproduct
math-ellipsis = puntje puntje puntje

# Relations.
math-equals = is gelijk aan
math-not-equal = is niet gelijk aan
math-less-than = is kleiner dan
math-greater-than = is groter dan
math-less-or-equal = is kleiner dan of gelijk aan
math-greater-or-equal = is groter dan of gelijk aan
math-much-less = is veel kleiner dan
math-much-greater = is veel groter dan
math-approximately = is ongeveer gelijk aan
math-equivalent = is equivalent met
math-similar = is gelijkvormig met
math-congruent = is congruent met
math-proportional = is evenredig met
math-defined-as = is gedefinieerd als
math-element-of = is een element van
math-not-element-of = is geen element van
math-contains = bevat
math-subset-of = is een deelverzameling van
math-subset-or-equal = is een deelverzameling van of gelijk aan
math-superset-of = is een superverzameling van
math-superset-or-equal = is een superverzameling van of gelijk aan
math-divides = deelt
math-perpendicular = staat loodrecht op
math-parallel = is evenwijdig aan

# Arrows and logic.
math-goes-to = gaat naar
math-maps-to = wordt afgebeeld op
math-left-arrow = pijl naar links
math-up-arrow = pijl omhoog
math-down-arrow = pijl omlaag
math-implies = impliceert
math-implied-by = wordt geïmpliceerd door
math-if-and-only-if = dan en slechts dan als
math-for-all = voor alle
math-exists = er bestaat
math-therefore = dus
math-because = omdat

# Symbols.
math-infinity = oneindig
math-partial = partieel
math-del = nabla
math-empty-set = de lege verzameling
math-angle = hoek
math-aleph = alef
math-h-bar = h-streep
math-ell = ell

# Letters.
math-capital = hoofdletter { $letter }
math-double-struck = { $letter } dubbel gestreept
math-alpha = alfa
math-beta = bèta
math-gamma = gamma
math-delta = delta
math-epsilon = epsilon
math-zeta = zèta
math-eta = èta
math-theta = thèta
math-iota = jota
math-kappa = kappa
math-lambda = lambda
math-mu = mu
math-nu = nu
math-xi = xi
math-omicron = omikron
math-pi = pi
math-rho = rho
math-sigma = sigma
math-tau = tau
math-upsilon = ypsilon
math-phi = phi
math-chi = chi
math-psi = psi
math-omega = omega

# Enclosures.
math-crossed-out = doorgestreept
math-end-crossed-out = einde doorgestreept

# The roles of the parts, for navigation.
math-role-math = formule
math-role-row = groep
math-role-identifier = identificator
math-role-number = getal
math-role-operator = operator
math-role-text = tekst
math-role-fraction = breuk
math-role-numerator = teller
math-role-denominator = noemer
math-role-square-root = vierkantswortel
math-role-root = wortel
math-role-radicand = onder de wortel
math-role-index = index
math-role-scripted = met boven- of onderschrift
# The base of a part with scripts: x in "x squared".
math-role-base = basis
math-role-subscript = subscript
math-role-superscript = superscript
math-role-underscript = eronder
math-role-overscript = erboven
math-role-pre-subscript = subscript links
math-role-pre-superscript = superscript links
math-role-fenced = groep tussen haakjes
math-role-table = tabel
math-role-table-row = rij
math-role-table-cell = cel
math-role-enclosed = omsloten

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = de opmaak heeft geen math-element
math-error-malformed = de opmaak van de formule is beschadigd
math-error-too-deep = de formule is te diep genest
math-error-too-large = de formule is te groot
