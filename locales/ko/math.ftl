## The words of a formula, which a screen reader and Listen speak (docs/engine/maths.md, "The speech style").
## The board of maths in the reader: design/quire/ReaderMaths.dc.html.

# Fractions.
math-fraction = 분수
# Between the numerator and the denominator: "x over 2", "the fraction x plus 1, over 2,
# end fraction".
math-over = 나누기
math-end-fraction = 분수 끝

# The numerators of common fractions.
math-one = 1 나누기
math-two = 2 나누기
math-three = 3 나누기
math-four = 4 나누기
math-five = 5 나누기
math-six = 6 나누기
math-seven = 7 나누기
math-eight = 8 나누기
math-nine = 9 나누기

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
math-squared = 제곱
math-cubed = 세제곱
# Before an exponent: "x to the n". With an ordinal and math-ordinal-power: "x to the
# fifth power".
math-to-the = 의 지수
math-ordinal-power = { "" }
math-to-the-power = 의 지수
math-end-power = 지수 끝
math-sub = 아래첨자
math-with-subscript = 아래첨자
math-end-subscript = 아래첨자 끝
math-left-sub = 왼쪽 아래첨자
math-left-super = 왼쪽 위첨자
math-prime = 프라임
math-double-prime = 더블 프라임
math-triple-prime = 트리플 프라임
math-degrees = 도
math-quantity = 묶음
math-end-quantity = 묶음 끝
# The base of a logarithm: "log base 2 of x".
math-base = 밑

# Roots.
math-square-root-of = 제곱근
math-cube-root-of = 세제곱근
math-ordinal-root-of = 제곱근
math-index-root-of = { $number }제곱근
math-root-with-index = 거듭제곱근, 지수
# Before a group of more than one item that ends with an end word: "the square root of
# b squared minus 4 a c, end root", "the absolute value of x plus 1, end absolute value".
math-the = { "" }
math-end-root = 근호 끝

# Under and over scripts, and accents.
# The scripts under and over a base: "x with a below", "x with a below and b above".
math-with = 와 함께
math-below = 아래
math-above = 위
math-hat = 햇
math-bar = 바
math-vector = 벡터
math-tilde = 틸드
math-dot = 점
math-double-dot = 두 점
# The accent ˇ above a base, a caron: "x check". Not the verb "check".
math-check = 체크
math-breve = 브레브
math-underline = 밑줄

# Large operators and limits.
math-sum = 합
math-product = 곱
math-coproduct = 쌍대곱
math-integral = 적분
math-double-integral = 이중 적분
math-triple-integral = 삼중 적분
math-contour-integral = 폐곡선 적분
math-big-union = 합집합
math-big-intersection = 교집합
# The limits of a large operator: "sum from i equals 1 to n of a sub i".
math-from = 하한
math-to = 상한
# The range of a large operator below it: "sum over i in S", "maximum over x".
math-over-set = 범위
# Before the part that a function, a large operator, or a root applies to: "sine of x",
# "sum from i equals 1 to n of a sub i", "the root with index n, of x".
math-of = { "" }
# The range of a limit: "limit as x goes to 0 of f of x".
math-as = 조건

# Functions.
math-sine = 사인
math-cosine = 코사인
math-tangent = 탄젠트
math-cotangent = 코탄젠트
math-secant = 시컨트
math-cosecant = 코시컨트
math-arc-sine = 아크사인
math-arc-cosine = 아크코사인
math-arc-tangent = 아크탄젠트
math-hyperbolic-sine = 쌍곡사인
math-hyperbolic-cosine = 쌍곡코사인
math-hyperbolic-tangent = 쌍곡탄젠트
math-log = 로그
math-natural-log = 자연로그
math-exponential = 지수 함수
math-limit = 극한
math-maximum = 최댓값
math-minimum = 최솟값
math-supremum = 최소 상계
math-infimum = 최대 하계
math-determinant = 행렬식
math-gcd = 최대공약수
math-lcm = 최소공배수
math-mod = 모듈로

# Fences.
math-open-paren = 여는 괄호
math-close-paren = 닫는 괄호
math-open-bracket = 여는 대괄호
math-close-bracket = 닫는 대괄호
math-open-brace = 여는 중괄호
math-close-brace = 닫는 중괄호
math-open-angle = 여는 꺾쇠괄호
math-close-angle = 닫는 꺾쇠괄호
math-vertical-bar = 세로 막대
math-double-vertical-bar = 이중 세로 막대
math-absolute-value-of = 절댓값
math-end-absolute-value = 절댓값 끝
math-norm-of = 노름
math-end-norm = 노름 끝
math-floor-of = 바닥 함수
math-end-floor = 바닥 함수 끝
math-ceiling-of = 천장 함수
math-end-ceiling = 천장 함수 끝

