//! The arithmetic of methods that PRS-000 Section 43 names: the Kano classification of a
//! feature (43.1), the tally of a Pugh concept selection (43.1), making against buying (43.2)
//! and the balance of a line (43.3). Figures only; nothing is stored.

/// The five answers of a Kano question, in the order of the evaluation table.
pub const KANO_ANSWERS: [&str; 5] = ["like", "expect", "neutral", "tolerate", "dislike"];

/// The categories of the evaluation table: attractive, one-dimensional, must-be,
/// indifferent, reverse and questionable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kano {
    Attractive,
    OneDimensional,
    MustBe,
    Indifferent,
    Reverse,
    Questionable,
}

impl Kano {
    /// The order in which a tie is broken: what the product must have comes first.
    pub const ALL: [Kano; 6] = [
        Kano::MustBe,
        Kano::OneDimensional,
        Kano::Attractive,
        Kano::Indifferent,
        Kano::Reverse,
        Kano::Questionable,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Kano::Attractive => "attractive",
            Kano::OneDimensional => "one-dimensional",
            Kano::MustBe => "must-be",
            Kano::Indifferent => "indifferent",
            Kano::Reverse => "reverse",
            Kano::Questionable => "questionable",
        }
    }
}

/// The category of one respondent's two answers: how they take it when the product has the
/// feature, and when it lacks it. `None` when an answer is not one of the five.
pub fn kano(functional: &str, dysfunctional: &str) -> Option<Kano> {
    let at = |answer: &str| KANO_ANSWERS.iter().position(|known| *known == answer);
    let (with, without) = (at(functional)?, at(dysfunctional)?);
    Some(match (with, without) {
        (0, 0) | (4, 4) => Kano::Questionable,
        (0, 4) => Kano::OneDimensional,
        (0, _) => Kano::Attractive,
        (4, _) | (_, 0) => Kano::Reverse,
        (_, 4) => Kano::MustBe,
        _ => Kano::Indifferent,
    })
}

/// What the answers for one feature say.
#[derive(Clone, Debug, PartialEq)]
pub struct KanoTally {
    pub answers: usize,
    /// The number of answers in each category, in the order of `Kano::ALL`.
    pub counts: [usize; 6],
    pub category: Kano,
    /// (attractive + one-dimensional) / (those two + must-be + indifferent).
    pub better: Option<f64>,
    /// -(one-dimensional + must-be) / the same.
    pub worse: Option<f64>,
}

pub fn kano_tally(answers: &[Kano]) -> Option<KanoTally> {
    if answers.is_empty() {
        return None;
    }
    let counts = Kano::ALL.map(|kind| answers.iter().filter(|said| **said == kind).count());
    // The first of the most frequent in the order of the tie rule.
    let most = counts.iter().copied().max().unwrap_or(0);
    let category = Kano::ALL[counts.iter().position(|count| *count == most).unwrap_or(0)];
    let [must, linear, attractive, indifferent, ..] = counts;
    let base = (must + linear + attractive + indifferent) as f64;
    Some(KanoTally {
        answers: answers.len(),
        counts,
        category,
        better: (base > 0.0).then(|| (attractive + linear) as f64 / base),
        worse: (base > 0.0).then(|| -((linear + must) as f64) / base),
    })
}

/// The scores of one concept against the datum: each is better (1), the same (0) or worse (-1)
/// with the weight of its criterion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pugh {
    pub better: usize,
    pub same: usize,
    pub worse: usize,
    /// The sum of score times weight.
    pub weighted: f64,
}

pub fn pugh(scores: &[(i8, f64)]) -> Pugh {
    scores
        .iter()
        .fold(Pugh::default(), |mut all, (score, weight)| {
            match score.signum() {
                1 => all.better += 1,
                -1 => all.worse += 1,
                _ => all.same += 1,
            }
            all.weighted += f64::from(score.signum()) * weight;
            all
        })
}

/// Making against buying, on cost alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MakeBuy {
    /// The number of pieces at which the two cost the same, when there is one above zero.
    pub equal_at: Option<f64>,
    /// The two totals at the expected number of pieces.
    pub make: Option<f64>,
    pub buy: Option<f64>,
}

pub fn make_or_buy(
    make_each: f64,
    make_fixed: f64,
    buy_each: f64,
    buy_fixed: f64,
    pieces: Option<f64>,
) -> MakeBuy {
    let difference = buy_each - make_each;
    let equal_at = (difference != 0.0)
        .then(|| (make_fixed - buy_fixed) / difference)
        .filter(|at| *at > 0.0);
    MakeBuy {
        equal_at,
        make: pieces.map(|pieces| make_fixed + make_each * pieces),
        buy: pieces.map(|pieces| buy_fixed + buy_each * pieces),
    }
}

