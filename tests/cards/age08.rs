use crate::check;
use crate::common::{from, ok};
use innovation::{Player, Reason};

#[test]
fn b076_flight() {
    // Red isn't splayed up yet, so only the second effect offers anything.
    check(
        "5.p1 p1 [R<:B076,B001 Y:B004,B006] p2 []",
        "5.p1 x B076 2:p1{kR^}",
        "5.p1/1 p1 [R^:B076,B001 Y:B004,B006] p2 []",
    );
    check(
        "5.p1 p1 [R:B076,B001 Y:B004,B006] p2 []",
        "5.p1 x B076 2:p1{-}",
        "5.p1/1 p1 [R:B076,B001 Y:B004,B006] p2 []",
    );
    check(
        "5.p1 p1 [R^:B076,B001 Y:B004,B006] p2 []",
        "5.p1 x B076 1:p1{kY^}",
        "5.p1/1 p1 [R^:B076,B001 Y^:B004,B006] p2 []",
    );
    check(
        "5.p1 p1 [R^:B076,B001 Y:B004,B006] p2 []",
        "5.p1 x B076 1:p1{-}",
        "5.p1/1 p1 [R^:B076,B001 Y:B004,B006] p2 []",
    );
}

#[test]
fn b077_mobility() {
    // Red and Invention (industry) are exempt. Societies, uncovered by the
    // first transfer, wasn't a top card when the two were picked.
    check(
        "5.p1 p1 [R:B077] p2 [R:B016 Y:B004 G:B040 B:B022 P:B035,B055]",
        "5.p1 x B077 1:!p2{> B035 p1.score; > B022 p1.score; d8=B078}",
        "5.p1/1 p1 [R:B077] score(B022,B035) p2 [R:B016 Y:B004 G:B040 P:B055] hand(B078)",
    );
    // A tie between three.
    check(
        "5.p1 p1 [R:B077] p2 [Y:B004 B:B012 P:B015]",
        "5.p1 x B077 1:!p2{> B015 p1.score; > B004 p1.score; d8=B078}",
        "5.p1/1 p1 [R:B077] score(B004,B015) p2 [B:B012] hand(B078)",
    );
    check(
        "5.p1 p1 [R:B077] p2 [B:B022]",
        "5.p1 x B077 1:!p2{> B022 p1.score; d8=B078}",
        "5.p1/1 p1 [R:B077] score(B022) p2 [] hand(B078)",
    );
    check(
        "5.p1 p1 [R:B077] p2 [R:B016 G:B040]",
        "5.p1 x B077",
        "5.p1/1 p1 [R:B077] p2 [R:B016 G:B040]",
    );
}

#[test]
fn b078_antibiotics() {
    // Three cards of two values: four 8s.
    check(
        "5.p1 p1 [Y:B078] hand(B001,B002,B016,B026) p2 []",
        "5.p1 x B078 1:p1{r B001,B002,B016; d8=B076; d8=B077; d8=B079; d8=B080}",
        "5.p1/1 p1 [Y:B078] hand(B026,B076,B077,B079,B080) p2 []",
    );
    check(
        "5.p1 p1 [Y:B078] hand(B001,B016) p2 []",
        "5.p1 x B078 1:p1{r B001; d8=B076; d8=B077}",
        "5.p1/1 p1 [Y:B078] hand(B016,B076,B077) p2 []",
    );
    check(
        "5.p1 p1 [Y:B078] hand(B001) p2 []",
        "5.p1 x B078 1:p1{-}",
        "5.p1/1 p1 [Y:B078] hand(B001) p2 []",
    );
    check(
        "5.p1 p1 [Y:B078] p2 []",
        "5.p1 x B078",
        "5.p1/1 p1 [Y:B078] p2 []",
    );
}

