//! The table of words: every word that the crate speaks, with its Fluent id. The code holds
//! no English word of a formula.
//!
//! The text of each word is a message of `locales/en/math.ftl`, which the crate reads
//! through `ryn-text` (`docs/ui/text.md`). Each entry of the table is a use of `text!` with
//! the id of the message and the variables that the message takes, so that the test of
//! the text (`crates/ryn-text/tests/ui_text.rs`) checks each id and each variable. This
//! file is the only file of the crate with ids of words (`tests/words.rs` checks it). A word
//! with a variable has it in the syntax of Fluent: `the { $rows } by { $columns } matrix`.
//! The module doc of `crates/ryn-math/src/speech.rs` gives the rules that use the words.

macro_rules! words {
    ($($key:ident => text!($id:literal $(, $var:ident = $name:ident)*),)*) => {
        /// One word or group of words that a formula speaks.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Word {
            $($key,)*
        }

        impl Word {
            /// Every word, in the order of the table.
            pub const ALL: &'static [Word] = &[$(Word::$key,)*];

            /// The Fluent id of the word, for example `math-over`.
            pub fn id(self) -> &'static str {
                match self {
                    $(Word::$key => $id,)*
                }
            }

            /// The names of the variables of the word, for example `rows` and `columns`.
            pub fn variables(self) -> &'static [&'static str] {
                match self {
                    $(Word::$key => &[$($name,)*],)*
                }
            }
        }
    };
}

/// The name of the variable of a word with the number of rows of a table.
pub const ROWS: &str = "rows";
/// The name of the variable of a word with the number of columns of a table.
pub const COLUMNS: &str = "columns";
/// The name of the variable of a word with a number (a row) or an index (a root).
pub const NUMBER: &str = "number";
/// The name of the variable of a word with a letter.
pub const LETTER: &str = "letter";

