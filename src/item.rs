// item — props, and what can become of them. An item is a form (coal, a
// present, a star, a snowman) plus what's hidden inside it, if it's a present.
// What can happen to it is one table of rules: this form, this verb, these
// weighted outcomes. Stories are chains through the table that nobody wrote:
// coal is wrapped, the present is kicked, unwrapped, the coal magicked into a
// star, the star kicked about a while and finally hung on a tree. Adding a gag
// is mostly adding rows. Each rule also says how the deed feels (feeling::Event),
// so whoever did it, suffered it or saw it can react.

#![allow(dead_code)]

use crate::feeling::Event;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Form {
    Coal, Present, Star, Toy, Horn, Bauble, Shards, Ash,
    Snowman, HeadlessSnowman, SnowHead,
    Tree, BurningTree, Firework,
    CandyCane, Chocolates, Snowball, SnowballPile,
    TreeSkirt, // what a polar bear leaves of an elf: perfectly round, red; a tree may be stood on it
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verb {
    Wrap,   // put it in a box (the box remembers what's inside)
    Unwrap, // open a present
    Magic,  // elf magic on coal
    Kick, Hammer, Burn, Hang, Steal, Knock, Light, Slip,
    Eat,     // food (and, rarely, elves: a puppet rule, not here)
    Scratch, // a bear's back against a decorated tree: ornaments scatter
    Plant,   // stick it in the snow: a penguin's candy-cane landscaping
    Pile,    // a polar bear heaps snowballs, for a fight
    Throw,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    Become(Form),           // the item changes form
    Wrapped,                // becomes a Present with the old form inside
    Reveal,                 // a present opens: becomes what was inside
    Split(Form, Form),      // becomes the first, and drops a new item of the second (snowman -> headless + head)
    Ignite(Form),           // stays itself, and the nearest item of this form catches fire (the 1 in 4 firework)
    Gone(Exit),             // leaves the stage
    Same,                   // nothing happens (a dud, a fizzle, a shrug)
    Adorn,                  // becomes part of the tree it was hung on (the tree remembers it)
    Scatter,                // the tree's ornaments fall off as loose items; the tree stays
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit { OffStage, Fade, Ash }

pub struct Rule {
    pub form: Form,
    pub verb: Verb,
    pub odds: &'static [(f32, Outcome)], // weights sum to 1
    pub feels: Event,                    // how the deed lands on doer, victim and witnesses
}

use Outcome::*;
const fn ev(bang: f32, good: f32) -> Event { Event { bang, good } }

// roadmap: the opening brief's coal chain, the Yorick setup and the firework,
// as rows. Odds are first guesses to tune by watching.
pub static RULES: &[Rule] = &[
    // coal's life
    Rule { form: Form::Coal, verb: Verb::Burn, odds: &[(1.0, Gone(Exit::Ash))], feels: ev(0.2, 0.1) },
    Rule { form: Form::Coal, verb: Verb::Wrap, odds: &[(1.0, Wrapped)], feels: ev(0.1, 0.0) },
    Rule { form: Form::Coal, verb: Verb::Magic, odds: &[(0.4, Become(Form::Star)), (0.25, Become(Form::Toy)), (0.2, Become(Form::Horn)), (0.15, Same)], feels: ev(0.5, 0.6) },
    Rule { form: Form::Present, verb: Verb::Unwrap, odds: &[(1.0, Reveal)], feels: ev(0.3, 0.0) }, // how it feels depends on what's inside: the scene appraises the reveal
    Rule { form: Form::Present, verb: Verb::Kick, odds: &[(0.8, Same), (0.2, Reveal)], feels: ev(0.4, -0.2) },
    Rule { form: Form::Present, verb: Verb::Burn, odds: &[(1.0, Gone(Exit::Ash))], feels: ev(0.6, -0.5) },
    Rule { form: Form::Present, verb: Verb::Steal, odds: &[(1.0, Gone(Exit::OffStage))], feels: ev(0.4, -0.6) },
    Rule { form: Form::Star, verb: Verb::Kick, odds: &[(0.9, Same), (0.1, Become(Form::Shards))], feels: ev(0.3, -0.1) },
    Rule { form: Form::Star, verb: Verb::Hang, odds: &[(1.0, Gone(Exit::Fade))], feels: ev(0.5, 0.8) }, // on the tree: the tree keeps it now
    Rule { form: Form::Toy, verb: Verb::Hammer, odds: &[(0.7, Become(Form::Shards)), (0.3, Same)], feels: ev(0.7, -0.6) },
    Rule { form: Form::Toy, verb: Verb::Wrap, odds: &[(1.0, Wrapped)], feels: ev(0.1, 0.2) },
    Rule { form: Form::Toy, verb: Verb::Steal, odds: &[(1.0, Gone(Exit::OffStage))], feels: ev(0.4, -0.6) },
    Rule { form: Form::Bauble, verb: Verb::Slip, odds: &[(0.85, Become(Form::Shards)), (0.15, Same)], feels: ev(0.8, -0.5) },
    Rule { form: Form::Shards, verb: Verb::Slip, odds: &[(1.0, Same)], feels: ev(0.6, -0.4) },
    // poor Yorick: a head only exists if something knocked it off
    Rule { form: Form::Snowman, verb: Verb::Knock, odds: &[(1.0, Split(Form::HeadlessSnowman, Form::SnowHead))], feels: ev(0.6, -0.3) },
    Rule { form: Form::SnowHead, verb: Verb::Kick, odds: &[(0.7, Same), (0.3, Gone(Exit::Fade))], feels: ev(0.3, -0.2) },
    // fireworks: 1 in 4 lights a tree
    Rule { form: Form::Firework, verb: Verb::Light, odds: &[(0.75, Gone(Exit::Fade)), (0.25, Ignite(Form::Tree))], feels: ev(1.0, 0.3) },
    Rule { form: Form::Tree, verb: Verb::Burn, odds: &[(1.0, Become(Form::BurningTree))], feels: ev(0.9, -0.7) },
    // trees and what bears do to them
    Rule { form: Form::Tree, verb: Verb::Scratch, odds: &[(0.8, Scatter), (0.2, Same)], feels: ev(0.6, -0.4) },
    Rule { form: Form::Bauble, verb: Verb::Hang, odds: &[(1.0, Adorn)], feels: ev(0.2, 0.5) },
    Rule { form: Form::CandyCane, verb: Verb::Hang, odds: &[(1.0, Adorn)], feels: ev(0.2, 0.4) },
    // food, landscaping, snowball fights
    Rule { form: Form::CandyCane, verb: Verb::Eat, odds: &[(1.0, Gone(Exit::Fade))], feels: ev(0.2, -0.1) },
    Rule { form: Form::Chocolates, verb: Verb::Eat, odds: &[(1.0, Gone(Exit::Fade))], feels: ev(0.2, -0.1) },
    Rule { form: Form::CandyCane, verb: Verb::Plant, odds: &[(1.0, Same)], feels: ev(0.1, 0.0) }, // whimsy: neither naughty nor nice
    Rule { form: Form::Chocolates, verb: Verb::Wrap, odds: &[(1.0, Wrapped)], feels: ev(0.1, 0.3) },
    Rule { form: Form::Snowball, verb: Verb::Pile, odds: &[(1.0, Become(Form::SnowballPile))], feels: ev(0.1, 0.0) },
    Rule { form: Form::Snowball, verb: Verb::Throw, odds: &[(0.6, Gone(Exit::Fade)), (0.4, Same)], feels: ev(0.5, -0.1) },
    Rule { form: Form::SnowballPile, verb: Verb::Kick, odds: &[(1.0, Become(Form::Snowball))], feels: ev(0.4, -0.2) },
    Rule { form: Form::Snowman, verb: Verb::Kick, odds: &[(0.6, Same), (0.4, Split(Form::HeadlessSnowman, Form::SnowHead))], feels: ev(0.5, -0.3) },
    Rule { form: Form::TreeSkirt, verb: Verb::Plant, odds: &[(1.0, Same)], feels: ev(0.3, 0.2) }, // a tree is stood on it (the scene spawns the tree)
];

// ---------------------------------------------------------------- who does what

use crate::pantin::Kind;

/// Who may do which verb, and how much it appeals (0 never .. 1 can't resist).
/// Feelings scale appeal later; this is the kind's nature.
pub struct Knack { pub kind: Kind, pub verb: Verb, pub appeal: f32 }

// roadmap: the kinds' natures, from the user (session 2).
//   Penguins: any mischief, never a good deed (enforced by `may`, from each
//     rule's own Event, so new rules sort themselves); they knock heads off
//     snowmen, steal, kick; they plant candy canes about the landscape
//     (whimsy, good = 0, allowed). Mostly they belly-slide and stop upright
//     (gait, not here). Elves race them (a gag, not a verb).
//   Polar bears: wander; whatever is in the path gets a kick; scratch their
//     backs on decorated trees; tall enough to put the star on top; heap
//     snowballs for fights; eat candy canes and chocolates (and rarely an elf,
//     which leaves a tree skirt: a puppet rule, still to design).
//     They open presents too, but only those with food inside: a bear's nose
//     knows, so it's decided by the contents, never by the wrapping.
//   Elves: nearly everything, by mood. Scattered baubles are loose items like
//     any other, so elves hang them on whatever tree is near: bears scatter,
//     elves redecorate, forever (the work never ends).
pub static KNACKS: &[Knack] = &[
    Knack { kind: Kind::Penguin, verb: Verb::Knock, appeal: 0.8 },
    Knack { kind: Kind::Penguin, verb: Verb::Steal, appeal: 0.6 },
    Knack { kind: Kind::Penguin, verb: Verb::Kick, appeal: 0.4 },
    Knack { kind: Kind::Penguin, verb: Verb::Plant, appeal: 0.3 },
    Knack { kind: Kind::Penguin, verb: Verb::Hang, appeal: 0.5 }, // a good deed: `may` refuses it, the test proves it
    Knack { kind: Kind::PolarBear, verb: Verb::Kick, appeal: 0.9 },
    Knack { kind: Kind::PolarBear, verb: Verb::Scratch, appeal: 0.4 },
    Knack { kind: Kind::PolarBear, verb: Verb::Hang, appeal: 0.2 },
    Knack { kind: Kind::PolarBear, verb: Verb::Pile, appeal: 0.3 },
    Knack { kind: Kind::PolarBear, verb: Verb::Eat, appeal: 0.9 },
    Knack { kind: Kind::PolarBear, verb: Verb::Unwrap, appeal: 0.9 }, // only presents that smell of food: see `may`
    Knack { kind: Kind::Elf, verb: Verb::Wrap, appeal: 0.5 },
    Knack { kind: Kind::Elf, verb: Verb::Unwrap, appeal: 0.8 },
    Knack { kind: Kind::Elf, verb: Verb::Magic, appeal: 0.3 },
    Knack { kind: Kind::Elf, verb: Verb::Kick, appeal: 0.4 },
    Knack { kind: Kind::Elf, verb: Verb::Hammer, appeal: 0.3 },
    Knack { kind: Kind::Elf, verb: Verb::Burn, appeal: 0.3 },
    Knack { kind: Kind::Elf, verb: Verb::Hang, appeal: 0.6 },
    Knack { kind: Kind::Elf, verb: Verb::Light, appeal: 0.3 },
    Knack { kind: Kind::Elf, verb: Verb::Throw, appeal: 0.5 },
    Knack { kind: Kind::Elf, verb: Verb::Plant, appeal: 0.4 },
    Knack { kind: Kind::Elf, verb: Verb::Eat, appeal: 0.3 },
];

/// How high a deed must reach (world units; an elf is about 1 tall). The star
/// goes on the top of the tree: bears reach it, elves need help (a ladder, a
/// stack of elves, magic: gags for later).
pub fn reach_needed(form: Form, verb: Verb) -> f32 {
    match (form, verb) { (Form::Star, Verb::Hang) => 2.2, (_, Verb::Hang) => 1.2, _ => 0.0 }
}

/// How high each kind reaches.
pub fn reach_of(kind: Kind) -> f32 {
    match kind { Kind::Elf => 1.3, Kind::Penguin => 0.7, Kind::Reindeer => 1.8, Kind::PolarBear => 2.6 }
}

pub fn is_food(f: Form) -> bool { matches!(f, Form::CandyCane | Form::Chocolates) }

// roadmap: the appeal of `kind` doing `verb` to an item of `form` (with
// `inside` hidden in it, if a present), or 0 if it may not: no knack, no rule,
// out of reach, (penguins) the deed would be good, or (bears) a present that
// doesn't smell of food.
pub fn may(kind: Kind, form: Form, inside: Option<Form>, verb: Verb) -> f32 {
    let Some(k) = KNACKS.iter().find(|k| k.kind == kind && k.verb == verb) else { return 0.0 };
    let Some(r) = rule(form, verb) else { return 0.0 };
    if reach_needed(form, verb) > reach_of(kind) { return 0.0; }
    if kind == Kind::Penguin && r.feels.good > 0.0 { return 0.0; }
    if kind == Kind::PolarBear && verb == Verb::Unwrap && !inside.is_some_and(is_food) { return 0.0; }
    k.appeal
}

/// The rule for this form and verb, if the table has one (no rule: the verb isn't offered).
pub fn rule(form: Form, verb: Verb) -> Option<&'static Rule> {
    RULES.iter().find(|r| r.form == form && r.verb == verb)
}

// roadmap: walk the cumulative weights until they pass `roll` (0..1). The
// last outcome catches any rounding shortfall.
pub fn pick(r: &Rule, roll: f32) -> Outcome {
    let mut acc = 0.0;
    for &(w, o) in r.odds {
        acc += w;
        if roll < acc { return o; }
    }
    r.odds.last().map_or(Same, |&(_, o)| o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_s_odds_sum_to_one_and_no_rule_is_duplicated() {
        for (i, r) in RULES.iter().enumerate() {
            let sum: f32 = r.odds.iter().map(|o| o.0).sum();
            assert!((sum - 1.0).abs() < 1e-5, "{:?} {:?}: {sum}", r.form, r.verb);
            assert!(RULES[..i].iter().all(|q| (q.form, q.verb) != (r.form, r.verb)), "{:?} {:?} twice", r.form, r.verb);
        }
    }

    // roadmap: breadth-first over forms, following every outcome; a present
    // is treated as able to reveal any wrappable form. Coal must reach a star
    // that can be hung, and a snowman must reach Yorick's head.
    #[test]
    fn coal_can_end_up_a_star_on_the_tree_and_a_snowman_can_lose_its_head() {
        fn reach(start: Form) -> Vec<Form> {
            let mut seen = vec![start];
            let mut k = 0;
            while k < seen.len() {
                let f = seen[k];
                for r in RULES.iter().filter(|r| r.form == f) {
                    for &(_, o) in r.odds {
                        let next: Vec<Form> = match o {
                            Become(g) => vec![g],
                            Wrapped => vec![Form::Present],
                            Reveal => vec![Form::Coal, Form::Toy],
                            Split(a, b) => vec![a, b],
                            _ => vec![],
                        };
                        for g in next { if !seen.contains(&g) { seen.push(g); } }
                    }
                }
                k += 1;
            }
            seen
        }
        let coal = reach(Form::Coal);
        assert!(coal.contains(&Form::Star) && rule(Form::Star, Verb::Hang).is_some());
        assert!(reach(Form::Snowman).contains(&Form::SnowHead));
    }

    #[test]
    fn picking_follows_the_weights() {
        let r = rule(Form::Firework, Verb::Light).unwrap();
        let lit = (0..1000).filter(|k| matches!(pick(r, *k as f32 / 1000.0), Ignite(_))).count();
        assert_eq!(lit, 250);
        assert_eq!(pick(r, 0.99999), Ignite(Form::Tree));
        assert_eq!(rule(Form::Ash, Verb::Kick).map(|r| r.verb), None, "ash affords nothing");
    }

    #[test]
    fn penguins_never_do_a_good_deed() {
        for r in RULES {
            if may(Kind::Penguin, r.form, None, r.verb) > 0.0 {
                assert!(r.feels.good <= 0.0, "a penguin {:?}s a {:?}, which is nice", r.verb, r.form);
            }
        }
        assert!(may(Kind::Penguin, Form::Snowman, None, Verb::Knock) > 0.0, "but heads come off");
        assert!(may(Kind::Penguin, Form::CandyCane, None, Verb::Plant) > 0.0, "and candy canes go in");
    }

    #[test]
    fn only_a_bear_reaches_the_treetop_star_and_bears_eat_the_sweets() {
        assert!(may(Kind::PolarBear, Form::Star, None, Verb::Hang) > 0.0);
        assert_eq!(may(Kind::Elf, Form::Star, None, Verb::Hang), 0.0, "elves need a ladder");
        assert!(may(Kind::Elf, Form::Bauble, None, Verb::Hang) > 0.0, "baubles are in reach");
        assert!(may(Kind::PolarBear, Form::CandyCane, None, Verb::Eat) > 0.0 && may(Kind::PolarBear, Form::Chocolates, None, Verb::Eat) > 0.0);
        assert!(may(Kind::PolarBear, Form::Tree, None, Verb::Scratch) > 0.0);
    }

    #[test]
    fn a_bear_opens_only_the_presents_that_smell_of_food() {
        assert!(may(Kind::PolarBear, Form::Present, Some(Form::Chocolates), Verb::Unwrap) > 0.0);
        assert!(may(Kind::PolarBear, Form::Present, Some(Form::CandyCane), Verb::Unwrap) > 0.0);
        assert_eq!(may(Kind::PolarBear, Form::Present, Some(Form::Coal), Verb::Unwrap), 0.0);
        assert_eq!(may(Kind::PolarBear, Form::Present, None, Verb::Unwrap), 0.0, "an empty box smells of nothing");
        assert!(may(Kind::Elf, Form::Present, Some(Form::Coal), Verb::Unwrap) > 0.0, "elves open anything");
    }
}