#[test]
fn b079_skyscrapers() {
    check(
        "5.p1 p1 [Y:B079] p2 [R:B016 B:B082,B022,B012,B010]",
        "5.p1 x B079 1:!p2{> B082 p1.board; s B022; r B012,B010; > B079 p1.hand}",
        "5.p1/1 p1 [B:B082] hand(B079) p2 [R:B016] score(B022)",
    );
    // Nothing else of that color. By p3's turn, Skyscrapers is no top card.
    check(
        "5.p1 p1 [Y:B079] p2 [B:B082] p3 [P:B075]",
        "5.p1 x B079 1:!p2{> B082 p1.board; > B079 p1.hand} 1:!p3{> B075 p1.board}",
        "5.p1/1 p1 [B:B082 P:B075] hand(B079) p2 [] p3 []",
    );
    // No efficiency, so nothing follows.
    check(
        "5.p1 p1 [Y:B079] p2 [R:B016 B:B012,B010]",
        "5.p1 x B079",
        "5.p1/1 p1 [Y:B079] p2 [R:B016 B:B012,B010]",
    );
}

#[test]
fn b080_corporations() {
    check(
        "5.p1 p1 [G:B080] p2 [R:B047]",
        "5.p1 x B080 1:!p2{> B047 p1.score; d8=B076; m B076} 2:p1{d8=B078; m B078}",
        "5.p1/1 p1 [Y:B078 G:B080] score(B047) p2 [R:B076]",
    );
    // A green card with industry is exempt.
    check(
        "5.p1 p1 [G:B080] p2 [G:B040]",
        "5.p1 x B080 2:p1{d8=B078; m B078}",
        "5.p1/1 p1 [Y:B078 G:B080] p2 [G:B040]",
    );
    // p2 has enough industry to share rather than be demanded of.
    check(
        "5.p1 p1 [G:B080] p2 [R:B036]",
        "5.p1 x B080 2:p2{d8=B078; m B078} 2:p1{d8=B076; m B076} +p1{d8=B079}",
        "5.p1/1 p1 [R:B076 G:B080] hand(B079) p2 [R:B036 Y:B078]",
    );
}

#[test]
fn b081_mass_media() {
    check(
        "5.p1 p1 [G:B081 P:B015,B013] hand(B001) score(B016,B026) p2 [] score(B017,B027)",
        "5.p1 x B081 1:p1{r B001; c 2; r B017,B016} 2:p1{kP^}",
        "5.p1/1 p1 [G:B081 P^:B015,B013] score(B026) p2 [] score(B027)",
    );
    // No score card has that value.
    check(
        "5.p1 p1 [G:B081] hand(B001) score(B016) p2 []",
        "5.p1 x B081 1:p1{r B001; c 9}",
        "5.p1/1 p1 [G:B081] score(B016) p2 []",
    );
    check(
        "5.p1 p1 [G:B081 P:B015,B013] hand(B001) score(B016) p2 []",
        "5.p1 x B081 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [G:B081 P:B015,B013] hand(B001) score(B016) p2 []",
    );
}

#[test]
fn b082_quantum_theory() {
    check(
        "5.p1 p1 [B:B082] hand(B001,B002,B003) p2 []",
        "5.p1 x B082 1:p1{r B001,B002; d10=B096; d10=B097; s B097}",
        "5.p1/1 p1 [B:B082] hand(B003,B096) score(B097) p2 []",
    );
    check(
        "5.p1 p1 [B:B082] hand(B001,B002) p2 []",
        "5.p1 x B082 1:p1{r B001}",
        "5.p1/1 p1 [B:B082] hand(B002) p2 []",
    );
    check(
        "5.p1 p1 [B:B082] hand(B001) p2 []",
        "5.p1 x B082 1:p1{-}",
        "5.p1/1 p1 [B:B082] hand(B001) p2 []",
    );
}