words! {
    // Fractions.
    TheFraction => text!("math-fraction"),
    Over => text!("math-over"),
    EndFraction => text!("math-end-fraction"),
    // The numerators of common fractions.
    One => text!("math-one"),
    Two => text!("math-two"),
    Three => text!("math-three"),
    Four => text!("math-four"),
    Five => text!("math-five"),
    Six => text!("math-six"),
    Seven => text!("math-seven"),
    Eight => text!("math-eight"),
    Nine => text!("math-nine"),
    // The denominators of common fractions: one, and more than one.
    Half => text!("math-half"),
    Halves => text!("math-halves"),
    Third => text!("math-third"),
    Thirds => text!("math-thirds"),
    Quarter => text!("math-quarter"),
    Quarters => text!("math-quarters"),
    Fifth => text!("math-fifth"),
    Fifths => text!("math-fifths"),
    Sixth => text!("math-sixth"),
    Sixths => text!("math-sixths"),
    Seventh => text!("math-seventh"),
    Sevenths => text!("math-sevenths"),
    Eighth => text!("math-eighth"),
    Eighths => text!("math-eighths"),
    Ninth => text!("math-ninth"),
    Ninths => text!("math-ninths"),
    Tenth => text!("math-tenth"),
    Tenths => text!("math-tenths"),
    // Ordinals of roots and powers.
    Fourth => text!("math-fourth"),
    // Scripts.
    Squared => text!("math-squared"),
    Cubed => text!("math-cubed"),
    ToThe => text!("math-to-the"),
    OrdinalPower => text!("math-ordinal-power"),
    ToThePower => text!("math-to-the-power"),
    EndPower => text!("math-end-power"),
    Sub => text!("math-sub"),
    WithSubscript => text!("math-with-subscript"),
    EndSubscript => text!("math-end-subscript"),
    LeftSub => text!("math-left-sub"),
    LeftSuper => text!("math-left-super"),
    Prime => text!("math-prime"),
    DoublePrime => text!("math-double-prime"),
    TriplePrime => text!("math-triple-prime"),
    Degrees => text!("math-degrees"),
    Quantity => text!("math-quantity"),
    EndQuantity => text!("math-end-quantity"),
    Base => text!("math-base"),
    // Roots.
    SquareRootOf => text!("math-square-root-of"),
    CubeRootOf => text!("math-cube-root-of"),
    OrdinalRootOf => text!("math-ordinal-root-of"),
    IndexRootOf => text!("math-index-root-of", number = NUMBER),
    RootWithIndex => text!("math-root-with-index"),
    The => text!("math-the"),
    EndRoot => text!("math-end-root"),
    // Under and over scripts, and accents.
    With => text!("math-with"),
    Below => text!("math-below"),
    Above => text!("math-above"),
    Hat => text!("math-hat"),
    Bar => text!("math-bar"),
    Vector => text!("math-vector"),
    Tilde => text!("math-tilde"),
    Dot => text!("math-dot"),
    DoubleDot => text!("math-double-dot"),
    Check => text!("math-check"),
    Breve => text!("math-breve"),
    Underline => text!("math-underline"),
    // Large operators and limits.
    Sum => text!("math-sum"),
    Product => text!("math-product"),
    Coproduct => text!("math-coproduct"),
    Integral => text!("math-integral"),
    DoubleIntegral => text!("math-double-integral"),
    TripleIntegral => text!("math-triple-integral"),
    ContourIntegral => text!("math-contour-integral"),
    BigUnion => text!("math-big-union"),
    BigIntersection => text!("math-big-intersection"),
    From => text!("math-from"),
    To => text!("math-to"),
    OverSet => text!("math-over-set"),
    Of => text!("math-of"),
    As => text!("math-as"),
    // Functions.
    Sine => text!("math-sine"),
    Cosine => text!("math-cosine"),
    Tangent => text!("math-tangent"),
    Cotangent => text!("math-cotangent"),
    Secant => text!("math-secant"),
    Cosecant => text!("math-cosecant"),
    ArcSine => text!("math-arc-sine"),
    ArcCosine => text!("math-arc-cosine"),
    ArcTangent => text!("math-arc-tangent"),
    HyperbolicSine => text!("math-hyperbolic-sine"),
    HyperbolicCosine => text!("math-hyperbolic-cosine"),
    HyperbolicTangent => text!("math-hyperbolic-tangent"),
    Log => text!("math-log"),
    NaturalLog => text!("math-natural-log"),
    Exponential => text!("math-exponential"),
    Limit => text!("math-limit"),
    Maximum => text!("math-maximum"),
    Minimum => text!("math-minimum"),
    Supremum => text!("math-supremum"),
    Infimum => text!("math-infimum"),
    Determinant => text!("math-determinant"),
    GreatestCommonDivisor => text!("math-gcd"),
    LeastCommonMultiple => text!("math-lcm"),
    Modulo => text!("math-mod"),
    // Fences.
    OpenParen => text!("math-open-paren"),
    CloseParen => text!("math-close-paren"),
    OpenBracket => text!("math-open-bracket"),
    CloseBracket => text!("math-close-bracket"),
    OpenBrace => text!("math-open-brace"),
    CloseBrace => text!("math-close-brace"),
    OpenAngle => text!("math-open-angle"),
    CloseAngle => text!("math-close-angle"),
    VerticalBar => text!("math-vertical-bar"),
    DoubleVerticalBar => text!("math-double-vertical-bar"),
    AbsoluteValueOf => text!("math-absolute-value-of"),
    EndAbsoluteValue => text!("math-end-absolute-value"),
    NormOf => text!("math-norm-of"),
    EndNorm => text!("math-end-norm"),
    FloorOf => text!("math-floor-of"),
    EndFloor => text!("math-end-floor"),
    CeilingOf => text!("math-ceiling-of"),
    EndCeiling => text!("math-end-ceiling"),
    // Tables.
    Matrix => text!("math-matrix", rows = ROWS, columns = COLUMNS),
    EndMatrix => text!("math-end-matrix"),
    DeterminantOfSize => text!("math-determinant-size", rows = ROWS, columns = COLUMNS),
    EndDeterminant => text!("math-end-determinant"),
    Table => text!("math-table", rows = ROWS, columns = COLUMNS),
    EndTable => text!("math-end-table"),
    Row => text!("math-row", number = NUMBER),
    // Operators.
    Plus => text!("math-plus"),
    Minus => text!("math-minus"),
    Times => text!("math-times"),
    DividedBy => text!("math-divided-by"),
    PlusOrMinus => text!("math-plus-or-minus"),
    MinusOrPlus => text!("math-minus-or-plus"),
    Factorial => text!("math-factorial"),
    Percent => text!("math-percent"),
    ComposedWith => text!("math-composed-with"),
    And => text!("math-and"),
    Or => text!("math-or"),
    Not => text!("math-not"),
    Union => text!("math-union"),
    Intersection => text!("math-intersection"),
    SetMinus => text!("math-set-minus"),
    DirectSum => text!("math-direct-sum"),
    TensorProduct => text!("math-tensor-product"),
    Ellipsis => text!("math-ellipsis"),
    // Relations.
    Equals => text!("math-equals"),
    NotEqual => text!("math-not-equal"),
    LessThan => text!("math-less-than"),
    GreaterThan => text!("math-greater-than"),
    LessOrEqual => text!("math-less-or-equal"),
    GreaterOrEqual => text!("math-greater-or-equal"),
    MuchLess => text!("math-much-less"),
    MuchGreater => text!("math-much-greater"),
    Approximately => text!("math-approximately"),
    Equivalent => text!("math-equivalent"),
    Similar => text!("math-similar"),
    Congruent => text!("math-congruent"),
    Proportional => text!("math-proportional"),
    DefinedAs => text!("math-defined-as"),
    ElementOf => text!("math-element-of"),
    NotElementOf => text!("math-not-element-of"),
    Contains => text!("math-contains"),
    SubsetOf => text!("math-subset-of"),
    SubsetOrEqual => text!("math-subset-or-equal"),
    SupersetOf => text!("math-superset-of"),
    SupersetOrEqual => text!("math-superset-or-equal"),
    Divides => text!("math-divides"),
    Perpendicular => text!("math-perpendicular"),
    Parallel => text!("math-parallel"),
    // Arrows and logic.
    GoesTo => text!("math-goes-to"),
    MapsTo => text!("math-maps-to"),
    LeftArrow => text!("math-left-arrow"),
    UpArrow => text!("math-up-arrow"),
    DownArrow => text!("math-down-arrow"),
    Implies => text!("math-implies"),
    ImpliedBy => text!("math-implied-by"),
    IfAndOnlyIf => text!("math-if-and-only-if"),
    ForAll => text!("math-for-all"),
    Exists => text!("math-exists"),
    Therefore => text!("math-therefore"),
    Because => text!("math-because"),
    // Symbols.
    Infinity => text!("math-infinity"),
    Partial => text!("math-partial"),
    Del => text!("math-del"),
    EmptySet => text!("math-empty-set"),
    Angle => text!("math-angle"),
    Aleph => text!("math-aleph"),
    HBar => text!("math-h-bar"),
    Ell => text!("math-ell"),
    // Letters.
    Capital => text!("math-capital", letter = LETTER),
    DoubleStruck => text!("math-double-struck", letter = LETTER),
    Alpha => text!("math-alpha"),
    Beta => text!("math-beta"),
    Gamma => text!("math-gamma"),
    Delta => text!("math-delta"),
    Epsilon => text!("math-epsilon"),
    Zeta => text!("math-zeta"),
    Eta => text!("math-eta"),
    Theta => text!("math-theta"),
    Iota => text!("math-iota"),
    Kappa => text!("math-kappa"),
    Lambda => text!("math-lambda"),
    Mu => text!("math-mu"),
    Nu => text!("math-nu"),
    Xi => text!("math-xi"),
    Omicron => text!("math-omicron"),
    Pi => text!("math-pi"),
    Rho => text!("math-rho"),
    Sigma => text!("math-sigma"),
    Tau => text!("math-tau"),
    Upsilon => text!("math-upsilon"),
    Phi => text!("math-phi"),
    Chi => text!("math-chi"),
    Psi => text!("math-psi"),
    Omega => text!("math-omega"),
    // Enclosures.
    CrossedOut => text!("math-crossed-out"),
    EndCrossedOut => text!("math-end-crossed-out"),
    // The roles of the parts, for navigation.
    RoleMath => text!("math-role-math"),
    RoleRow => text!("math-role-row"),
    RoleIdentifier => text!("math-role-identifier"),
    RoleNumber => text!("math-role-number"),
    RoleOperator => text!("math-role-operator"),
    RoleText => text!("math-role-text"),
    RoleFraction => text!("math-role-fraction"),
    RoleNumerator => text!("math-role-numerator"),
    RoleDenominator => text!("math-role-denominator"),
    RoleSquareRoot => text!("math-role-square-root"),
    RoleRoot => text!("math-role-root"),
    RoleRadicand => text!("math-role-radicand"),
    RoleIndex => text!("math-role-index"),
    RoleScripted => text!("math-role-scripted"),
    RoleBase => text!("math-role-base"),
    RoleSubscript => text!("math-role-subscript"),
    RoleSuperscript => text!("math-role-superscript"),
    RoleUnderscript => text!("math-role-underscript"),
    RoleOverscript => text!("math-role-overscript"),
    RolePreSubscript => text!("math-role-pre-subscript"),
    RolePreSuperscript => text!("math-role-pre-superscript"),
    RoleFenced => text!("math-role-fenced"),
    RoleTable => text!("math-role-table"),
    RoleTableRow => text!("math-role-table-row"),
    RoleTableCell => text!("math-role-table-cell"),
    RoleEnclosed => text!("math-role-enclosed"),
    // The errors of the parser, for logs (not shown in the UI).
    ErrorNotMath => text!("math-error-not-math"),
    ErrorMalformed => text!("math-error-malformed"),
    ErrorTooDeep => text!("math-error-too-deep"),
    ErrorTooLarge => text!("math-error-too-large"),
}

