//! What each card does, worked out by hand from its printed text.

use innovation::replay::replay;
use innovation::state::Viewer;

/// Plays some moves from a position and compares where everything ends up.
fn check(position: &str, moves: &str, expected: &str) {
    let log = format!("[Position \"{position}\"]\n{moves}\n");
    let replayed = replay(&log).unwrap_or_else(|e| panic!("{e}\n{log}"));
    let end = replayed.game.position(Viewer::Full).to_string();
    let tidy = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(tidy(&end), tidy(expected), "\n{log}");
}

#[test]
fn b001_archery() {
    // p2 has no authority, so has to draw a 1 and hand over the highest card.
    check(
        "5.p1 p1 [R:B001] p2 [B:B012] hand(B007,B016) shared available(2,3)",
        "5.p1 x B001 1:!p2{d1=B004; > B016 p1.hand} 2:p1{j 2}",
        "5.p1/1 p1 [R:B001] hand(B016) p2 [B:B012] hand(B004,B007) shared available(3) junk(2)",
    );
    // With nothing else in hand, that's the card just drawn. No 1 or 2 to junk.
    check(
        "5.p1 p1 [R:B001] p2 [] shared available(3)",
        "5.p1 x B001 1:!p2{d1=B004; > B004 p1.hand}",
        "5.p1/1 p1 [R:B001] hand(B004) p2 [] shared available(3)",
    );
    // p2 shares the second effect but isn't subject to the demand.
    check(
        "5.p1 p1 [R:B001] p2 [R:B002] shared available(1,2,3)",
        "5.p1 x B001 2:p2{j 2} 2:p1{j 1} +p1{d1=B004}",
        "5.p1/1 p1 [R:B001] hand(B004) p2 [R:B002] shared available(3) junk(1,2)",
    );
}

#[test]
fn b002_metalworking() {
    check(
        "5.p1 p1 [R:B002] p2 []",
        "5.p1 x B002 1:p1{d1=B015; v B015; s B015; d1=B009; v B009; s B009; d1=B004; v B004}",
        "5.p1/1 p1 [R:B002] hand(B004) score(B009,B015) p2 []",
    );
}

#[test]
fn b003_oars() {
    // Writing and Clothing have prosperity, The Wheel and Agriculture don't.
    check(
        "5.p1 p1 [R:B003] p2 [] hand(B007,B009,B012)",
        "5.p1 x B003 1:!p2{> B012 p1.score; d1=B004; > B007 p1.score; d1=B015}",
        "5.p1/1 p1 [R:B003] score(B007,B012) p2 [] hand(B004,B009,B015)",
    );
    // Nothing was transferred, so p1 draws; and so does p3, who shares.
    check(
        "5.p1 p1 [R:B003] p2 [] hand(B009) p3 [P:B015]",
        "5.p1 x B003 2:p3{d1=B004} 2:p1{d1=B005} +p1{d1=B006}",
        "5.p1/1 p1 [R:B003] hand(B005,B006) p2 [] hand(B009) p3 [P:B015] hand(B004)",
    );
}

#[test]
fn b004_agriculture() {
    check(
        "5.p1 p1 [Y:B004] hand(B016) p2 []",
        "5.p1 x B004 1:p1{r B016; d3=B026; s B026}",
        "5.p1/1 p1 [Y:B004] score(B026) p2 []",
    );
    check(
        "5.p1 p1 [Y:B004] hand(B016) p2 []",
        "5.p1 x B004 1:p1{-}",
        "5.p1/1 p1 [Y:B004] hand(B016) p2 []",
    );
}

#[test]
fn b005_domestication() {
    check(
        "5.p1 p1 [Y:B005] hand(B007,B012,B016) p2 []",
        "5.p1 x B005 1:p1{m B012; d1=B009}",
        "5.p1/1 p1 [Y:B005 B:B012] hand(B007,B009,B016) p2 []",
    );
}

#[test]
fn b006_masonry() {
    // Oars and The Wheel have authority, Agriculture doesn't.
    check(
        "5.p1 p1 [R:B001,B002 Y:B006] hand(B003,B004,B009) p2 []",
        "5.p1 x B006 1:p1{m B003,B009} 2:p1{a *Monument}",
        "5.p1/1 p1 [R:B003,B001,B002 Y:B006 G:B009] hand(B004) achievements(*Monument) p2 []",
    );
    // Four red cards aren't exactly three.
    check(
        "5.p1 p1 [R:B001,B002,B016 Y:B006] hand(B003) p2 []",
        "5.p1 x B006 1:p1{m B003}",
        "5.p1/1 p1 [R:B003,B001,B002,B016 Y:B006] p2 []",
    );
}