#[test]
fn b083_rocketry() {
    // Blue and purple have efficiency, red doesn't. Any opponents will do.
    check(
        "5.p1 p1 [R:B001 B:B083 P:B075] p2 [] score(B016,B026) p3 [] score(B036)",
        "5.p1 x B083 1:p1{r B026,B036}",
        "5.p1/1 p1 [R:B001 B:B083 P:B075] p2 [] score(B016) p3 []",
    );
    // p2 shares, returning from p1's score pile.
    check(
        "5.p1 p1 [B:B083] score(B001) p2 [B:B082] score(B016,B017)",
        "5.p1 x B083 1:p2{r B001} 1:p1{r B017} +p1{d8=B076}",
        "5.p1/1 p1 [B:B083] hand(B076) p2 [B:B082] score(B016)",
    );
    check(
        "5.p1 p1 [B:B083] score(B001) p2 []",
        "5.p1 x B083",
        "5.p1/1 p1 [B:B083] score(B001) p2 []",
    );
    // Two 5s nobody has identified: the log says whose was returned.
    check(
        "5.p1 p1 [B:B083] p2 [] score(5) p3 [] score(5)",
        "5.p1 x B083 1:p1{r 5@p3.score}",
        "5.p1/1 p1 [B:B083] p2 [] score(5) p3 []",
    );
}

#[test]
fn b084_empiricism() {
    check(
        "5.p1 p1 [R:B001 P:B084] p2 []",
        "5.p1 x B084 1:p1{c R; c G; d9=B086; v B086; m B086; kR^}",
        "5.p1/1 p1 [R^:B086,B001 P:B084] p2 []",
    );
    check(
        "5.p1 p1 [R<:B001,B002 P:B084] p2 []",
        "5.p1 x B084 1:p1{c Y; c G; d9=B086; v B086; kR_}",
        "5.p1/1 p1 [R:B001,B002 P:B084] hand(B086) p2 []",
    );
    // A single card can't be splayed.
    check(
        "5.p1 p1 [P:B084] p2 []",
        "5.p1 x B084 1:p1{c R; c B; d9=B086; v B086; m B086}",
        "5.p1/1 p1 [R:B086 P:B084] p2 []",
    );
    // Twelve concept in blue and eight in purple make twenty.
    let log = from(
        "5.p1 p1 [B^:B062,B042,B043,B011,B012 P^:B084,B025,B034] p2 []",
        "5.p1 x B084 1:p1{c R; c Y; d9=B090; v B090}",
    );
    let replay = ok(&log);
    let result = replay.game.result().expect("p1 has won");
    assert_eq!(result.winner, Player::from_seat(1));
    assert_eq!(result.reason, Reason::Effect);
    // Without Education there are only eighteen.
    check(
        "5.p1 p1 [B^:B062,B042,B043,B011,B012 P^:B084,B025] p2 []",
        "5.p1 x B084 1:p1{c R; c Y; d9=B090; v B090}",
        "5.p1/1 p1 [B^:B062,B042,B043,B011,B012 P^:B084,B025] hand(B090) p2 []",
    );
}

#[test]
fn b085_socialism() {
    check(
        "5.p1 p1 [R:B002,B001 P:B085] hand(B004,B016) p2 [] shared available(8,9,10)",
        "5.p1 x B085 1:p1{t B002; t B016,B004} 2:p1{j 9}",
        "5.p1/1 p1 [R:B001,B002,B016 Y:B004 P:B085] p2 [] shared available(8,10) junk(9)",
    );
    // The only card of its color can be tucked, and so can Socialism itself.
    check(
        "5.p1 p1 [R:B001 P:B085] hand(B004) p2 [] shared available(7)",
        "5.p1 x B085 1:p1{t B001; t B004}",
        "5.p1/1 p1 [R:B001 Y:B004 P:B085] p2 [] shared available(7)",
    );
    check(
        "5.p1 p1 [P:B085,B015] p2 [] shared available(10)",
        "5.p1 x B085 1:p1{t B085} 2:p1{j 10}",
        "5.p1/1 p1 [P:B015,B085] p2 [] shared junk(10)",
    );
    check(
        "5.p1 p1 [P:B085] hand(B004) p2 [] shared available(8)",
        "5.p1 x B085 1:p1{-} 2:p1{-}",
        "5.p1/1 p1 [P:B085] hand(B004) p2 [] shared available(8)",
    );
}