impl Word {
    /// The text of a word without variables, from the Fluent files (`locales/`).
    pub fn text(self) -> &'static str {
        ryn_text::message(self.id())
    }

    /// The text of the word with the value of each of its variables: `values` gives each
    /// variable by its name ([`ROWS`], [`COLUMNS`], [`NUMBER`], [`LETTER`]).
    pub fn fill(self, values: &[(&str, &str)]) -> String {
        let args: Vec<(&str, ryn_text::Arg<'_>)> = values
            .iter()
            .map(|(name, value)| (*name, ryn_text::Arg::from(*value)))
            .collect();
        ryn_text::message_with(self.id(), &args)
    }

    /// The ordinal of `n` from 4 to 10 ("fourth" to "tenth"), for roots and powers.
    pub(crate) fn ordinal(n: u32) -> Option<Word> {
        Some(match n {
            4 => Word::Fourth,
            5 => Word::Fifth,
            6 => Word::Sixth,
            7 => Word::Seventh,
            8 => Word::Eighth,
            9 => Word::Ninth,
            10 => Word::Tenth,
            _ => return None,
        })
    }

    /// The numerator `n` of a common fraction, from 1 to 9.
    pub(crate) fn numerator(n: u32) -> Option<Word> {
        Some(match n {
            1 => Word::One,
            2 => Word::Two,
            3 => Word::Three,
            4 => Word::Four,
            5 => Word::Five,
            6 => Word::Six,
            7 => Word::Seven,
            8 => Word::Eight,
            9 => Word::Nine,
            _ => return None,
        })
    }

    /// The denominator `d` of a common fraction, from 2 to 10, for one or for more.
    pub(crate) fn denominator(d: u32, plural: bool) -> Option<Word> {
        let (one, more) = match d {
            2 => (Word::Half, Word::Halves),
            3 => (Word::Third, Word::Thirds),
            4 => (Word::Quarter, Word::Quarters),
            5 => (Word::Fifth, Word::Fifths),
            6 => (Word::Sixth, Word::Sixths),
            7 => (Word::Seventh, Word::Sevenths),
            8 => (Word::Eighth, Word::Eighths),
            9 => (Word::Ninth, Word::Ninths),
            10 => (Word::Tenth, Word::Tenths),
            _ => return None,
        };
        Some(if plural { more } else { one })
    }
}
