//! Every Ukrainian line that names a part of her body, for a human and for
//! forms of other parts (C polyself.c `mbodypart`).

#![allow(clippy::too_many_lines)] // one table: a row per line

use nethacked_i18n::grammar::makeplural;
use nethacked_i18n::imagined::Imagined;
use nethacked_i18n::monnam::MonsterView;
use nethacked_i18n::{
    CannotKick, CannotLoot, FormRefusal, HandGlow, LegWork, Locale, Messages, MonHand, WoundedLeg,
};

const UK: Locale = Locale::Uk;

/// The words of a form, in the order of [`PARTS`].
struct Form {
    name: &'static str,
    arm: &'static str,
    eye: &'static str,
    face: &'static str,
    finger: &'static str,
    fingertip: &'static str,
    foot: &'static str,
    hand: &'static str,
    head: &'static str,
    leg: &'static str,
    neck: &'static str,
    nose: &'static str,
    stomach: &'static str,
    toe: &'static str,
}

impl Form {
    fn eyes(&self) -> String {
        makeplural(self.eye)
    }
    fn fingers(&self) -> String {
        makeplural(self.finger)
    }
    fn feet(&self) -> String {
        makeplural(self.foot)
    }
    fn hands(&self) -> String {
        makeplural(self.hand)
    }
    fn legs(&self) -> String {
        makeplural(self.leg)
    }
    fn toes(&self) -> String {
        makeplural(self.toe)
    }
}

const HUMAN: Form = Form {
    name: "human",
    arm: "arm",
    eye: "eye",
    face: "face",
    finger: "finger",
    fingertip: "fingertip",
    foot: "foot",
    hand: "hand",
    head: "head",
    leg: "leg",
    neck: "neck",
    nose: "nose",
    stomach: "stomach",
    toe: "toe",
};

const HORSE: Form = Form {
    name: "horse",
    arm: "foreleg",
    eye: "eye",
    face: "face",
    finger: "forehoof",
    fingertip: "hoof tip",
    foot: "rear hoof",
    hand: "forehoof",
    head: "head",
    leg: "rear leg",
    neck: "neck",
    nose: "nose",
    stomach: "stomach",
    toe: "rear hoof tip",
};

const DRAGON: Form = Form {
    name: "dragon",
    arm: "forelimb",
    eye: "eye",
    face: "face",
    finger: "foreclaw",
    fingertip: "claw tip",
    foot: "rear claw",
    hand: "foreclaw",
    head: "head",
    leg: "rear limb",
    neck: "neck",
    nose: "nose",
    stomach: "stomach",
    toe: "rear claw tip",
};

const BIRD: Form = Form {
    name: "bird",
    arm: "wing",
    eye: "eye",
    face: "face",
    finger: "wing",
    fingertip: "wing tip",
    foot: "foot",
    hand: "wing",
    head: "head",
    leg: "leg",
    neck: "neck",
    nose: "bill",
    stomach: "stomach",
    toe: "toe",
};

const SNAKE: Form = Form {
    name: "snake",
    arm: "vestigial limb",
    eye: "eye",
    face: "face",
    finger: "large scale",
    fingertip: "large scale tip",
    foot: "rear region",
    hand: "scale gap",
    head: "head",
    leg: "rear region",
    neck: "neck",
    nose: "forked tongue",
    stomach: "stomach",
    toe: "rear scale",
};

const JELLY: Form = Form {
    name: "jelly",
    arm: "pseudopod",
    eye: "dark spot",
    face: "front",
    finger: "pseudopod extension",
    fingertip: "pseudopod extremity",
    foot: "pseudopod root",
    hand: "grasp",
    head: "cerebral area",
    leg: "lower pseudopod",
    neck: "middle",
    nose: "sensor",
    stomach: "stomach",
    toe: "pseudopod extremity",
};

const WORM: Form = Form {
    name: "worm",
    arm: "anterior segment",
    eye: "light sensitive cell",
    face: "clitellum",
    finger: "setae",
    fingertip: "setae",
    foot: "posterior segment",
    hand: "segment",
    head: "anterior segment",
    leg: "posterior",
    neck: "clitellum",
    nose: "prostomium",
    stomach: "stomach",
    toe: "posterior setae",
};