# Tables.
math-matrix = { $rows }행 { $columns }열 행렬
math-end-matrix = 행렬 끝
math-determinant-size = { $rows }행 { $columns }열 행렬식
math-end-determinant = 행렬식 끝
math-table = { $rows }행 { $columns }열 표
math-end-table = 표 끝
math-row = { $number }행

# Operators.
math-plus = 더하기
math-minus = 빼기
math-times = 곱하기
math-divided-by = 나누기
math-plus-or-minus = 플러스 마이너스
math-minus-or-plus = 마이너스 플러스
math-factorial = 팩토리얼
math-percent = 퍼센트
math-composed-with = 합성
# The logical operator (p and q), an invisible plus ("2 and one quarter"), and the join of
# two scripts ("x with a below and b above").
math-and = 그리고
math-or = 또는
math-not = 부정
math-union = 합집합
math-intersection = 교집합
math-set-minus = 차집합
math-direct-sum = 직합
math-tensor-product = 텐서곱
math-ellipsis = 줄임표

# Relations.
math-equals = 는
math-not-equal = 는 다음과 같지 않음
math-less-than = 는 다음보다 작음
math-greater-than = 는 다음보다 큼
math-less-or-equal = 는 다음보다 작거나 같음
math-greater-or-equal = 는 다음보다 크거나 같음
math-much-less = 는 다음보다 매우 작음
math-much-greater = 는 다음보다 매우 큼
math-approximately = 는 약
math-equivalent = 는 다음과 동치
math-similar = 는 다음과 닮음
math-congruent = 는 다음과 합동
math-proportional = 는 다음에 비례
math-defined-as = 는 다음으로 정의됨
math-element-of = 는 다음의 원소
math-not-element-of = 는 다음의 원소가 아님
math-contains = 는 다음을 포함
math-subset-of = 는 다음의 부분집합
math-subset-or-equal = 는 다음의 부분집합이거나 같음
math-superset-of = 는 다음의 상위집합
math-superset-or-equal = 는 다음의 상위집합이거나 같음
math-divides = 는 다음을 나눔
math-perpendicular = 는 다음에 수직
math-parallel = 는 다음과 평행

# Arrows and logic.
math-goes-to = 는 다음으로 감
math-maps-to = 는 다음으로 대응
math-left-arrow = 왼쪽 화살표
math-up-arrow = 위쪽 화살표
math-down-arrow = 아래쪽 화살표
math-implies = 이면
math-implied-by = 는 다음으로부터 유도됨
math-if-and-only-if = 이면 그리고 그때에만
math-for-all = 모든
math-exists = 존재하는
math-therefore = 따라서
math-because = 왜냐하면

# Symbols.
math-infinity = 무한대
math-partial = 편미분
math-del = 델
math-empty-set = 공집합
math-angle = 각
math-aleph = 알레프
math-h-bar = 에이치 바
math-ell = 엘

# Letters.
math-capital = 대문자 { $letter }
math-double-struck = 칠판체 { $letter }
math-alpha = 알파
math-beta = 베타
math-gamma = 감마
math-delta = 델타
math-epsilon = 엡실론
math-zeta = 제타
math-eta = 에타
math-theta = 세타
math-iota = 요타
math-kappa = 카파
math-lambda = 람다
math-mu = 뮤
math-nu = 뉴
math-xi = 크사이
math-omicron = 오미크론
math-pi = 파이
math-rho = 로
math-sigma = 시그마
math-tau = 타우
math-upsilon = 입실론
math-phi = 피
math-chi = 카이
math-psi = 프사이
math-omega = 오메가

# Enclosures.
math-crossed-out = 취소선
math-end-crossed-out = 취소선 끝

# The roles of the parts, for navigation.
math-role-math = 수식
math-role-row = 그룹
math-role-identifier = 식별자
math-role-number = 숫자
math-role-operator = 연산자
math-role-text = 텍스트
math-role-fraction = 분수
math-role-numerator = 분자
math-role-denominator = 분모
math-role-square-root = 제곱근
math-role-root = 거듭제곱근
math-role-radicand = 근호 안
# The index of a root: the 3 of a cube root. Not a subscript.
math-role-index = 근의 지수
math-role-scripted = 첨자 포함
# The base of a part with scripts: x in "x squared".
math-role-base = 밑
math-role-subscript = 아래첨자
math-role-superscript = 위첨자
math-role-underscript = 아래
math-role-overscript = 위
math-role-pre-subscript = 왼쪽 아래첨자
math-role-pre-superscript = 왼쪽 위첨자
math-role-fenced = 괄호 묶음
math-role-table = 표
math-role-table-row = 행
math-role-table-cell = 셀
math-role-enclosed = 둘러싸임

# The errors of the parser, for logs (not shown in the UI).
math-error-not-math = 마크업에 math 요소가 없음
math-error-malformed = 수식의 마크업이 손상됨
math-error-too-deep = 수식의 중첩이 너무 깊음
math-error-too-large = 수식이 너무 큼
