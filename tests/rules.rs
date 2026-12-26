//! The rules around the cards, hidden information, and error messages.

mod common;

use common::{end, from, ok};
use innovation::cards::CardId;
use innovation::notation::{ast::Document, parse};
use innovation::replay::replay;
use innovation::view::{Front, OptionView};
use innovation::{Game, Player, Special, Viewer};

#[track_caller]
fn fails(log: &str, message: &str) {
    match replay(log) {
        Ok(_) => panic!("accepted:\n{log}"),
        Err(e) => assert!(e.to_string().contains(message), "{e}"),
    }
}

fn seat(n: u8) -> Viewer {
    Viewer::Seat(Player::from_seat(n).unwrap())
}

// ---- The example in the grammar ----

#[test]
fn the_grammar_example_replays() {
    let grammar = include_str!("../innovation-notation.ebnf");
    let start = grammar.find("[Players \"").unwrap();
    let example = &grammar[start..];
    let example = &example[..example.find("\n\n").unwrap() + 1];
    let replayed = ok(example);
    assert_eq!(replayed.unverified, []);
    let last_turn = |viewer| {
        let text = replayed.game.record(viewer).to_string();
        text.lines().last().unwrap().to_string()
    };
    assert!(example.contains(&last_turn(Viewer::Full)));
    let for_p1 = last_turn(seat(1));
    assert!(
        !example.contains(&for_p1) && grammar.contains(&for_p1),
        "{for_p1}"
    );
}

// ---- Turns ----

#[test]
fn turns_alternate_after_a_single_first_action() {
    let start = "0. p1 m B012 (B009), p2 m B001 (B010), p3 m B004 (B003)\n";
    // Agriculture, Archery, Writing: p3 goes first.
    let log = format!("{start}1.p3 d1\n1.p1 d1 | d1\n1.p2 d1 | d1\n2.p3 d1 | d1\n2.p1 d1");
    assert!(end(&log).starts_with("2.p1/1 p3 "));
    fails(&format!("{start}1.p1 d1"), "it's 1.p3, with 1 action left");
    fails(
        &format!("{start}1.p3 d1 | d1"),
        "it's 1.p1, with 2 actions left",
    );
}

#[test]
fn draws_come_from_the_highest_top_card() {
    let position = "5.p1 p1 [R:B056 Y:B004] p2 []";
    ok(&from(position, "5.p1 d6"));
    fails(&from(position, "5.p1 d1"), "expected \"d6\", not \"d1\"");
    // Only top cards count, and an empty board draws a 1.
    ok(&from("5.p1 p1 [R:B001,B056] p2 []", "5.p1 d1"));
    ok(&from("5.p1 p1 [] p2 []", "5.p1 d1"));
    // All ten 2s are gone.
    let position = "5.p1 p1 [R:B016] p2 [] shared junk(2,2,2,2,2,2,2,2,2)";
    fails(&from(position, "5.p1 d2"), "expected \"d3\"");
    ok(&from(position, "5.p1 d3"));
}

// ---- Achievements and winning ----

#[test]
fn achieving_needs_points_and_a_top_card() {
    let position = |top: &str, score: &str| {
        format!("5.p1 p1 [{top}] score({score}) p2 [] shared available(1,2,3)")
    };
    let ages = "5.p1/1 p1 [R:B016] score(5,5) achievements(2) p2 [] shared available(1,3)";
    assert_eq!(end(&from(&position("R:B016", "5,5"), "5.p1 a 2")), ages);
    fails(
        &from(&position("R:B001", "5,5"), "5.p1 a 2"),
        "there is no 2 to choose here",
    );
    fails(
        &from(&position("R:B016", "5,4"), "5.p1 a 2"),
        "there is no 2 to choose here",
    );
}

#[test]
fn a_written_source_has_to_be_where_the_card_is() {
    let position = "5.p1 p1 [R:B001] hand(1,1) score(5) p2 [] shared available(1,3)";
    ok(&from(position, "5.p1 a 1@available"));
    fails(
        &from(position, "5.p1 a 1@hand"),
        "the card doesn't come from hand",
    );
    let position = "5.p1 p1 [Y:B004] hand(1,B012) p2 []";
    ok(&from(position, "5.p1 x B004 1:p1{r 1@hand:1; d2; s 2}"));
    fails(
        &from(position, "5.p1 x B004 1:p1{r 1@hand:3; d2; s 2}"),
        "card 3 can't be chosen here",
    );
}

#[test]
fn special_achievements_are_claimed_after_an_action() {
    // Archery, Machinery, Compass and City States all have demands.
    let position = "5.p1 p1 [R:B001 G:B030 P:B013] hand(B028) p2 []";
    let after = end(&from(position, "5.p1 m B028 {a *Monument}"));
    assert!(after.contains("achievements(*Monument)"));
    fails(
        &from(position, "5.p1 m B028"),
        "the log leaves out \"a *Monument\"",
    );
    // On someone else's turn.
    let position = "5.p1 p1 [] p2 [R:B001 Y:B028 G:B030 P:B013]";
    ok(&from(position, "5.p1 d1 {p2{a *Monument}}"));
}