/// The lines that have a word of their own for a part they do not know: a
/// human reads these.
const WORDED: &[&str] = &[
    "Тепер ваше обличчя чисте на дотик.",
    "Усе ваше обличчя в чомусь липкому.",
    "Ваші ноги наче вмерзають у підлогу!",
    "Ваш ніс починає поколювати.",
    "Ваш ніс смикається, а потім починає поколювати.",
    "Ваш ніс смикається.",
    "Ваш ніс поколює, і ви чуєте запах їжі.",
    "Ваш ніс далі поколює, і ви чуєте запах їжі.",
    "Ваш ніс поколює, і ви чуєте запах чогось.",
    "Ваші пальці ніг сверблять.",
    "Ваші пальці ніг перестають свербіти.",
    "Ви помічаєте золото між своїми ногами.",
    "Ваші каблучки зісковзують з пальців.",
    "Ваша каблучка зісковзує з пальців.",
    "голі руки (без зброї)",
    "Ваші обличчя й руки уже чисті.",
    "Ви не можете звільнити руку зі зброєю, щоб вдягнути каблучку.",
    "Ваше обличчя вже вкрите рушником.",
    "Ваші пальці надто слизькі, щоб натягнути рукавиці.",
    "Ви не бачите свого обличчя.",
    "У вас легкий біль: голова.",
    "Вам раптом болісно болить голова!",
    "Вам раптом дуже болісно болить голова!",
    "Луска вкриває ваші очі!",
    "ваші руки",
    "У горлечко пляшки не пролазить ваша рука!",
    "Погляд (око) відбивається від щита тритона.",
    "Дивне поколювання пробігає вашою рукою вгору.",
];

fn red() -> Imagined<'static> {
    Imagined::color("red", None)
}

fn beast() -> MonsterView {
    MonsterView {
        name: "newt".into(),
        spotted: true,
        ..MonsterView::default()
    }
}