/// The balance of a line from the seconds of work at each of its stations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Balance {
    pub stations: usize,
    pub work: f64,
    /// The seconds of the slowest station: the line gives a piece no faster.
    pub cycle: f64,
    /// Work / (stations x cycle).
    pub efficiency: f64,
    /// The fewest stations that could hold the work within the takt time.
    pub fewest: Option<usize>,
}

pub fn balance(stations: &[f64], takt: Option<f64>) -> Option<Balance> {
    let work: f64 = stations.iter().sum();
    let cycle = stations.iter().copied().fold(0.0, f64::max);
    if stations.is_empty() || cycle <= 0.0 {
        return None;
    }
    Some(Balance {
        stations: stations.len(),
        work,
        cycle,
        efficiency: work / (stations.len() as f64 * cycle),
        fewest: takt
            .filter(|takt| *takt > 0.0)
            // A whole number of takts must not be rounded up by the last binary digit.
            .map(|takt| (work / takt - 1e-9).ceil().max(1.0) as usize),
    })
}

/// The share of a function's importance over its share of the cost (value analysis). Below 1
/// the function costs more than its part in what the product is for.
pub fn value_index(importance: f64, importance_all: f64, cost: f64, cost_all: f64) -> Option<f64> {
    (importance_all > 0.0 && cost > 0.0 && cost_all > 0.0)
        .then(|| (importance / importance_all) / (cost / cost_all))
}

/// The cards of a kanban loop: the demand over the replenishment time, with the safety share,
/// in containers, rounded up.
pub fn kanban_cards(demand: f64, days: f64, container: f64, safety_percent: f64) -> Option<u64> {
    (demand > 0.0 && days > 0.0 && container > 0.0).then(|| {
        (demand * days * (1.0 + safety_percent.max(0.0) / 100.0) / container - 1e-9)
            .ceil()
            .max(1.0) as u64
    })
}

/// The class of a piece of equipment by the rule of this program: A when its failure is a high
/// matter of safety, or a high matter of quality or delivery with nothing to take over; C when
/// all three are low; B otherwise.
pub fn criticality(safety: &str, quality: &str, delivery: &str, backup: bool) -> char {
    if safety == "high" || (!backup && (quality == "high" || delivery == "high")) {
        'A'
    } else if safety == "low" && quality == "low" && delivery == "low" {
        'C'
    } else {
        'B'
    }
}

/// What is asked about one failure mode in reliability-centred maintenance.
#[derive(Clone, Copy, Debug, Default)]
pub struct Failure {
    /// Not noticed in normal work.
    pub hidden: bool,
    /// It can hurt people or the environment.
    pub safety: bool,
    /// A condition can be watched that warns in time.
    pub monitorable: bool,
    /// Restoring or replacing by age prevents it.
    pub age_related: bool,
    /// A periodic test finds the hidden failure.
    pub findable: bool,
}

/// What a simplified decision order of reliability-centred maintenance proposes.
pub fn rcm_task(failure: Failure) -> &'static str {
    if failure.monitorable {
        "condition-based task"
    } else if failure.age_related {
        "scheduled restoration or replacement"
    } else if failure.hidden && failure.findable {
        "failure-finding test"
    } else if failure.safety {
        "redesign needed"
    } else if failure.hidden {
        "no scheduled task; redesign to be considered"
    } else {
        "run to failure"
    }
}

/// Pieces cut from stock lengths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cutting {
    pub bars: usize,
    /// The share of the bought length that is not in a piece.
    pub offcut: f64,
    /// Pieces longer than the stock length, which are in no bar.
    pub too_long: usize,
}