/// The special achievements p1 and p2 have after p1 takes a Draw action.
fn specials_after_drawing(boards: &str) -> [Vec<Special>; 2] {
    let position = match parse(&format!("5.p1 {boards}")).unwrap() {
        Document::Position(p) => p,
        _ => unreachable!(),
    };
    let game = Game::from_position(&position).unwrap();
    let view = game.play_option(0).unwrap().view(Viewer::Public);
    [0, 1].map(|p| view.players[p].specials.clone())
}

#[test]
fn special_achievements_have_exact_thresholds() {
    use Special::*;
    let earned = |board: &str| specials_after_drawing(&format!("p1 [{board}] p2 []"))[0].clone();
    // Four top cards with demands; then only three.
    assert_eq!(earned("R:B001 Y:B028 G:B030 P:B013"), [Monument]);
    assert_eq!(earned("R:B002,B001 Y:B028 G:B030 P:B013"), []);
    // Three industry and at least that of the others; then two health.
    let three = "R^:B066,B087 Y^:B039,B019 G^:B007,B090 B^:B011,B093 P^:B035,B095";
    assert_eq!(earned(three), [Empire, Wonder]);
    let two = "R^:B017,B087 Y^:B006,B039 G^:B020,B080 B^:B073,B082 P^:B105,B065";
    assert_eq!(earned(two), [Wonder]);
    // Twelve efficiency; then eleven.
    assert_eq!(earned("R^:B107,B087 G:B091 B:B082"), [World]);
    assert_eq!(earned("R^:B107,B087 B:B082 P:B075"), []);
    // Every color splayed, but not left.
    let splayed = "R>:B001,B002 Y^:B004,B005 G/:B007,B008 B>:B010,B011 P>:B013,B014";
    assert_eq!(earned(splayed), [Wonder]);
    assert_eq!(earned(&splayed.replace("P>", "P<")), []);
    // Five top cards of at least 8; then one 7.
    let eights = "R:B076 Y:B078 G:B081 B:B082 P:B084";
    assert_eq!(earned(eights), [Universe]);
    assert_eq!(earned(&eights.replace("B076", "B066")), []);
}

#[test]
fn the_player_whose_turn_it_is_claims_last() {
    let boards = "p1 [R:B076 Y:B078 G:B081 B:B082 P:B084] p2 [R:B086 Y:B088 G:B091 B:B093 P:B095]";
    assert_eq!(
        specials_after_drawing(boards),
        [vec![], vec![Special::Universe]]
    );
}

#[test]
fn six_achievements_win_with_two_players() {
    let position = "5.p1 p1 [R:B056] score(10,10,10) achievements(1,2,3,4,5) \
                    p2 [] shared available(6)";
    let log = from(position, "5.p1 a 6\n# p1 (achievements)");
    ok(&log);
    fails(
        &log.replace("# p1", "# p2"),
        "the result is # p1 (achievements)",
    );
    fails(
        &log.replace("(achievements)", "(score)"),
        "the result is # p1 (achievements)",
    );
    let more = log.replace("# p1 (achievements)", "5.p1 d1");
    fails(&more, "the game is already over");
}

#[test]
fn drawing_past_the_last_age_ends_the_game_on_points() {
    let position = "5.p2/1 p1 [R:B106] score(1) p2 [] score(1) achievements(1) \
                    shared junk(11,11,11,11,11,11,11,11,11)";
    // Equal scores, so achievements decide.
    ok(&from(position, "5.p2 d1\n# p2 (score)"));
    let tie = position.replace(" achievements(1)", "");
    ok(&from(&tie, "5.p2 d1\n# draw (score)"));
    fails(
        &from("5.p1 p1 [] p2 []", "5.p1 d1\n# p1 (score)"),
        "isn't over yet",
    );
}

#[test]
fn the_others_play_on_after_a_concession() {
    let position = "5.p1 p1 [R:B001] hand(1) p2 [] hand(2) p3 []";
    let log = from(position, "5.p1 d1 | d1\np2 concedes\n5.p3 d1 | d1\n6.p1 d1");
    assert!(end(&log).contains("junk(2)"));
    let log = from(
        position,
        "5.p1 d1 | d1\np2 concedes\np3 concedes\n# p1 (elimination)",
    );
    ok(&log);
}

// ---- Hidden information ----

#[test]
fn views_hide_what_a_player_has_not_seen() {
    // p2 has to hand p1 a card, so p2 knows one of the two in p1's hand.
    let position = "5.p1 p1 [R:B001] hand(B008) p2 []";
    let log = from(position, "5.p1 x B001 1:!p2{d1=B004; > B004 p1.hand}");
    let game = ok(&log).game;
    let card = |n| CardId::from_number(n).unwrap();
    let hand = |viewer| game.view(viewer).players[0].hand.clone();
    assert_eq!(
        hand(seat(1)),
        [Front::Known(card(4)), Front::Known(card(8))]
    );
    assert_eq!(hand(seat(2)), [Front::Known(card(4)), Front::Hidden(1)]);
    assert_eq!(hand(Viewer::Public), [Front::Hidden(1), Front::Hidden(1)]);
    // Only p1 is told what there is to choose from.
    assert!(game.view(seat(2)).decision.is_none());
    let options = game.view(seat(1)).decision.unwrap().options;
    assert!(options.contains(&OptionView::Card(Front::Known(card(8)))));
}