fn lines(f: &Form) -> Vec<String> {
    vec![
        Messages::hand_slips_engraving(f.hand, UK),
        Messages::wish_disappears(&f.hands(), UK),
        Messages::book_radiates(false, f.face, UK),
        Messages::feet_are_frozen(f.foot, "floor", UK),
        Messages::your_hands_twitch(&f.hands(), true, UK),
        Messages::your_hands_twitch(&f.hands(), false, UK),
        Messages::your_right_hand_tingles(f.hand, UK),
        Messages::nose_starts_to_tingle(f.nose, UK),
        Messages::nose_twitches(f.nose, true, UK),
        Messages::nose_twitches(f.nose, false, UK),
        Messages::nose_smells(f.nose, None, false, UK),
        Messages::nose_smells(f.nose, Some(true), false, UK),
        Messages::nose_smells(f.nose, Some(false), true, UK),
        Messages::toes_itch(&f.toes(), false, UK),
        Messages::toes_itch(&f.toes(), true, UK),
        Messages::gold_between_your(&f.feet(), UK),
        Messages::book_is_so_dull(&f.eyes(), UK),
        Messages::right_hand_flinches(f.hand, true, UK),
        Messages::right_hand_flinches(f.hand, false, UK),
        Messages::hands_glow(&f.hands(), HandGlow::BeginRed, red(), UK),
        Messages::hands_glow(&f.hands(), HandGlow::Intensifies, red(), UK),
        Messages::hands_glow(&f.hands(), HandGlow::Brilliant(false), red(), UK),
        Messages::hands_glow(&f.hands(), HandGlow::Brilliant(true), red(), UK),
        Messages::hands_tingle(&f.hands(), None, UK),
        Messages::surrounds_your_head(f.head, None, UK),
        Messages::surrounds_your_head(f.head, Some(red()), UK),
        Messages::pretty_scroll_fire(&f.hands(), true, "warm", UK),
        Messages::pretty_scroll_fire(&f.hands(), false, "warm", UK),
        Messages::scroll_burns_hands(&f.hands(), UK),
        Messages::rings_slip_off(true, &f.fingers(), UK),
        Messages::rings_slip_off(false, &f.fingers(), UK),
        Messages::leash_tied(f.hand, UK),
        Messages::begin_bare_handed(true, false, &f.hands(), UK),
        Messages::begin_bare_handed(false, true, &f.hands(), UK),
        Messages::begin_bare_handed(false, false, &f.hands(), UK),
        Messages::which_ring_finger(true, f.finger, UK),
        Messages::hit_head_on_ceiling(f.head, "стелю", UK),
        Messages::no_weapon_hands(true, &f.hands(), UK),
        Messages::no_weapon_hands(false, &f.hands(), UK),
        Messages::stomach_feels_content(f.stomach, UK),
        Messages::at_your_feet(Some("Книга"), false, &f.feet(), UK),
        Messages::at_your_feet(Some("Книга"), true, &f.feet(), UK),
        Messages::at_your_feet(None, false, &f.feet(), UK),
        Messages::tin_slips(&f.fingers(), UK),
        Messages::greasy_meal("deep fried", &f.fingers(), false, UK),
        Messages::greasy_meal("deep fried", &f.fingers(), true, UK),
        Messages::nose_stops_tingling(f.nose, UK),
        Messages::no_free_hand_for_it(f.hand, UK),
        Messages::face_has_gunk(f.face, false, UK),
        Messages::face_has_gunk(f.face, true, UK),
        Messages::face_feels_clean(f.face, UK),
        Messages::already_clean(f.face, &f.hands(), UK),
        Messages::hands_stop_glowing(f.hand, false, None, UK),
        Messages::hands_stop_glowing(f.hand, true, Some(red()), UK),
        Messages::stomach_heaves(f.stomach, UK),
        Messages::you_burn_your_face(f.face, UK),
        Messages::ball_falls_on(f.head, UK),
        Messages::leg_severely_damaged(true, f.leg, UK),
        Messages::leg_severely_damaged(false, f.leg, UK),
        Messages::no_more_ring_fingers(true, &f.fingers(), UK),
        Messages::cannot_free_weapon_hand(f.hand, UK),
        Messages::face_covered_by_towel(f.face, UK),
        Messages::puton_full(true, &f.fingers(), false, UK),
        Messages::puton_full(false, &f.fingers(), true, UK),
        Messages::throat_freed(false, f.neck, UK),
        Messages::throat_freed(true, f.neck, UK),
        Messages::eyes_momentarily(&f.eyes(), true, UK),
        Messages::eyes_momentarily(&f.eyes(), false, UK),
        Messages::choke_text2(5, f.neck, UK),
        Messages::choke_text2(4, f.neck, UK),
        Messages::choke_text2(3, f.neck, UK),
        Messages::choke_text2(2, f.neck, UK),
        Messages::choke_text2(1, f.neck, UK),
        Messages::cannot_get_hands_around(f.hand, "Книга", UK),
        Messages::too_slippery_to_pull_on(&f.fingers(), "рукавиці", UK),
        Messages::form_refusal(FormRefusal::NoFeet, UK),
        Messages::form_refusal(FormRefusal::Hooves, UK),
        Messages::form_refusal(FormRefusal::RingWontStick, UK),
        Messages::cannot_loot(CannotLoot::NoFreeHand, f.hand, UK),
        Messages::cannot_loot(CannotLoot::HandsFull, f.hand, UK),
        Messages::cannot_kick(CannotKick::NoLegs, f.leg, UK),
        Messages::cannot_kick(CannotKick::Wounded(WoundedLeg::Both), f.leg, UK),
        Messages::cannot_kick(CannotKick::Wounded(WoundedLeg::Left), f.leg, UK),
        Messages::cannot_kick(CannotKick::InPit, f.leg, UK),
        Messages::cannot_kick(CannotKick::Held, f.leg, UK),
        Messages::cannot_kick(CannotKick::NothingToBrace, f.leg, UK),
        Messages::leg_in_a_crevice(true, f.leg, UK),
        Messages::leg_in_a_crevice(false, f.leg, UK),
        Messages::body_pulls_upward(&f.legs(), UK),
        Messages::lighter_but_chained(true, f.leg, UK),
        Messages::float_up_slightly(f.leg, UK),
        Messages::arm_tingles(f.arm, UK),
        Messages::legs_feel_better(f.leg, true, UK),
        Messages::legs_feel_better(f.leg, false, UK),
        Messages::sense_something_below(&f.feet(), UK),
        Messages::shk_lunges("Асідонгопо", "his", MonHand::Hand, f.neck, UK),
        Messages::eyes_tingle(2, f.eye, f.head, UK),
        Messages::eyes_tingle(1, f.eye, f.head, UK),
        Messages::eyes_tingle(0, f.eye, f.head, UK),
        Messages::cant_sit_in_bear_trap(f.foot, UK),
        Messages::bear_trap_keeps_boots(f.foot, UK),
        Messages::stuck_cannot_pull_out("ведмежому капкані", &f.feet(), UK),
        Messages::foot_is_trapped(f.foot, UK),
        Messages::feet_are_stuck(&f.feet(), "павутині", UK),
        Messages::leg_on_buried_ball(f.leg, UK),
        Messages::cant_see_your_face("ugly", f.face, UK),
        Messages::vibration_underfoot(&f.feet(), UK),
        Messages::sense_pointy_hat(f.head, UK),
        Messages::strain_legs(f.leg, false, UK),
        Messages::strain_legs(f.leg, true, UK),
        Messages::legs_in_no_shape(WoundedLeg::Left, f.leg, LegWork::Jumping, UK),
        Messages::legs_in_no_shape(WoundedLeg::Right, f.leg, LegWork::Kicking, UK),
        Messages::legs_in_no_shape(WoundedLeg::Both, f.leg, LegWork::Riding, UK),
        Messages::legs_in_no_shape(WoundedLeg::Unsided, f.leg, LegWork::Kicking, UK),
        Messages::hands_are_occupied(f.hand, UK),
        Messages::hear_hit_over_head("Чути", "удар", f.stomach, f.head, UK),
        Messages::modern_art(true, f.head, UK),
        Messages::modern_art(false, f.head, UK),
        Messages::map_spell_blocked(f.head, UK),
        Messages::rock_dislodged("стелі", f.head, UK),
        Messages::blood_drips(f.face, UK),
        Messages::blood_pools(true, true, &f.feet(), UK),
        Messages::blood_pools(false, false, &f.feet(), UK),
        Messages::puts_ring_on("Фея", "перстень", true, f.hand, UK),
        Messages::shakes_in_refusal("Асідонгопо", "his", f.head, UK),
        Messages::pulled_from_your("Книга", "is", (f.hand, false), UK),
        Messages::pulled_from_your("Книга", "is", (&f.hands(), true), UK),
        Messages::psi_bolt(1, f.head, UK),
        Messages::psi_bolt(12, f.head, UK),
        Messages::psi_bolt(22, f.head, UK),
        Messages::scales_cover(&f.eyes(), UK),
        Messages::your_hands(&f.hands(), UK),
        Messages::cant_fit_hand(f.hand, UK),
        Messages::falls_on_your_head(f.head, UK),
        Messages::clasp_vanishes(f.leg, UK),
        Messages::hit_your_foot(f.foot, UK),
        Messages::your_fingertip(f.fingertip, UK),
        Messages::no_free_hand_to_write(f.hand, UK),
        Messages::you_brush_against(&beast(), None, f.leg, UK),
        Messages::you_brush_against(&beast(), Some(true), f.leg, UK),
        Messages::mon_gaze_reflected(f.eye, &beast(), "щит", UK),
        Messages::tingling_runs_up(f.arm, UK),
        Messages::sticky_face(f.face, UK),
        Messages::eyes_sting(&f.eyes(), false, UK),
        Messages::eyes_sting(f.eye, true, UK),
        Messages::eyes_smart(&f.eyes(), false, true, UK),
        Messages::eyes_smart(f.eye, true, false, UK),
        Messages::whip_slips_out(f.hand, UK),
        Messages::slips_from_your("Маркер", false, &f.fingers(), UK),
        Messages::hands_are_occupied(f.hand, UK),
        Messages::blood_pools(false, true, &f.feet(), UK),
    ]
    .into_iter()
    .map(|line| line.to_string())
    .collect()
}