/// Longest pieces first, each into the first bar with room for it and its cut. This finds a
/// good layout, not a proven best one.
pub fn cut(pieces: &[f64], stock: f64, kerf: f64) -> Option<Cutting> {
    if stock <= 0.0 || pieces.is_empty() {
        return None;
    }
    let mut sorted: Vec<f64> = pieces.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let kerf = kerf.max(0.0);
    let mut bars: Vec<f64> = Vec::new();
    let (mut placed, mut too_long) = (0.0, 0);
    for piece in sorted {
        if piece > stock + 1e-9 {
            too_long += 1;
            continue;
        }
        placed += piece;
        match bars
            .iter_mut()
            .find(|used| **used + kerf + piece <= stock + 1e-9)
        {
            Some(used) => *used += kerf + piece,
            None => bars.push(piece),
        }
    }
    let bought = bars.len() as f64 * stock;
    Some(Cutting {
        bars: bars.len(),
        offcut: if bought > 0.0 {
            1.0 - placed / bought
        } else {
            0.0
        },
        too_long,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kano_table_is_the_usual_one() {
        let table: Vec<String> = KANO_ANSWERS
            .iter()
            .map(|with| {
                KANO_ANSWERS
                    .iter()
                    .map(|without| match kano(with, without).unwrap() {
                        Kano::Attractive => 'A',
                        Kano::OneDimensional => 'O',
                        Kano::MustBe => 'M',
                        Kano::Indifferent => 'I',
                        Kano::Reverse => 'R',
                        Kano::Questionable => 'Q',
                    })
                    .collect()
            })
            .collect();
        assert_eq!(table, ["QAAAO", "RIIIM", "RIIIM", "RIIIM", "RRRRQ"]);
        assert_eq!(kano("like", "often"), None);
    }

    #[test]
    fn a_tie_goes_to_what_must_be_there() {
        let tally = kano_tally(&[Kano::Attractive, Kano::MustBe]).unwrap();
        assert_eq!(tally.category, Kano::MustBe);
        assert_eq!(tally.better, Some(0.5));
        assert_eq!(tally.worse, Some(-0.5));
        assert_eq!(kano_tally(&[Kano::Reverse]).unwrap().better, None);
        assert_eq!(kano_tally(&[]), None);
    }

    #[test]
    fn pugh_counts_and_weighs() {
        let found = pugh(&[(1, 3.0), (-1, 1.0), (0, 5.0), (1, 1.0)]);
        assert_eq!((found.better, found.same, found.worse), (2, 1, 1));
        assert_eq!(found.weighted, 3.0);
    }

    #[test]
    fn making_pays_above_the_number_where_the_costs_meet() {
        let found = make_or_buy(2.0, 10_000.0, 4.0, 0.0, Some(6000.0));
        assert_eq!(found.equal_at, Some(5000.0));
        assert_eq!((found.make, found.buy), (Some(22_000.0), Some(24_000.0)));
        // Dearer to make each and to set up: the two never meet.
        assert_eq!(make_or_buy(5.0, 100.0, 4.0, 0.0, None).equal_at, None);
        assert_eq!(make_or_buy(4.0, 100.0, 4.0, 0.0, None).equal_at, None);
    }

    #[test]
    fn a_line_is_as_fast_as_its_slowest_station() {
        let found = balance(&[40.0, 60.0, 50.0], Some(50.0)).unwrap();
        assert_eq!((found.stations, found.cycle, found.work), (3, 60.0, 150.0));
        assert!((found.efficiency - 150.0 / 180.0).abs() < 1e-12);
        assert_eq!(found.fewest, Some(3));
        assert_eq!(balance(&[0.3, 0.6], Some(0.3)).unwrap().fewest, Some(3));
        assert_eq!(balance(&[], None), None);
    }

    #[test]
    fn value_cards_class_task_and_cutting() {
        assert_eq!(value_index(3.0, 10.0, 60.0, 100.0), Some(0.5));
        assert_eq!(value_index(3.0, 10.0, 0.0, 100.0), None);
        // 100 a day over 2 days with 10 % in boxes of 50: 4.4, so 5 cards.
        assert_eq!(kanban_cards(100.0, 2.0, 50.0, 10.0), Some(5));
        assert_eq!(kanban_cards(100.0, 1.0, 50.0, 0.0), Some(2));
        assert_eq!(criticality("high", "low", "low", true), 'A');
        assert_eq!(criticality("low", "high", "low", false), 'A');
        assert_eq!(criticality("low", "high", "low", true), 'B');
        assert_eq!(criticality("low", "low", "low", false), 'C');
        let hidden = Failure {
            hidden: true,
            findable: true,
            ..Failure::default()
        };
        assert_eq!(rcm_task(hidden), "failure-finding test");
        let dangerous = Failure {
            safety: true,
            ..Failure::default()
        };
        assert_eq!(rcm_task(dangerous), "redesign needed");
        assert_eq!(rcm_task(Failure::default()), "run to failure");
        // 700 and 500 need a bar each; 500 and 500 share the next; 1200 fits none.
        let found = cut(&[500.0, 700.0, 500.0, 500.0, 1200.0], 1000.0, 0.0).unwrap();
        assert_eq!((found.bars, found.too_long), (3, 1));
        assert!((found.offcut - 800.0 / 3000.0).abs() < 1e-9);
        // The cut takes its width: two halves no longer share a bar.
        assert_eq!(cut(&[500.0, 500.0], 1000.0, 3.0).unwrap().bars, 2);
        assert_eq!(cut(&[1.0], 0.0, 0.0), None);
    }
}