#[test]
fn a_hidden_choice_makes_us_lose_track() {
    // p2 saw Agriculture go to p1, who then returns one of two 1s.
    let start = "[View \"p2\"]\n[Position \"5.p1 p1 [R:B001 Y:B004] hand(1) p2 []\"]\n";
    let demand = "5.p1 x B001 1:!p2{d1=B007; > B007 p1.hand}";
    let log = format!("{start}{demand} | x B004 1:p1{{r 1; d2; s 2}}\n");
    let game = ok(&log).game;
    assert_eq!(game.view(seat(2)).players[0].hand, [Front::Hidden(1)]);
    // Either of them can turn up later.
    ok(&format!("{log}5.p2 d1=B010 | d1=B011\n6.p1 m B007\n"));
    ok(&format!("{log}5.p2 d1=B010 | d1=B011\n6.p1 m B012\n"));
    // In p1's own log, it has to be clear which card it was.
    let own = log
        .replace("\"p2\"", "\"p1\"")
        .replace("hand(1)", "hand(B010)");
    fails(&own, "the log has to say which 1 this is");
    fails(
        &own.replace("r 1", "r B010"),
        "the log has to say which card this is: d2",
    );
    ok(&own.replace("r 1; d2; s 2", "r B010; d2=B020; s B020"));
}

#[test]
fn unknown_cards_make_choices_unverified() {
    // Does p2 have a card with prosperity? Nobody told us.
    let position = "5.p1 p1 [R:B003] p2 [] hand(1,1)";
    let replayed = ok(&from(position, "5.p1 x B003 2:p1{d1}"));
    assert_eq!(replayed.unverified.len(), 1);
    assert!(
        replayed.unverified[0]
            .message
            .contains("may have had a card")
    );
    let replayed = ok(&from(position, "5.p1 x B003 1:!p2{> 1 p1.score; d1}"));
    assert_eq!(replayed.unverified.len(), 2);
    // Naming a card settles it: The Wheel has none, Writing does.
    fails(
        &from(position, "5.p1 x B003 1:!p2{> B009 p1.score; d1}"),
        "B009 The Wheel can't be chosen here",
    );
    // If we know they have one, they can't get out of it.
    let known = position.replace("1,1", "B012,1");
    fails(
        &from(&known, "5.p1 x B003 2:p1{d1}"),
        "p2 has to choose a card to transfer to p1.score",
    );
}

// ---- Mistakes in logs ----

#[test]
fn mistakes_are_pointed_out() {
    let position = "5.p1 p1 [R:B001 B:B012] hand(B004,B007) p2 [Y:B018] hand(B009)";
    let bad = |moves: &str, message: &str| fails(&from(position, moves), message);
    bad(
        "5.p1 m B009",
        "2:6: 5.p1, action 1: B009 The Wheel can't be chosen here",
    );
    bad(
        "5.p1 d1 | x B009",
        "B009 The Wheel isn't a top card on p1's board",
    );
    bad(
        "5.p1 d1=B009",
        "B009 The Wheel can't be here: it's in p2's hand",
    );
    bad(
        "5.p1 d1=B016",
        "B016 Construction is an age 2, but this card is an age 1",
    );
    bad("5.p1 m A018", "A018: only the base set is supported so far");
    bad("5.p1 m B116", "there is no card B116");
    bad(
        "5.p1 x B012 1:p1{d2} 1:p2{d2}",
        "nobody carries out 1:p2 at this point",
    );
    bad(
        "5.p1 x B012 1:p1{d2; d2}",
        "nothing more happens here, not \"d2\"",
    );
    bad("5.p1 x B012", "the log leaves out \"d2\"");
    bad("5.p1 x B001 1:!p2{d1}", "p2 has to choose");
    bad("5.p1 x B001 1:!p2{d1; > 1 p2.hand}", "p2 has to choose");
    bad("5.p1 x B001 1:!p2{d1; > 1 hand}", "p2 has to choose");
    fails(
        &from("5.p1 p1 [Y:B018] p2 []", "5.p1 x B018"),
        "the engine doesn't know how to use B018 Canal Building yet",
    );
    fails("1.p1 d1", "has to begin with the starting melds");
    fails(
        "0. p1 m B012, p2 m B012\n1.p1 d1",
        "B012 Writing can't be here",
    );
    fails(
        "[View \"full\"]\n0. p1 m B012, p2 m B001\n1.p2 d1",
        "the card kept in hand",
    );
    let full = "[View \"full\"]\n0. p1 m B012 (B009), p2 m B001 (B010)\n1.p2 d1";
    fails(full, "the log has to say which card this is");
    ok(&format!("{full}=B002"));
}