#[test]
fn b007_clothing() {
    // Only Agriculture is of a new color. Then p1 alone has yellow and green.
    check(
        "5.p1 p1 [G:B007 B:B012] hand(B004,B011) p2 [B:B023]",
        "5.p1 x B007 1:p1{m B004} 2:p1{d1=B008; s B008; d1=B009; s B009}",
        "5.p1/1 p1 [Y:B004 G:B007 B:B012] hand(B011) score(B008,B009) p2 [B:B023]",
    );
    // p2 shares and goes first. Each then has one color the other hasn't.
    check(
        "5.p1 p1 [G:B007] p2 [B:B010] hand(B001)",
        "5.p1 x B007 1:p2{m B001} 2:p2{d1=B002; s B002; d1=B003; s B003} \
         2:p1{d1=B004; s B004} +p1{d1=B005}",
        "5.p1/1 p1 [G:B007] hand(B005) score(B004) p2 [R:B001 B:B010] score(B002,B003)",
    );
}

#[test]
fn b008_sailing() {
    check(
        "5.p1 p1 [G:B008] p2 []",
        "5.p1 x B008 1:p1{d1=B009; m B009}",
        "5.p1/1 p1 [G:B009,B008] p2 []",
    );
}

#[test]
fn b009_the_wheel() {
    check(
        "5.p1 p1 [G:B009] p2 []",
        "5.p1 x B009 1:p1{d1=B001; d1=B002}",
        "5.p1/1 p1 [G:B009] hand(B001,B002) p2 []",
    );
}

#[test]
fn b010_pottery() {
    // Two cards returned: score a 2.
    check(
        "5.p1 p1 [B:B010] hand(B007,B012,B026) p2 []",
        "5.p1 x B010 1:p1{r B026,B007; d2=B017; s B017} 2:p1{d1=B001}",
        "5.p1/1 p1 [B:B010] hand(B001,B012) score(B017) p2 []",
    );
    // Three is the limit, even with more in hand.
    check(
        "5.p1 p1 [B:B010] hand(B001,B002,B003,B004) p2 []",
        "5.p1 x B010 1:p1{r B001,B002,B003; d3=B026; s B026} 2:p1{d1=B005}",
        "5.p1/1 p1 [B:B010] hand(B004,B005) score(B026) p2 []",
    );
    check(
        "5.p1 p1 [B:B010] hand(B001) p2 []",
        "5.p1 x B010 1:p1{-} 2:p1{d1=B005}",
        "5.p1/1 p1 [B:B010] hand(B001,B005) p2 []",
    );
}

#[test]
fn b011_tools() {
    check(
        "5.p1 p1 [B:B011] hand(B007,B009,B012,B026) p2 []",
        "5.p1 x B011 1:p1{r B007,B009,B012; d3=B028; m B028} \
         2:p1{r B026; d1=B001; d1=B002; d1=B003}",
        "5.p1/1 p1 [Y:B028 B:B011] hand(B001,B002,B003) p2 []",
    );
    // Two cards can be returned (do as much as you can), but earn nothing.
    check(
        "5.p1 p1 [B:B011] hand(B007,B009) p2 []",
        "5.p1 x B011 1:p1{r B007,B009}",
        "5.p1/1 p1 [B:B011] p2 []",
    );
}

#[test]
fn b012_writing() {
    // p2 has as much concept, so shares first; p1 gets a free draw for it.
    check(
        "5.p1 p1 [B:B012] p2 [B:B011]",
        "5.p1 x B012 1:p2{d2=B016} 1:p1{d2=B017} +p1{d1=B004}",
        "5.p1/1 p1 [B:B012] hand(B004,B017) p2 [B:B011] hand(B016)",
    );
}

#[test]
fn b013_city_states() {
    // p2 has six authority and no prosperity.
    check(
        "5.p1 p1 [P:B013] p2 [G:B009 P:B015]",
        "5.p1 x B013 1:!p2{> B015 p1.board; d1=B004}",
        "5.p1/1 p1 [P:B015,B013] p2 [G:B009] hand(B004)",
    );
    // Three isn't enough.
    check(
        "5.p1 p1 [P:B013] p2 [G:B009]",
        "5.p1 x B013",
        "5.p1/1 p1 [P:B013] p2 [G:B009]",
    );
}

#[test]
fn b014_code_of_laws() {
    check(
        "5.p1 p1 [P:B014] hand(B012,B015) p2 []",
        "5.p1 x B014 1:p1{t B015; kP<}",
        "5.p1/1 p1 [P<:B014,B015] hand(B012) p2 []",
    );
    check(
        "5.p1 p1 [P:B014] hand(B012,B015) p2 []",
        "5.p1 x B014 1:p1{t B015; -}",
        "5.p1/1 p1 [P:B014,B015] hand(B012) p2 []",
    );
}

#[test]
fn b015_mysticism() {
    check(
        "5.p1 p1 [P:B015] p2 []",
        "5.p1 x B015 1:p1{d1=B013; v B013; m B013; d1=B001}",
        "5.p1/1 p1 [P:B013,B015] hand(B001) p2 []",
    );
    check(
        "5.p1 p1 [P:B015] p2 []",
        "5.p1 x B015 1:p1{d1=B001; v B001}",
        "5.p1/1 p1 [P:B015] hand(B001) p2 []",
    );
}