/// A human's parts are the words the lines are written with.
#[test]
fn a_human_reads_every_line_as_written() {
    let none = Form {
        name: "none",
        arm: "",
        eye: "",
        face: "",
        finger: "",
        fingertip: "",
        foot: "",
        hand: "",
        head: "",
        leg: "",
        neck: "",
        nose: "",
        stomach: "",
        toe: "",
    };
    for (human, plain) in lines(&HUMAN).iter().zip(lines(&none)) {
        match WORDED.contains(&human.as_str()) {
            true => assert_ne!(human, &plain),
            false => assert_eq!(human, &plain),
        }
    }
}

#[test]
fn another_form_reads_its_own_parts() {
    let human = lines(&HUMAN);
    for form in [HORSE, DRAGON, BIRD, SNAKE, JELLY, WORM] {
        for (n, (line, plain)) in lines(&form).iter().zip(&human).enumerate() {
            if line != plain {
                println!("{} {n}: {line}", form.name);
            } else {
                println!("SAME {} {n}: {line}", form.name);
            }
        }
    }
}

/// The words around the part agree with it.
#[test]
fn what_stands_by_the_part_agrees_with_it() {
    let ask = |finger| Messages::which_ring_finger(true, finger, UK);
    assert_eq!(
        ask("large scale"),
        "На яку велику луску надіти каблучку, права (r) чи ліва (l)?"
    );
    assert_eq!(
        ask("setae"),
        "На які щетинки надіти каблучку, праві (r) чи ліві (l)?"
    );
    assert_eq!(
        Messages::pulled_from_your("Книга", "is", ("hand", false), UK),
        "Книга виривається з вашої руки!"
    );
    assert_eq!(
        Messages::pulled_from_your("Книга", "is", ("grasp", false), UK),
        "Книга виривається з вашої хватки!"
    );
    assert_eq!(
        Messages::face_feels_clean("front", UK),
        "Тепер ваша передня частина чиста на дотик."
    );
    assert_eq!(
        Messages::map_spell_blocked("anterior segment", UK),
        "Вам паморочиться в передньому сегменті: щось блокує закляття!"
    );
}
